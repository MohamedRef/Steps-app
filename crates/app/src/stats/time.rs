//! The progress screen's time tab ("وقتي"): the shared study time dashboard
//! (`study_ui::TimeDashboard`) on everything he spent: active time on
//! lesson pages (`learn::timer`'s per-lesson, per-hour day logs, every
//! device) and answer time from the review log (study, questions, cases,
//! oral). The goal is the planner's daily minutes, the one the lesson timer
//! and the agenda use.

use std::rc::Rc;

use dioxus::prelude::*;
use steps_core::program::{course_of, lecture_of};
use steps_core::review::{Grade, ReviewEvent};
use steps_core::stats::Clock;
use study_ui::time_stats::{Entry, Kind, Target, TimeStats};
use study_ui::{DashText, TIME_DASHBOARD_CSS, TimeDashboard};

use super::{StudyData, Tab, open};
use crate::content::Library;
use crate::i18n::time as tx;

/// (course, lecture) of a lesson or item id; empty for anything outside the
/// program (his own cards, time from before lessons were logged).
fn place(id: &str) -> (String, String) {
    let course = course_of(id);
    if id.is_empty() || Library::get().program.course(course).is_none() {
        return (String::new(), String::new());
    }
    (course.to_owned(), lecture_of(id).to_owned())
}

fn hour_of(clock: Clock, at_ms: i64) -> u8 {
    (clock.zone.local_ms(at_ms).div_euclid(3_600_000).rem_euclid(24)) as u8
}

/// One entry per answer in the log.
pub fn answer_entries(log: &[ReviewEvent], clock: Clock) -> Vec<Entry> {
    log.iter()
        .map(|e| {
            let (course, lecture) = place(&e.item_id);
            Entry::answer(
                clock.day_of(e.at_ms).0,
                hour_of(clock, e.at_ms),
                &course,
                &lecture,
                u64::from(e.took_ms),
                e.grade != Grade::Again,
            )
        })
        .collect()
}

/// Everything the dashboard reads.
pub fn time_stats(data: &StudyData) -> TimeStats {
    let mut entries = answer_entries(&data.events, data.clock);
    if data.demo {
        entries.extend(demo_lessons(data));
    } else {
        for log in crate::learn::timer::day_logs() {
            entries.extend(log.entries(place));
        }
    }
    let goal = crate::plan::SETTINGS.read().daily_minutes.clamp(5, 720);
    TimeStats::new(entries, data.clock.today().0, goal)
}

/// Demo lesson time (STEPS_STATS_DEMO=1): ten weeks of made-up evenings on
/// the first lectures, so screenshots show every chart.
fn demo_lessons(data: &StudyData) -> Vec<Entry> {
    let today = data.clock.today().0;
    let lectures: Vec<&str> = data.lectures.iter().take(4).map(|l| l.lecture.as_str()).collect();
    let mut out = Vec::new();
    for back in 0..70i32 {
        let h = (back as u32).wrapping_mul(2_654_435_761) >> 7;
        if back > 0 && h.is_multiple_of(9) {
            continue;
        }
        let minutes = 15 + u64::from(h % 50) + if back < 14 { 10 } else { 0 };
        let lecture = lectures.get((back as usize / 9) % lectures.len().max(1)).copied().unwrap_or("cvs.L01");
        let (course, unit) = place(lecture);
        let hour = [20u8, 21, 9, 22, 19][h as usize % 5];
        out.push(Entry {
            day: today - back,
            hour,
            course,
            unit,
            kind: Kind::Lesson,
            ms: if back == 0 { 34 * 60_000 } else { minutes * 60_000 },
            answers: 0,
            right: 0,
        });
    }
    out
}

/// A course's or lecture's name on the dashboard.
pub fn title(course: &str, unit: &str) -> String {
    let lib = Library::get();
    if course.is_empty() {
        return "من غير درس محدد".into();
    }
    if unit.is_empty() {
        return lib.program.course(course).map_or_else(|| course.to_owned(), |c| c.title.clone());
    }
    format!("{} · {}", lib.lecture_tag(unit), lib.title(unit))
}

#[component]
pub fn TimeTab(data: Rc<StudyData>) -> Element {
    let ui = use_context::<crate::Ui>();
    let stats = time_stats(&data);
    rsx! {
        style { {TIME_DASHBOARD_CSS} }
        TimeDashboard {
            stats,
            text: |d: DashText| tx::words(d, &title),
            title: |(c, u): (String, String)| title(&c, &u),
            on_open: move |target: Target| go(ui, target),
        }
    }
}

/// Where a dashboard tile leads.
fn go(mut ui: crate::Ui, target: Target) {
    match target {
        Target::Today => ui.screen.set(crate::Screen::Today),
        Target::Goal => open(ui, Tab::Plan),
        Target::Course(c) if !c.is_empty() => crate::courses::open_course_lessons(ui, &c),
        Target::Unit { unit, .. } if !unit.is_empty() => crate::lecture::open(ui, &unit),
        _ => ui.screen.set(crate::Screen::Learn),
    }
}

#[cfg(test)]
mod tests {
    use steps_core::review::Origin;

    use super::*;

    #[test]
    fn answers_land_on_their_day_hour_lecture_and_course() {
        let clock =
            Clock { now_ms: 1_800_000_000_000, zone: steps_core::zone::Zone::fixed(120), rollover_hour: 4 };
        let lecture = &Library::get().index.lectures[0].id;
        let item = format!("{lecture}.001");
        let log = vec![
            ReviewEvent::new(&item, Grade::Good, Origin::Study, clock.now_ms, 20_000),
            ReviewEvent::new("own:x", Grade::Again, Origin::Study, clock.now_ms, 5_000),
        ];
        let e = answer_entries(&log, clock);
        assert_eq!((e[0].course.as_str(), e[0].unit.as_str()), (course_of(lecture), lecture.as_str()));
        assert_eq!((e[0].day, e[0].right, e[0].ms), (clock.today().0, 1, 20_000));
        assert_eq!(e[0].hour, ((clock.now_ms / 3_600_000 + 2) % 24) as u8);
        assert_eq!((e[1].course.as_str(), e[1].right), ("", 0));
        assert!(title("", "").contains("درس"));
        assert!(title(course_of(lecture), lecture).contains(Library::get().title(lecture)));
    }
}

/// Screenshots of the time tab in demo mode:
/// `STEPS_STATS_DEMO=1 APP_BROWSER_FIXTURES=<dir> cargo test … export_time_fixture -- --ignored`.
#[cfg(test)]
#[test]
#[ignore = "exports the time tab for screenshots"]
fn export_time_fixture() {
    fn app() -> Element {
        crate::store::use_provide_review();
        use_context_provider(crate::settings::SettingsNav::new);
        use_hook(|| *super::WANT.write() = Some(Tab::Time));
        rsx! { crate::browser_fixture::Shell { screen: crate::Screen::Stats, focus: false, super::Stats {} } }
    }
    let dir = crate::browser_fixture::out_dir("time");
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    crate::browser_fixture::write_page(&dir, "time.html", &dom);
}
