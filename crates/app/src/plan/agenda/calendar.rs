use super::super::{SETTINGS, focus_label, plan_for};
use super::{catalog, lesson_agendas};
use crate::{Ui, content::Library, i18n::calendar as tx};
use dioxus::prelude::*;
use steps_core::lesson::Lesson;

/// The same lesson assignments as Today, with actual activity from the study
/// log and an explicit deadline cell that never carries new lessons.
#[component]
pub(crate) fn LessonCalendar(data: std::rc::Rc<crate::stats::StudyData>) -> Element {
    use std::collections::BTreeMap;
    use steps_core::plan::{Day, Focus};
    use study_ui::{CalendarDay, CalendarLesson, StudyCalendar, calendar_months};

    let ui = use_context::<Ui>();
    let today = data.clock.today();
    let selected = use_signal(|| today.0);
    let settings = SETTINGS.read().clone();
    let daily = settings.daily_minutes.clamp(5, 720);
    let plan = plan_for(&data, &settings);
    let lessons = catalog(today);
    let agendas = lesson_agendas(&plan, &lessons, daily);

    let mut completed = BTreeMap::<Day, Vec<&Lesson>>::new();
    for (_, lesson) in Library::get().all_lessons() {
        if let Some(mark) = crate::learn::mark(&lesson.id) {
            completed.entry(data.clock.day_of(mark.done_ms)).or_default().push(lesson);
        }
    }
    let mut answers = BTreeMap::<Day, u32>::new();
    for event in &data.events {
        *answers.entry(data.clock.day_of(event.at_ms)).or_default() += 1;
    }
    let first = completed.keys().chain(answers.keys()).copied().fold(today, Day::min);
    let last = settings.exam.unwrap_or(today).max(today);
    let (year, month, _) = first.ymd();
    let start = Day::from_ymd(year, month, 1).unwrap_or(first);
    let (year, month, _) = last.ymd();
    let after = if month == 12 { Day::from_ymd(year + 1, 1, 1) } else { Day::from_ymd(year, month + 1, 1) };
    let end = after.map_or(last, |d| d.plus(-1));
    let requested = Day(selected());
    let date = if (start..=end).contains(&requested) { requested } else { today };
    let day_plan = |day: Day| {
        let i = usize::try_from(today.until(day)).ok()?;
        Some((plan.days.get(i)?, agendas.get(i)?))
    };
    let counts = |day: Day| {
        let done = completed.get(&day).map_or(0, Vec::len);
        let reviewed = answers.get(&day).copied().unwrap_or(0);
        (done, reviewed)
    };
    let months = calendar_months(
        start.0,
        end.0,
        |date| {
            let day = Day(date);
            let (year, month, number) = day.ymd();
            (number == 1, day.weekday(), format!("{} {year}", crate::i18n::plan::MONTHS[month as usize - 1]))
        },
        |date| {
            let day = Day(date);
            let deadline = settings.exam == Some(day);
            let (done, reviewed) = counts(day);
            let (assigned, practice) =
                day_plan(day).map_or((0, false), |(p, a)| (a.portions.len(), p.focus != Focus::Rest));
            let phase =
                if deadline { tx::EXAM } else { day_plan(day).map_or("", |(p, _)| focus_label(p.focus)) };
            let minutes = day_plan(day).map_or(0, |(_, agenda)| agenda.scheduled_minutes());
            CalendarDay {
                workload: (minutes > 0).then(|| format!("{minutes} د")),
                date,
                number: day.ymd().2.to_string(),
                label: tx::cell(&day.iso(), phase, assigned, done, reviewed),
                planned: if practice { assigned.clamp(1, 4) as u8 } else { 0 },
                completed: (done + (reviewed as usize).div_ceil(10)).min(4) as u8,
                deadline,
            }
        },
    );
    let (done, reviewed) = counts(date);
    let heading = super::super::long_date(date);
    rsx! {
        StudyCalendar {
            title: tx::TITLE, months,
            weekdays: ["سبت", "أحد", "اتنين", "تلات", "أربع", "خميس", "جمعة"].map(str::to_owned),
            today: today.0, selected, previous: tx::PREVIOUS, next: tx::NEXT,
            week_navigation: [tx::PREVIOUS_WEEK.to_owned(), tx::NEXT_WEEK.to_owned()],
            today_label: tx::TODAY, planned_label: tx::PLANNED, completed_label: tx::COMPLETED, deadline_label: tx::EXAM,
            div { class: "study-calendar-day-heading",
                h3 { bdi { "{heading}" } if settings.exam == Some(date) { {tx::EXAM_DAY} } }
                if let Some((p, _)) = day_plan(date) { small { "{focus_label(p.focus)}" } }
            }
            if let Some((p, agenda)) = day_plan(date) {
                if !agenda.portions.is_empty() {
                    ul { class: "study-calendar-lessons", aria_label: tx::ASSIGNED,
                        for portion in &agenda.portions {
                            {
                                let (lesson, group, _, finished) = lessons[portion.lesson];
                                rsx! { CalendarLesson { key: "{lesson.id}", title: lesson.title.clone(),
                                    group: group.to_owned(), duration: format!("{} د", portion.minutes),
                                    completed_label: finished.then(|| crate::i18n::lesson_cards::DONE.to_owned()),
                                    on_open: move |_| crate::learn::open(ui, &lesson.id),
                                } }
                            }
                        }
                    }
                }
                if agenda.practice_minutes > 0 {
                    p { {tx::practice(agenda.practice_minutes, p.reviews)} }
                }
            }
            if date <= today {
                p { {tx::actual(done, reviewed)} }
                if let Some(lessons) = completed.get(&date) {
                    ul { class: "study-calendar-finished", aria_label: tx::FINISHED,
                        for lesson in lessons {
                            li { key: "{lesson.id}", bdi { "{lesson.title}" } }
                        }
                    }
                }
            }
            if let Some(minutes) = agendas.first().map(|agenda| agenda.unassigned_minutes).filter(|m| *m > 0) {
                p { class: "note", {tx::over_budget(minutes)} }
            }
        }
    }
}
