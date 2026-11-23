//! Named lesson assignments for Today and the exam planner.
use crate::{Screen, Ui, content::Library};
use dioxus::prelude::*;
use steps_core::assignments::{LessonWork, schedule};
use steps_core::lesson::Lesson;
use steps_core::plan::{DayPlan, Focus, Plan};

fn day_total(day: &DayPlan, minutes: u32) -> u32 {
    match super::SETTINGS.read().day_loads[day.day.weekday()] {
        steps_core::plan::DayLoad::Light => minutes.div_ceil(2),
        steps_core::plan::DayLoad::Normal => minutes,
        steps_core::plan::DayLoad::Heavy => minutes * 3 / 2,
    }
}

fn available(day: &DayPlan, minutes: u32) -> u32 {
    if !matches!(day.focus, Focus::Learn) {
        return 0;
    }
    // The rest of a normal day is reserved for reviews and practice.
    day_total(day, minutes) * 2 / 3
}

fn catalog(today: steps_core::plan::Day) -> Vec<(&'static Lesson, &'static str, u32, bool)> {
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
            let steps = lesson.steps.len().max(1);
            let done = crate::learn::resume_step(&lesson.id).unwrap_or_default().min(steps - 1);
            let minutes =
                (u64::from(lesson.minutes.max(1)) * (steps - done) as u64).div_ceil(steps as u64) as u32;
            let course = lib.program.course_for(lecture);
            let group = course.map_or(lecture, |c| c.short.as_str());
            Some((lesson, group, minutes, mark.is_some()))
        })
        .collect()
}

#[component]
pub(crate) fn LessonAgenda(plan: Plan) -> Element {
    let ui = use_context::<Ui>();
    let mut selected = use_signal(|| 0usize);
    let mut notice = use_signal(|| None::<String>);
    let today = plan.days.first().map(|first| first.day);
    let catalog = use_memo(use_reactive!(|(today)| today.map(catalog).unwrap_or_default()));
    if today.is_none() {
        return rsx! {};
    }
    let day_index = selected().min(plan.days.len() - 1);
    let day = &plan.days[day_index];
    let daily = super::SETTINGS.read().daily_minutes.clamp(5, 720);
    let lessons = catalog.read();
    let work: Vec<_> = lessons
        .iter()
        .map(|(_, group, minutes, _)| LessonWork { group: group.to_string(), minutes: *minutes })
        .collect();
    let capacities: Vec<_> = plan.days.iter().map(|d| available(d, daily)).collect();
    let agenda = schedule(&work, &capacities);
    let rows = &agenda.days[day_index];
    let remaining = agenda.unassigned_minutes;
    let planned: u32 = rows.iter().map(|p| p.minutes).sum();
    let focus = super::focus_label(day.focus);
    let date = day.day.iso();
    let reserve = if day.focus == Focus::Rest { 0 } else { day_total(day, daily).saturating_sub(planned) };
    rsx! {
        crate::ui::Card { class: "lesson-agenda",
            div { class: "section-head", h2 { "واجب الدروس" }
                label { "الوقت اليومي "
                    select { aria_label: "وقت المذاكرة في اليوم", value: "{daily}",
                        onchange: move |e| if let Ok(m) = e.value().parse::<u32>() {
                            let mut settings = super::SETTINGS.write();
                            settings.daily_minutes = m.clamp(5, 720);
                            super::save(&settings);
                        },
                        for m in [5,10,15,20,30,45,60,90,120,180,240,360,480,720] {
                            option { value: "{m}", selected: daily == m, "{m} د" }
                        }
                    }
                }
            }
            label { "اليوم "
                select { aria_label: "يوم الخطة", value: "{day_index}",
                    onchange: move |e| if let Ok(i) = e.value().parse() { selected.set(i); notice.set(None); },
                    for (i,d) in plan.days.iter().enumerate() {
                        option { value: "{i}", selected: day_index == i,
                            if i == 0 { "النهارده · " }
                            "{d.day.iso()} · {super::focus_label(d.focus)}"
                        }
                    }
                }
            }
            if !rows.is_empty() {
                ul { class: "tap-list", aria_label: "الدروس المطلوبة",
                    for p in rows {
                        {
                            let (lesson,group,estimate,done) = lessons[p.lesson];
                            let id = lesson.id.as_str();
                            let portion = p.minutes;
                            let slice = portion < estimate;
                            rsx! { li { key: "{date}-{id}", class: "agenda-row",
                                button { class: "btn-link", onclick: move |_| crate::learn::open(ui,id),
                                    strong { "{lesson.title}" }
                                }
                                span { class: "small muted", "{group} · {portion} د"
                                    if slice { " · جزء من الدرس" }
                                    if done { " · خلصته ✓" }
                                }
                                button { class: "btn btn-secondary", onclick: move |_| {
                                    if !start_quiz(ui,lesson) { notice.set(Some(format!("مفيش أسئلة اختيار من متعدد مرتبطة بدرس «{}» لسه.",lesson.title))); }
                                }, "اختبار الدرس" }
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
