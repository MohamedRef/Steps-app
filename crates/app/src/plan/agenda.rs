//! Named lesson assignments for Today and the exam planner.
use crate::{Screen, Ui, content::Library};
use dioxus::prelude::*;
use steps_core::assignments::{Agenda, DayBudget, LessonWork, agenda, unfinished_lesson_minutes};
use steps_core::lesson::Lesson;
use steps_core::plan::{DayPlan, Focus, Plan};
use study_ui::{AgendaDays, AgendaLessonRow, AgendaOverview, AgendaSelect, LessonAgendaCard};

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
            let done = crate::learn::resume_step(&lesson.id).unwrap_or_default();
            let minutes = unfinished_lesson_minutes(lesson.minutes, lesson.steps.len(), done);
            let course = lib.program.course_for(lecture);
            let group = course.map_or(lecture, |c| c.short.as_str());
            Some((lesson, group, minutes, mark.is_some()))
        })
        .collect()
}

type LessonEntry = (&'static Lesson, &'static str, u32, bool);

fn lesson_agenda(plan: &Plan, lessons: &[LessonEntry], daily: u32, selected: usize) -> Option<Agenda> {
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
    agenda(&work, &budgets, selected, |index| lessons[index].3)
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
    let Some(agenda) = lesson_agenda(&plan, &lessons, daily, selected()) else { return rsx! {} };
    let day_index = agenda.index;
    let day = &plan.days[day_index];
    let rows = &agenda.portions;
    let remaining = agenda.unassigned_minutes;
    let lessons_left = agenda.lessons_left;
    let minutes_left = agenda.minutes_left;
    let focus = super::focus_label(day.focus);
    let date = day.day.iso();
    let reserve = agenda.practice_minutes;
    let days_label = if day_index == 0 { "أيام تانية".to_string() } else { date.clone() };
    rsx! {
        LessonAgendaCard { class: "lesson-agenda", title: "واجب الدروس",
            overview: rsx! { AgendaOverview {
                lessons_label: "الدروس المتبقية",
                lessons_value: lessons_left.to_string(),
                time_label: "وقت الدروس المتبقي",
                time_value: crate::i18n::count::count(minutes_left, &crate::i18n::count::MINUTE),
            } },
            controls: rsx! {
                if plan.days.len() > 1 || !today_view {
                    AgendaDays { label: days_label, always_visible: !today_view,
                        AgendaSelect { label: "يوم الخطة", value: day_index, on_select: move |i| {
                            selected.set(i);
                            notice.set(None);
                        },
                            for (i, d) in plan.days.iter().enumerate() {
                                option { value: "{i}", selected: day_index == i,
                                    if i == 0 { "النهارده · " }
                                    "{d.day.iso()} · {super::focus_label(d.focus)}"
                                }
                            }
                        }
                    }
                }
                AgendaSelect { label: "وقت المذاكرة اليومي", aria_label: "وقت المذاكرة في اليوم",
                    value: daily as usize, on_select: move |m: usize| {
                        let mut settings = super::SETTINGS.write();
                        settings.daily_minutes = m.clamp(5, 720) as u32;
                        super::save(&settings);
                    },
                    for m in [5, 10, 15, 20, 30, 45, 60, 90, 120, 180, 240, 360, 480, 720] {
                        option { value: "{m}", selected: daily == m,
                            {crate::i18n::count::count(m, &crate::i18n::count::MINUTE)}
                        }
                    }
                }
            },
            if !rows.is_empty() {
                ul { class: "tap-list study-agenda-list", aria_label: "الدروس المطلوبة",
                    for p in rows {
                        {
                            let (lesson,group,estimate,done) = lessons[p.lesson];
                            let id = lesson.id.as_str();
                            let portion = p.minutes;
                            let slice = portion < estimate;
                            rsx! { AgendaLessonRow { key: "{date}-{id}", title: lesson.title.clone(),
                                title_class: "btn-link", test_class: "btn btn-secondary", test_label: "اختبار الدرس",
                                on_open: move |_| crate::learn::open(ui,id),
                                detail: rsx! {
                                span { class: "small muted", "{group} · {portion} د"
                                    if slice { " · جزء من الدرس" }
                                    if done { " · خلصته ✓" }
                                } },
                                on_test: move |_| {
                                    if !start_quiz(ui,lesson) { notice.set(Some(format!("مفيش أسئلة اختيار من متعدد مرتبطة بدرس «{}» لسه.",lesson.title))); }
                                },
                            }}
                        }
                    }
                }
            } else if day.focus == Focus::Learn {
                p { "مفيش درس جديد مطلوب في اليوم ده." }
            } else {
                p { "{focus}" }
            }
            if reserve > 0 { p { class: "small muted", "{reserve} د متاحة للمراجعة وحل الأسئلة." } }
            if remaining > 0 { p { class: "note", "فاضل {remaining} دقيقة دروس خارج الوقت المتاح. تقدر تزود وقت اليوم أو تغيّر موعد الامتحان." } }
            if let Some(message) = notice() { p { role: "status", "{message}" } }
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
