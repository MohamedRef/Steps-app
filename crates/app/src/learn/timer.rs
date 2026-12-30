//! The quiet study timer in the lesson bar (shared `study_ui::StudyTimer`):
//! today's study minutes toward the planner's daily minutes
//! (`PlanSettings::daily_minutes`, the same goal the agenda splits), and what
//! is left.
//!
//! Today's time is the answer time already in the review log (study,
//! questions, cases, oral, on every device) plus the active time spent on
//! lesson pages. Lesson time is kept per device and study day as a synced
//! setting (`study_log.<device>.<day>`, a `study_ui::time_stats::DayLog`:
//! milliseconds per lesson and hour), so the phone and the Mac add up,
//! never overwrite each other, and the time dashboard (`stats::time`) can
//! show every day, lesson and hour. An answer given inside a lesson (a
//! try-it step) is in the log already, so its time comes off the lesson
//! time. Whether the numbers show is a synced setting too (`study_timer`).
//! Builds before the dashboard kept only today's total in
//! `study_time.<device>`; today's is carried over once.
//!
//! Adapted from batna-app main: crates/app/src/learn/timer.rs.

use std::collections::BTreeMap;

use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
use steps_core::review::StudyStore;
use steps_core::stats::Clock;
use study_ui::TimerText;
use study_ui::time_stats::DayLog;

use crate::i18n::count::{MINUTE, count};
use crate::i18n::learn as tx;

pub const PREFIX: &str = "study_log.";
/// Today's total from builds before the per-lesson log.
const OLD_PREFIX: &str = "study_time.";
const PREFS_KEY: &str = "study_timer";
/// Lesson time is written once a minute of it has gathered, and on leaving.
const SAVE_EVERY_MS: i64 = 60_000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimerPrefs {
    #[serde(default)]
    pub hidden: bool,
}

pub static PREFS: GlobalSignal<TimerPrefs> =
    Signal::global(|| crate::store::shared().setting(PREFS_KEY).unwrap_or_default());

/// Every device's lesson time per day, by setting key.
static LESSON_TIME: GlobalSignal<BTreeMap<String, DayLog>> = Signal::global(load_times);

/// The lesson open on this device, which its page time goes to.
static LESSON: GlobalSignal<String> = Signal::global(String::new);

/// Lesson time gathered on this device and not written yet, with the day
/// record it belongs to.
static UNSAVED: GlobalSignal<Unsaved> = Signal::global(Unsaved::default);

/// Lesson time not written yet: its day record's key and how much.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Unsaved {
    key: String,
    ms: i64,
}

/// What one more `delta_ms` for the day record `key` writes: the keys to
/// save now, and what stays unsaved. When the study day rolled over (4 am)
/// with time unsaved, yesterday's record is written first, so that time is
/// never left only in memory. Adapted from batna-app main:
/// crates/app/src/learn/timer.rs.
fn to_save(unsaved: &Unsaved, key: &str, delta_ms: i64, flush: bool) -> (Vec<String>, Unsaved) {
    let rolled = unsaved.key != key;
    let mut saves: Vec<String> = Vec::new();
    if rolled && unsaved.ms > 0 {
        saves.push(unsaved.key.clone());
    }
    let pending = if rolled { 0 } else { unsaved.ms } + delta_ms.abs();
    if flush || pending >= SAVE_EVERY_MS {
        if pending > 0 {
            saves.push(key.to_string());
        }
        (saves, Unsaved { key: key.to_string(), ms: 0 })
    } else {
        (saves, Unsaved { key: key.to_string(), ms: pending })
    }
}

/// Lesson time the page counted since the lesson opened or the last try-it
/// answer: the most an answer's time can take back.
static SINCE_ANSWER: GlobalSignal<i64> = Signal::global(|| 0);

fn load_times() -> BTreeMap<String, DayLog> {
    let store = crate::store::shared();
    let mut times: BTreeMap<String, DayLog> =
        store.settings_with_prefix::<DayLog>(PREFIX).into_iter().collect();
    // Carry today's total from an older build over once, as lesson time
    // with no lesson (the dashboard counts it, unplaced).
    let today = clock().today().0;
    let own = own_key(today);
    if !times.contains_key(&own)
        && let Some(old) = store.setting::<study_ui::DayTime>(&format!("{OLD_PREFIX}{}", store.device()))
        && old.day == today
        && old.ms > 0
    {
        let mut log = DayLog::new(today);
        log.add("", hour_now(), old.ms as i64);
        times.insert(own, log);
    }
    times
}

/// Every device's lesson-page time, every day (the time dashboard).
pub fn day_logs() -> Vec<DayLog> {
    LESSON_TIME.read().values().cloned().collect()
}

fn own_key(day: i32) -> String {
    format!("{PREFIX}{}.{day}", crate::store::shared().device())
}

/// The local hour now (0–23).
fn hour_now() -> u8 {
    let local = crate::store::zone().local_ms(crate::store::now_ms());
    (local.div_euclid(3_600_000).rem_euclid(24)) as u8
}

/// After a sync or restore. This device's own unsaved time stays.
pub fn reload() {
    let fresh = load_times();
    let own = own_key(clock().today().0);
    let mut times = LESSON_TIME.write();
    let mine = times.get(&own).cloned();
    *times = fresh;
    if let Some(mine) = mine {
        times.insert(own, mine);
    }
    let prefs: TimerPrefs = crate::store::shared().setting(PREFS_KEY).unwrap_or_default();
    if *PREFS.peek() != prefs {
        *PREFS.write() = prefs;
    }
}

pub fn set_hidden(hidden: bool) {
    let prefs = TimerPrefs { hidden };
    crate::store::save_setting(PREFS_KEY, &prefs);
    *PREFS.write() = prefs;
}

fn clock() -> Clock {
    Clock {
        now_ms: crate::store::now_ms(),
        zone: crate::store::zone(),
        rollover_hour: steps_core::srs::ROLLOVER_HOUR as u32,
    }
}

/// Adds `delta_ms` of lesson time on this device (negative to take some
/// back) and writes it once enough has gathered, or when `flush`.
pub fn add_lesson_time(delta_ms: i64, flush: bool) {
    let today = clock().today().0;
    let key = own_key(today);
    let lesson = LESSON.peek().clone();
    LESSON_TIME.write().entry(key.clone()).or_insert_with(|| DayLog::new(today)).add(
        &lesson,
        hour_now(),
        delta_ms,
    );
    let (saves, left) = to_save(&UNSAVED.peek(), &key, delta_ms, flush);
    for k in saves {
        if let Some(record) = LESSON_TIME.peek().get(&k) {
            crate::store::save_setting(&k, record);
        }
    }
    *UNSAVED.write() = left;
}

/// Browser fixtures and screenshots: today's lesson time on this device.
#[cfg(test)]
pub(crate) fn preview(ms: u64) {
    let today = clock().today().0;
    let mut log = DayLog::new(today);
    log.add("", hour_now(), ms as i64);
    LESSON_TIME.write().insert(own_key(today), log);
}

/// An answer given inside a lesson: the log has its time already, so the
/// lesson time gives back what it counted for it, never more (time in the
/// background or idle was never counted).
pub fn answered_in_lesson(took_ms: u32) {
    let back = take_back(took_ms, *SINCE_ANSWER.peek());
    *SINCE_ANSWER.write() = 0;
    if back > 0 {
        add_lesson_time(-back, false);
    }
}

/// How much of an answer's `took_ms` comes off the lesson time: at most what
/// the page counted since the previous answer.
fn take_back(took_ms: u32, counted_ms: i64) -> i64 {
    i64::from(took_ms).min(counted_ms).max(0)
}

/// Time the page counted on this lesson.
fn counted(delta_ms: i64) {
    let since = *SINCE_ANSWER.peek();
    *SINCE_ANSWER.write() = since.saturating_add(delta_ms).max(0);
    add_lesson_time(delta_ms, false);
}

/// Answer time in the log on `today`, each answer capped like the time
/// dashboard caps it (`study_ui::time_stats::answer_ms`: a card left open
/// over lunch is not an hour of study).
pub fn answers_ms(log: &[steps_core::review::ReviewEvent], clock: Clock) -> u64 {
    let today = clock.today();
    log.iter()
        .filter(|e| clock.day_of(e.at_ms) == today)
        .map(|e| study_ui::time_stats::answer_ms(u64::from(e.took_ms)))
        .sum()
}

fn words(t: TimerText) -> String {
    let minutes = |m: u32| count(m, &MINUTE);
    match t {
        TimerText::Spent(m) => tx::timer_short(m),
        TimerText::Left(m) => tx::timer_left_short(m),
        TimerText::Done => tx::TIMER_DONE_SHORT.into(),
        TimerText::Sitting(m) => format!("{} {}", tx::TIMER_SITTING, minutes(m)),
        TimerText::Today(m) => format!("{} {}", tx::TIMER_TODAY, minutes(m)),
        TimerText::Clock => tx::TIMER_CLOCK.into(),
        TimerText::Goal(m) => format!("{} {}", tx::TIMER_GOAL, minutes(m)),
        TimerText::LeftLong(m) => format!("{} {}", tx::TIMER_LEFT, minutes(m)),
        TimerText::DoneLong => tx::TIMER_DONE.into(),
        TimerText::Paused => tx::TIMER_PAUSES.into(),
        TimerText::Hide => tx::TIMER_HIDE.into(),
        TimerText::Show => tx::TIMER_SHOW.into(),
        TimerText::Name => tx::TIMER_NAME.into(),
    }
}

/// The timer in the lesson bar; its time goes to `lesson`.
#[component]
pub fn LessonTimer(lesson: String) -> Element {
    let review = try_use_context::<crate::store::Review>();
    let revision = review.as_ref().map(|r| (r.revision)());
    // Recounted after each answer and when the study day rolls over (4 am),
    // so the pill never carries yesterday's answers into today.
    let today = clock().today().0;
    let answers = use_memo(use_reactive!(|(revision, today)| {
        let _ = (revision, today);
        try_consume_context::<crate::store::Review>()
            .map_or(0, |r| answers_ms(&r.backend.borrow().log(), clock()))
    }));
    use_hook(|| *SINCE_ANSWER.write() = 0);
    if *LESSON.peek() != lesson {
        // A new lesson: what the last one gathered is written under its id first.
        add_lesson_time(0, true);
        *LESSON.write() = lesson.clone();
    }
    use_drop(|| add_lesson_time(0, true));
    let lessons: u64 = LESSON_TIME.read().values().filter(|l| l.day == today).map(DayLog::total_ms).sum();
    let goal = crate::plan::SETTINGS.read().daily_minutes.clamp(5, 720);
    rsx! {
        study_ui::StudyTimer {
            today_ms: answers() + lessons,
            goal_min: goal,
            hidden: PREFS.read().hidden,
            text: words,
            on_hidden: set_hidden,
            on_active: move |delta: i64| counted(delta),
        }
    }
}

#[cfg(test)]
mod tests {
    use steps_core::review::{Grade, Origin, ReviewEvent};

    use super::*;

    #[test]
    fn answer_time_counts_today_only() {
        let clock =
            Clock { now_ms: 1_800_000_000_000, zone: steps_core::zone::Zone::fixed(0), rollover_hour: 4 };
        let log = vec![
            ReviewEvent::new("a", Grade::Good, Origin::Study, clock.now_ms - 60_000, 20_000),
            ReviewEvent::new("b", Grade::Again, Origin::Bank, clock.now_ms - 120_000, 40_000),
            ReviewEvent::new("c", Grade::Good, Origin::Study, clock.now_ms - 3 * 86_400_000, 99_000),
        ];
        assert_eq!(answers_ms(&log, clock), 60_000);
    }

    #[test]
    fn an_answer_left_open_counts_at_most_the_dashboards_cap() {
        let clock =
            Clock { now_ms: 1_800_000_000_000, zone: steps_core::zone::Zone::fixed(0), rollover_hour: 4 };
        // A question left open for three hours, then answered.
        let log = vec![
            ReviewEvent::new("a", Grade::Good, Origin::Bank, clock.now_ms - 60_000, 3 * 3_600_000),
            ReviewEvent::new("b", Grade::Good, Origin::Bank, clock.now_ms - 30_000, 30_000),
        ];
        assert_eq!(answers_ms(&log, clock), study_ui::time_stats::ANSWER_CAP_MS + 30_000);
    }

    #[test]
    fn an_answer_takes_back_only_lesson_time_the_page_counted() {
        // Ten minutes open, eight of them in the background: two counted.
        assert_eq!(take_back(600_000, 120_000), 120_000);
        assert_eq!(take_back(20_000, 120_000), 20_000);
        assert_eq!(take_back(20_000, 0), 0);
        assert_eq!(take_back(20_000, -5), 0);
    }

    #[test]
    fn a_day_log_adds_up_per_lesson_and_takes_back() {
        let mut day = DayLog::new(100);
        day.add("hb.L01.l1", 9, 90_000);
        day.add("hb.L01.l1", 9, -30_000);
        day.add("hb.L02.l1", 10, 30_000);
        assert_eq!(day.total_ms(), 90_000);
        day.add("hb.L01.l1", 9, -999_999);
        assert_eq!(day.total_ms(), 30_000, "never below zero");
    }

    #[test]
    fn unsaved_time_is_written_to_its_own_day_when_the_study_day_rolls_over() {
        // Cairo (UTC+2), 2027-01-11: 03:59:30 and 04:00:10 local are two study days.
        let at = |ms: i64| Clock { now_ms: ms, zone: steps_core::zone::Zone::fixed(120), rollover_hour: 4 };
        let before = at(1_799_632_770_000);
        let after = at(before.now_ms + 40_000);
        let (old, new) =
            (format!("{PREFIX}d.{}", before.today().0), format!("{PREFIX}d.{}", after.today().0));
        assert_ne!(old, new, "the clock crossed 04:00");
        // 50 s gathered before 4 am, not yet written.
        let (saves, unsaved) = to_save(&Unsaved::default(), &old, 50_000, false);
        assert!(saves.is_empty());
        assert_eq!(unsaved, Unsaved { key: old.clone(), ms: 50_000 });
        // The next 20 s land after 4 am: yesterday's record is written first.
        let (saves, unsaved) = to_save(&unsaved, &new, 20_000, false);
        assert_eq!(saves, std::slice::from_ref(&old));
        assert_eq!(unsaved, Unsaved { key: new.clone(), ms: 20_000 });
        // Leaving writes today's.
        let (saves, unsaved) = to_save(&unsaved, &new, 0, true);
        assert_eq!(saves, std::slice::from_ref(&new));
        assert_eq!(unsaved.ms, 0);
        // A minute on one day is written once, as before.
        let (saves, _) = to_save(&Unsaved { key: new.clone(), ms: 59_000 }, &new, 1_000, false);
        assert_eq!(saves, [new]);
    }

    #[test]
    fn every_line_counts_minutes_the_egyptian_way() {
        assert_eq!(words(TimerText::Today(1)), format!("{} دقيقة", tx::TIMER_TODAY));
        assert_eq!(words(TimerText::LeftLong(2)), format!("{} دقيقتين", tx::TIMER_LEFT));
        assert_eq!(words(TimerText::Goal(30)), format!("{} 30 دقيقة", tx::TIMER_GOAL));
        assert_eq!(words(TimerText::Sitting(7)), format!("{} 7 دقايق", tx::TIMER_SITTING));
    }
}
