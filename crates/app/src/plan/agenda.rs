//! Named lesson assignments for Today and the exam planner.
mod calendar;
use crate::{Screen, Ui, content::Library};
pub(crate) use calendar::LessonCalendar;
use dioxus::prelude::*;
use steps_core::assignments::{Agenda, Continue, DayBudget, LessonWork, agendas, continue_lesson};
use steps_core::lesson::Lesson;
use steps_core::plan::{DayPlan, Focus, Plan};
use study_ui::{
    AgendaOption, AgendaSelect, CompactLessonCards, LessonAgendaCard, LessonCardItem, agenda_duration_options,
};

fn day_total(day: &DayPlan, minutes: u32) -> u32 {
    match super::SETTINGS.read().day_loads[day.day.weekday()] {
        steps_core::plan::DayLoad::Light => minutes.div_ceil(2),
        steps_core::plan::DayLoad::Normal => minutes,
        steps_core::plan::DayLoad::Heavy => minutes * 3 / 2,
    }
}

fn catalog(today: steps_core::plan::Day) -> Vec<LessonEntry> {
    let lib = Library::get();
    let zone = crate::store::zone();
    let active = lib.program.courses.iter().any(|c| {
        crate::courses::status(c) == steps_core::program::CourseStatus::Active
            && lib.lessons.keys().any(|id| lib.program.course_for(id).is_some_and(|k| k.id == c.id))
    });
    lib.all_lessons()
        .filter(|(lecture, lesson)| {
            (!active
                || lib
                    .program
                    .course_for(lecture)
                    .is_none_or(|c| crate::courses::status(c) == steps_core::program::CourseStatus::Active))
                && lesson.status != steps_core::content::Status::Rejected
        })
        .filter_map(|(lecture, lesson)| {
            let mark = crate::learn::mark(&lesson.id);
            if mark.is_some_and(|m| zone.study_day(m.done_ms) < today) {
                return None;
            }
            // Use the full estimate for a stable daily lineup as a lesson is opened or completed.
            let minutes = lesson.minutes.max(1);
            let course = lib.program.course_for(lecture);
            let group = course.map_or(lecture, |c| c.short.as_str());
            Some((lesson, group, minutes, mark.is_some()))
        })
        .collect()
}

type LessonEntry = (&'static Lesson, &'static str, u32, bool);

fn lesson_agendas(plan: &Plan, lessons: &[LessonEntry], daily: u32) -> Vec<Agenda> {
    let work: Vec<_> = lessons
        .iter()
        .map(|(_, group, minutes, _)| LessonWork { group: group.to_string(), minutes: *minutes })
        .collect();
    let budgets: Vec<_> = plan
        .days
        .iter()
        .map(|day| DayBudget {
            minutes: day_total(day, daily),
            new_lessons: day.focus == Focus::Learn,
            practice: day.focus != Focus::Rest,
        })
        .collect();
    agendas(&work, &budgets, |index| lessons[index].3)
}

use crate::i18n::lesson_cards as tx;
use crate::i18n::plan as tp;

/// The daily goal in minutes: the lesson timer, «وقتي» and the agenda all
/// read it. On the agenda, and on its own card in the planner when there is
/// no agenda (no exam day yet, or the exam is past). Adapted from batna-app
/// main: crates/app/src/plan/agenda.rs.
#[component]
pub(crate) fn DailyGoal(#[props(default)] compact: bool) -> Element {
    let daily = super::SETTINGS.read().daily_minutes.clamp(5, 720);
    let options = agenda_duration_options(daily as usize, |minutes| {
        crate::i18n::count::count(minutes, &crate::i18n::count::MINUTE)
    });
    rsx! {
        AgendaSelect { label: tp::GOAL_LABEL, value: daily as usize, options, compact,
            on_select: move |m: usize| {
                let mut settings = super::SETTINGS.write();
                settings.daily_minutes = m.clamp(5, 720) as u32;
                super::save(&settings);
            },
        }
    }
}

fn agenda_summary(agenda: &Agenda) -> String {
    tx::remaining(agenda.lessons_left, agenda.minutes_left)
}

pub(crate) fn use_next_today_lesson(plan: Option<&Plan>) -> Option<&'static Lesson> {
    let today = plan.and_then(|plan| plan.days.first()).map(|first| first.day);
    let catalog = use_memo(use_reactive!(|(today)| today.map(catalog).unwrap_or_default()));
    let lessons = catalog.read();
    let daily = super::SETTINGS.read().daily_minutes.clamp(5, 720);
    let first = lesson_agendas(plan?, &lessons, daily).into_iter().next()?;
    // The lesson he left part-way on any device comes first, at its step;
    // after a finished one, the day's own rotation (adapted from batna-app
    // main: crates/app/src/plan/agenda.rs).
    let last = crate::learn::last::get();
    match continue_lesson(Some(&first), last.as_ref(), crate::learn::last::unfinished)? {
        Continue::Resume => crate::learn::last::left_part_way(),
        Continue::Start(index) => Some(lessons[index].0),
    }
}

/// Completion of the same named lessons shown on Today.
pub(crate) fn today_lesson_progress() -> Option<(usize, usize)> {
    let review = try_consume_context::<crate::store::Review>()?;
    let target = super::target_now(&*review.backend.borrow())?;
    let today = target.plan.days.first()?;
    let lessons = catalog(today.day);
    let daily = super::SETTINGS.read().daily_minutes.clamp(5, 720);
    let agenda = lesson_agendas(&target.plan, &lessons, daily).into_iter().next()?;
    let total = agenda.portions.len();
    (total > 0).then(|| (total.saturating_sub(agenda.lessons_left as usize), total))
}

fn agenda_cards(agenda: &Agenda, lessons: &[LessonEntry]) -> Vec<LessonCardItem> {
    agenda
        .portions
        .iter()
        .map(|portion| {
            let (lesson, group_title, estimate, done) = lessons[portion.lesson];
            let group = steps_core::program::course_of(&lesson.id);
            let [first, last] = lesson.pages;
            let slides = Library::get()
                .program
                .course_for(&lesson.id)
                .is_some_and(|course| course.source == steps_core::program::Source::Slides);
            LessonCardItem {
                id: lesson.id.clone(),
                group: group.to_owned(),
                group_title: group_title.to_owned(),
                title: lesson.title.clone(),
                minutes: portion.minutes.to_string(),
                minute_unit: tx::MINUTE_UNIT.into(),
                duration: crate::i18n::count::count(portion.minutes, &crate::i18n::count::MINUTE),
                reference: tx::reference(slides, first, last),
                note: if portion.minutes < estimate { tx::PART.to_owned() } else { String::new() },
                done,
                order: portion.lesson,
            }
        })
        .collect()
}

#[component]
pub(crate) fn LessonAgenda(plan: Plan, #[props(default)] today_view: bool) -> Element {
    let ui = use_context::<Ui>();
    let mut selected = use_signal(|| 0usize);
    let mut notice = use_signal(|| None::<String>);
    let today = plan.days.first().map(|first| first.day);
    let catalog = use_memo(use_reactive!(|(today)| today.map(catalog).unwrap_or_default()));
    let daily = super::SETTINGS.read().daily_minutes.clamp(5, 720);
    let lessons = catalog.read();
    let calendar = lesson_agendas(&plan, &lessons, daily);
    let Some(agenda) = calendar.get(selected().min(calendar.len().saturating_sub(1))) else { return rsx! {} };
    let day_index = agenda.index;
    let day = &plan.days[day_index];
    let rows = &agenda.portions;
    let remaining = agenda.unassigned_minutes;
    // A day without new lessons (a self-assessment, catch-up or rest day)
    // says so, instead of "you finished the lessons" before any was due.
    let summary = if rows.is_empty() && day.focus != Focus::Learn {
        tx::NONE_TODAY.to_owned()
    } else {
        agenda_summary(agenda)
    };
    let focus = super::focus_label(day.focus);
    let reserve = agenda.practice_minutes;
    let day_options = plan
        .days
        .iter()
        .enumerate()
        .map(|(value, day)| {
            let prefix = if value == 0 { tp::AGENDA_TODAY } else { "" };
            let label = format!("{prefix}{} · {}", super::short_date(day.day), super::focus_label(day.focus));
            AgendaOption { value, label }
        })
        .collect();
    rsx! {
        LessonAgendaCard { class: "lesson-agenda", title: tp::AGENDA_TITLE,
            overview: rsx! { p { class: "small muted", "{summary}" } },
            controls: rsx! {
                if !today_view && plan.days.len() > 1 {
                    AgendaSelect { label: tp::AGENDA_DAY, value: day_index, options: day_options,
                        on_select: move |i| {
                            selected.set(i);
                            notice.set(None);
                        },
                    }
                }
                DailyGoal { compact: true }
            },
            if !rows.is_empty() {
                CompactLessonCards {
                    items: agenda_cards(agenda, &lessons),
                    more_label: tx::MORE,
                    done_label: tx::DONE,
                    test_label: tp::AGENDA_TEST.to_owned(),
                    on_group: move |id: String| crate::courses::open_course_lessons(ui, &id),
                    on_open: move |id: String| crate::learn::open(ui, &id),
                    on_test: move |id: String| {
                        if let Some((_, lesson)) = Library::get().lesson(&id)
                            && !start_quiz(ui, lesson)
                        {
                            notice.set(Some(lesson.title.clone()));
                        }
                    },
                }
            } else if day.focus == Focus::Learn {
                p { {tp::AGENDA_NO_NEW} }
            } else {
                p { "{focus}" }
            }
            if reserve > 0 { p { class: "small muted", {tp::agenda_reserve(reserve)} } }
            if remaining > 0 { p { class: "note", {tp::agenda_over(remaining)} } }
            // The lesson title is English: kept in its own run.
            if let Some(title) = notice() { p { role: "status", {tp::AGENDA_NO_QUIZ_START} bdi { "{title}" } {tp::AGENDA_NO_QUIZ_END} } }
        }
    }
}

fn start_quiz(mut ui: Ui, lesson: &Lesson) -> bool {
    if crate::bank::has_open_assignment_paper() {
        ui.screen.set(Screen::Bank);
        return true;
    }
    let Some((lecture, _)) = Library::get().lesson(&lesson.id) else { return false };
    let lectures = crate::bank::study_lectures_where(|id| id == lecture.lecture);
    let pool = steps_core::exam::mcqs(&lectures);
    let pages = lesson.pages[0]..=lesson.pages[1];
    let on_page: std::collections::HashSet<_> = lectures
        .iter()
        .flat_map(|l| &l.items)
        .filter(|i| i.src.is_primary() && pages.contains(&i.src.page))
        .map(|i| i.id.as_str())
        .collect();
    let selected: Vec<_> = pool
        .into_iter()
        .filter(|q| {
            lesson.practice.iter().any(|s| s == q.id)
                || q.topic.is_some_and(|t| lesson.topics.iter().any(|s| s == t))
                || ((q.topic.is_none() || lesson.topics.is_empty()) && on_page.contains(q.id))
        })
        .collect();
    let questions = steps_core::exam::mock(&selected, 10, crate::bank::now_ms() as u64);
    if questions.is_empty() {
        return false;
    }
    crate::bank::start(steps_core::exam::Mode::Timed, questions);
    ui.screen.set(Screen::Bank);
    true
}
