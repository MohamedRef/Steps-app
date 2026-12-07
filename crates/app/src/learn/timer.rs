//! The quiet study timer in the lesson bar (shared `study_ui::StudyTimer`):
//! today's study minutes toward the planner's daily minutes
//! (`PlanSettings::daily_minutes`, the same goal the agenda splits), and what
//! is left.
//!
//! Today's time is the answer time already in the review log (study,
//! questions, cases, oral, on every device) plus the active time spent on
//! lesson pages. Lesson time is one synced setting per device
//! (`study_time.<device>`, a `study_ui::DayTime`), so the phone and the Mac
//! add up and never overwrite each other. An answer given inside a lesson
//! (a try-it step) is in the log already, so its time comes off the lesson
//! time. Whether the numbers show is a synced setting too (`study_timer`).
//!
//! Adapted from batna-app main: crates/app/src/learn/timer.rs.

use std::collections::BTreeMap;

use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
use steps_core::review::StudyStore;
use steps_core::stats::Clock;
use study_ui::{DayTime, TimerText};

use crate::i18n::count::{MINUTE, count};
use crate::i18n::learn as tx;

const PREFIX: &str = "study_time.";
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

/// Every device's lesson time, by setting key.
static LESSON_TIME: GlobalSignal<BTreeMap<String, DayTime>> = Signal::global(load_times);

/// Lesson time gathered on this device and not written yet.
static UNSAVED: GlobalSignal<i64> = Signal::global(|| 0);

/// Lesson time the page counted since the lesson opened or the last try-it
/// answer: the most an answer's time can take back.
static SINCE_ANSWER: GlobalSignal<i64> = Signal::global(|| 0);

fn load_times() -> BTreeMap<String, DayTime> {
    crate::store::shared().settings_with_prefix::<DayTime>(PREFIX).into_iter().collect()
}

fn own_key() -> String {
    format!("{PREFIX}{}", crate::store::shared().device())
}

/// After a sync or restore. This device's own unsaved time stays.
pub fn reload() {
    let fresh = load_times();
    let own = own_key();
    let mut times = LESSON_TIME.write();
    let mine = times.get(&own).copied();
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
    let key = own_key();
    let record = {
        let mut times = LESSON_TIME.write();
        let entry = times.entry(key.clone()).or_default();
        *entry = entry.add(today, delta_ms);
        *entry
    };
    let pending = *UNSAVED.peek() + delta_ms.abs();
    if flush || pending >= SAVE_EVERY_MS {
        if pending > 0 {
            crate::store::save_setting(&key, &record);
        }
        *UNSAVED.write() = 0;
    } else {
        *UNSAVED.write() = pending;
    }
}

/// Browser fixtures and screenshots: today's lesson time on this device.
#[cfg(test)]
pub(crate) fn preview(ms: u64) {
    let today = clock().today().0;
    LESSON_TIME.write().insert(own_key(), DayTime { day: today, ms });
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

/// Answer time in the log on `today`.
pub fn answers_ms(log: &[steps_core::review::ReviewEvent], clock: Clock) -> u64 {
    let today = clock.today();
    log.iter().filter(|e| clock.day_of(e.at_ms) == today).map(|e| u64::from(e.took_ms)).sum()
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

/// The timer in the lesson bar.
#[component]
pub fn LessonTimer() -> Element {
    let review = try_use_context::<crate::store::Review>();
    let revision = review.as_ref().map(|r| (r.revision)());
    let answers = use_memo(use_reactive!(|(revision)| {
        let _ = revision;
        try_consume_context::<crate::store::Review>()
            .map_or(0, |r| answers_ms(&r.backend.borrow().log(), clock()))
    }));
    use_hook(|| *SINCE_ANSWER.write() = 0);
    use_drop(|| add_lesson_time(0, true));
    let today = clock().today().0;
    let lessons = study_ui::today_ms(LESSON_TIME.read().values().copied(), today);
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
    fn an_answer_takes_back_only_lesson_time_the_page_counted() {
        // Ten minutes open, eight of them in the background: two counted.
        assert_eq!(take_back(600_000, 120_000), 120_000);
        assert_eq!(take_back(20_000, 120_000), 20_000);
        assert_eq!(take_back(20_000, 0), 0);
        assert_eq!(take_back(20_000, -5), 0);
    }

    #[test]
    fn a_day_record_adds_up_takes_back_and_restarts_each_day() {
        let day = DayTime::default().add(100, 90_000).add(100, -30_000);
        assert_eq!(day, DayTime { day: 100, ms: 60_000 });
        assert_eq!(day.add(100, -999_999).ms, 0, "never below zero");
        assert_eq!(day.add(101, 5_000), DayTime { day: 101, ms: 5_000 });
        let devices = [day, DayTime { day: 100, ms: 30_000 }, DayTime { day: 99, ms: 1 }];
        assert_eq!(study_ui::today_ms(devices, 100), 90_000);
    }

    #[test]
    fn every_line_counts_minutes_the_egyptian_way() {
        assert_eq!(words(TimerText::Today(1)), format!("{} دقيقة", tx::TIMER_TODAY));
        assert_eq!(words(TimerText::LeftLong(2)), format!("{} دقيقتين", tx::TIMER_LEFT));
        assert_eq!(words(TimerText::Goal(30)), format!("{} 30 دقيقة", tx::TIMER_GOAL));
        assert_eq!(words(TimerText::Sitting(7)), format!("{} 7 دقايق", tx::TIMER_SITTING));
    }
}
