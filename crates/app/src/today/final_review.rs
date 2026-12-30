//! Today's final-review card (Mohamed, 2026-12-26): from 21 days before the
//! exam Today offers no new lessons, and one session on the mistakes, weak
//! items and high-yield items, course by course in First Aid order
//! (`steps_core::final_review`). And the card with the three weakest
//! topics, each opening a session on just that topic.
//!
//! Adapted from batna-app main: crates/app/src/today/final_review.rs.

use std::rc::Rc;

use dioxus::prelude::*;
use steps_core::final_review::{self, Course, Input, SESSION_ITEMS};

use crate::content::Library;
use crate::i18n::final_review as tx;
use crate::stats::StudyData;
use crate::store::{self, use_review};

/// Every course with lectures in the app, in First Aid order, once the
/// exam is 21 days away or less.
pub fn courses_now() -> Vec<Course> {
    let settings = crate::plan::SETTINGS.peek().clone();
    if settings.exam.is_none() {
        return Vec::new();
    }
    let today = store::zone().study_day(store::now_ms());
    courses_on(&settings, today)
}

pub(crate) fn courses_on(
    settings: &steps_core::plan::PlanSettings,
    today: steps_core::plan::Day,
) -> Vec<Course> {
    let lib = Library::get();
    let has_lectures =
        |c: &str| lib.index.lectures.iter().any(|e| steps_core::program::course_of(&e.id) == c);
    let ids = lib.program.courses.iter().map(|c| c.id.as_str()).filter(|c| has_lectures(c));
    final_review::courses(settings, today, ids)
}

/// Whether a lecture or lesson id belongs to a course in final review.
pub fn holds_new(review: &[Course], id: &str) -> bool {
    final_review::covers(review, id)
}

#[component]
pub fn FinalReviewCard(courses: Vec<Course>, data: Rc<StudyData>) -> Element {
    let mut ui = use_context::<crate::Ui>();
    let review = use_review();
    let weak = review.backend.borrow().weak();
    let stats = data.stats();
    let mistakes = steps_core::stats::mistakes(&data.lectures, &data.events, &data.marks, data.clock.now_ms);
    let playable = |id: &str| crate::study::is_playable(id);
    let input = Input {
        lectures: &data.lectures,
        stats: &stats,
        events: &data.events,
        marks: &data.marks,
        mistakes: &mistakes,
        weak: &weak,
        playable: &playable,
        clock: data.clock,
    };
    let (ids, counts) = final_review::session(&courses, input, SESSION_ITEMS);
    let mix = tx::mix(counts.mistakes, counts.weak, counts.high_yield).join(" · ");
    rsx! {
        crate::ui::Card { class: "td-final",
            h2 { {tx::TITLE} }
            if let Some(c) = courses.first() {
                p { class: "td-final-when", strong { {tx::course_line(c.days_left)} } }
            }
            p { class: "muted small", {tx::BODY} }
            if ids.is_empty() {
                p { class: "muted", {if counts.done_today > 0 { tx::DONE_TODAY } else { tx::EMPTY }} }
            } else {
                p { class: "small td-final-mix", {mix} }
                button {
                    class: "btn btn-primary td-final-go",
                    title: tx::HINT,
                    onclick: move |_| {
                        let minutes = crate::onboarding::session_minutes();
                        *crate::study::START.write() =
                            Some(crate::study::Start { lectures: None, items: Some(ids.clone()), minutes });
                        ui.screen.set(crate::Screen::Study);
                    },
                    {tx::START}
                    {crate::icons::arrow_go()}
                }
            }
        }
    }
}

/// The three weakest topics; each row opens a session on that topic.
/// Nothing shows until there are enough answers to tell.
#[component]
pub fn WeakTopicsCard(data: Rc<StudyData>) -> Element {
    let weak = steps_core::stats::weakest_topics(&data.stats(), 3);
    if weak.is_empty() {
        return rsx! {};
    }
    let lib = Library::get();
    rsx! {
        crate::ui::Card { class: "td-weak",
            h2 { {tx::weak_head(weak.len())} }
            // Said, not only a tooltip: touch has no hover.
            p { class: "muted small", {tx::WEAK_HINT} }
            ol { class: "tap-list td-weak-list",
                for w in weak.iter() {
                    li { key: "{w.lecture}-{w.title}",
                        crate::stats::TopicButton { lecture: w.lecture.clone(), topic: w.topic.clone(), data: data.clone(),
                            span { class: "tap-row-main",
                                bdi { class: "td-weak-title", dir: "ltr", "{w.title}" }
                                span { class: "muted small", bdi { {lib.crumb(&w.lecture)} } }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use steps_core::plan::{Day, PlanSettings};

    use super::*;

    #[test]
    fn every_course_with_lectures_from_21_days_before_the_exam() {
        let today = Day(20_000);
        let at = |n: i32| PlanSettings { exam: Some(today.plus(n)), ..PlanSettings::default() };
        let lib = Library::get();
        let review = courses_on(&at(9), today);
        assert!(!review.is_empty());
        assert!(review.iter().all(|c| c.days_left == 9));
        // Every lecture in the app belongs to a course in review: no new lessons anywhere.
        assert!(lib.index.lectures.iter().all(|e| holds_new(&review, &e.id)));
        assert!(courses_on(&at(22), today).is_empty());
        assert!(courses_on(&PlanSettings::default(), today).is_empty());
    }
}
