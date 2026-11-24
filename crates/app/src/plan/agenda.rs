//! Named lesson assignments for Today and the exam planner.
use crate::{Screen, Ui, content::Library};
use dioxus::prelude::*;
use steps_core::assignments::{Agenda, DayBudget, LessonWork, agendas};
use steps_core::lesson::Lesson;
use steps_core::plan::{DayPlan, Focus, Plan};
use study_ui::{
    AgendaLessonRow, AgendaOption, AgendaOverview, AgendaSelect, LessonAgendaCard, agenda_duration_options,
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
    let lessons_left = agenda.lessons_left;
    let minutes_left = agenda.minutes_left;
    let focus = super::focus_label(day.focus);
    let date = day.day.iso();
    let reserve = agenda.practice_minutes;
    let day_options = plan
        .days
        .iter()
        .enumerate()
        .map(|(value, day)| {
            let prefix = if value == 0 { "النهارده · " } else { "" };
            let label = format!("{prefix}{} · {}", day.day.iso(), super::focus_label(day.focus));
            AgendaOption { value, label }
        })
        .collect();
    let minute_options = agenda_duration_options(daily as usize, |minutes| {
        crate::i18n::count::count(minutes, &crate::i18n::count::MINUTE)
    });
    rsx! {
        LessonAgendaCard { class: "lesson-agenda", title: "واجب الدروس",
            overview: rsx! { AgendaOverview {
                lessons_label: "الدروس المتبقية",
                lessons_value: lessons_left.to_string(),
                time_label: "وقت الدروس المتبقي",
                time_value: crate::i18n::count::count(minutes_left, &crate::i18n::count::MINUTE),
            } },
            controls: rsx! {
                if !today_view && plan.days.len() > 1 {
                    AgendaSelect { label: "يوم الخطة", value: day_index, options: day_options,
                        on_select: move |i| {
                            selected.set(i);
                            notice.set(None);
                        },
                    }
                }
                AgendaSelect { label: "وقت المذاكرة اليومي", value: daily as usize, options: minute_options,
                    compact: true,
                    on_select: move |m: usize| {
                        let mut settings = super::SETTINGS.write();
                        settings.daily_minutes = m.clamp(5, 720) as u32;
                        super::save(&settings);
                    },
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

/// The same lesson assignments as Today, with actual activity from the study
/// log and an explicit deadline cell that never carries new lessons.
#[component]
pub(crate) fn LessonCalendar(data: std::rc::Rc<crate::stats::StudyData>) -> Element {
    use std::collections::BTreeMap;
    use steps_core::plan::Day;
    use study_ui::{CalendarDay, StudyCalendar, calendar_months};

    let ui = use_context::<Ui>();
    let today = data.clock.today();
    let selected = use_signal(|| today.0);
    let settings = super::SETTINGS.read().clone();
    let daily = settings.daily_minutes.clamp(5, 720);
    let plan = super::plan_for(&data, &settings);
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
    let date = Day(selected().clamp(start.0, end.0));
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
            (number == 1, day.weekday(), format!("{year:04}-{month:02}"))
        },
        |date| {
            let day = Day(date);
            let deadline = settings.exam == Some(day);
            let (done, reviewed) = counts(day);
            let (assigned, practice) =
                day_plan(day).map_or((0, false), |(p, a)| (a.portions.len(), p.focus != Focus::Rest));
            let phase = if deadline {
                "الامتحان"
            } else {
                day_plan(day).map_or("", |(p, _)| super::focus_label(p.focus))
            };
            CalendarDay {
                date,
                number: day.ymd().2.to_string(),
                label: format!(
                    "{} · {phase} · {assigned} دروس مقررة · {done} دروس خلصت · {reviewed} إجابات",
                    day.iso()
                ),
                planned: if practice { assigned.clamp(1, 4) as u8 } else { 0 },
                completed: (done + (reviewed as usize).div_ceil(10)).min(4) as u8,
                deadline,
            }
        },
    );
    let (done, reviewed) = counts(date);
    let iso = date.iso();
    rsx! {
        StudyCalendar {
            title: "تقويم المذاكرة", months,
            weekdays: ["سبت", "أحد", "اتنين", "تلات", "أربع", "خميس", "جمعة"].map(str::to_owned),
            today: today.0, selected, previous: "الشهر اللي فات", next: "الشهر الجاي",
            today_label: "النهارده", planned_label: "مخطط", completed_label: "اتعمل", deadline_label: "الامتحان",
            h3 { bdi { "{iso}" } if settings.exam == Some(date) { " · يوم الامتحان" } }
            if let Some((p, agenda)) = day_plan(date) {
                p { "{super::focus_label(p.focus)}" }
                if !agenda.portions.is_empty() {
                    ul { class: "study-agenda-preview", aria_label: "الدروس المقررة",
                        for portion in &agenda.portions {
                            {
                                let (lesson, group, _, finished) = lessons[portion.lesson];
                                rsx! { li { key: "{lesson.id}",
                                    button { class: "btn-link", onclick: move |_| crate::learn::open(ui, &lesson.id),
                                        bdi { "{lesson.title}" } }
                                    small { bdi { "{group} · {portion.minutes} د" } if finished { " · خلصته ✓" } }
                                } }
                            }
                        }
                    }
                }
                if agenda.practice_minutes > 0 {
                    p { "{agenda.practice_minutes} د للمراجعة وحل الأسئلة · {p.reviews} مراجعة متوقعة" }
                }
            }
            if date <= today {
                p { "{done} دروس خلصت · {reviewed} إجابات متسجّلة" }
                if let Some(lessons) = completed.get(&date) {
                    ul { class: "study-agenda-preview", aria_label: "الدروس اللي خلصت",
                        for lesson in lessons {
                            li { key: "{lesson.id}", bdi { "{lesson.title}" } }
                        }
                    }
                }
            }
            if let Some(minutes) = agendas.first().map(|agenda| agenda.unassigned_minutes).filter(|m| *m > 0) {
                p { class: "note", "الخطة محتاجة {minutes} دقيقة إضافية للدروس قبل أيام المراجعة." }
            }
        }
    }
}
