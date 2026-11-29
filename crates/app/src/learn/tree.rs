//! Curriculum routing adapted from batna-app main: crates/app/src/learn/tree.rs.

use super::{BookPages, LECTURES_VIEW, Shown, mark};
use crate::Ui;
use crate::content::Library;
use crate::courses::focus;
use crate::i18n::learn as tx;
use crate::parts::{ViewBar, sort_by};
use dioxus::prelude::*;
use steps_core::program::course_of;
use study_ui::{CurriculumBranch, CurriculumProgress, CurriculumTree};

#[derive(Clone, Default, PartialEq, Eq)]
pub(super) enum Selection {
    #[default]
    Automatic,
    Closed,
    Course(String),
    Lecture(String),
}

pub(super) static BROWSE: GlobalSignal<Selection> = Signal::global(Selection::default);
pub(super) static FULL_LECTURE: GlobalSignal<Option<String>> = Signal::global(|| None);

/// Resolve the open branches against the active course filter.
pub(super) fn selection(preferred: Option<String>) -> (Option<String>, Option<String>) {
    match BROWSE() {
        Selection::Closed => (None, None),
        Selection::Course(id) if focus::shows(&id) => (Some(id), None),
        Selection::Lecture(id) if focus::shows(&id) => (Some(course_of(&id).into()), Some(id)),
        _ => match preferred {
            Some(id) => (Some(course_of(&id).into()), Some(id)),
            None => (focus::current(), None),
        },
    }
}

/// A lecture's place in its course, in book order, whatever the list's sort.
fn number(lib: &Library, id: &str) -> Option<usize> {
    let course = course_of(id);
    lib.index.lectures.iter().filter(|e| course_of(&e.id) == course).position(|e| e.id == id).map(|i| i + 1)
}

/// Lessons done and written in these lectures.
fn tally<'a>(lib: &Library, ids: impl IntoIterator<Item = &'a str>) -> (usize, usize) {
    ids.into_iter()
        .filter_map(|id| lib.lessons.get(id))
        .flat_map(|f| f.lessons.iter())
        .fold((0, 0), |(d, n), l| (d + usize::from(super::mark(&l.id).is_some()), n + 1))
}

#[component]
pub(super) fn Catalog(course: Option<String>, lecture: Option<String>, next_id: Option<String>) -> Element {
    let ui = use_context::<Ui>();
    let lib = Library::get();
    let mut entries: Vec<_> = lib.index.lectures.iter().filter(|e| focus::shows(&e.id)).collect();
    let sort = LECTURES_VIEW.pick().sort;
    sort_by(
        &mut entries,
        sort,
        |entry| lib.lessons.get(&entry.id).is_some_and(|f| f.lessons.iter().any(|l| mark(&l.id).is_none())),
        |_| false,
        |entry| entry.title.clone(),
    );
    rsx! {
        div { class: "ls-catalog-tools", ViewBar { of: LECTURES_VIEW, sort_only: true } }
        CurriculumTree {
            for group in lib.by_course(entries, |e| e.id.as_str()) {
                {
                    let id = group.id.clone();
                    let active = course.as_ref() == Some(&id);
                    let lectures = group.rows.len();
                    let (done, total) = tally(lib, group.rows.iter().map(|e| e.id.as_str()));
                    rsx! {
                        CurriculumBranch { key: "{id}",
                            label: rsx! { "{group.short()}" },
                            expanded: Some(active),
                            progress: rsx! {
                                CurriculumProgress { done, total,
                                    label: rsx! { {tx::lectures_n(lectures)} " · " {tx::done_of(done, total)} }
                                }
                            },
                            onclick: move |_| *BROWSE.write() = if active { Selection::Closed } else { Selection::Course(id.clone()) },
                            if active {
                                ul {
                                    for entry in group.rows {
                                        {
                                            let id = entry.id.clone();
                                            let parent = group.id.clone();
                                            let has_lessons = lib.lessons.get(&id).is_some_and(|f| !f.lessons.is_empty());
                                            let active = lecture.as_ref() == Some(&id);
                                            let shown_id = id.clone();
                                            let (done, total) = tally(lib, [entry.id.as_str()]);
                                            rsx! {
                                                CurriculumBranch { key: "{entry.id}",
                                                    number: number(lib, &entry.id),
                                                    progress: rsx! {
                                                        CurriculumProgress { done, total,
                                                            label: rsx! { {tx::lessons_n(total)} " · " {tx::done_of(done, total)} }
                                                        }
                                                    },
                                                    label: rsx! {
                                                        bdi { dir: "ltr", lang: "en", "{entry.title}" }
                                                        if !has_lessons {
                                                            span { class: "small muted", " · {tx::WRITING}" }
                                                        }
                                                    },
                                                    reference: rsx! { BookPages { id: entry.id.clone(), pages: entry.pages, short: true } },
                                                    expanded: has_lessons.then_some(active),
                                                    onclick: move |_| {
                                                        if has_lessons {
                                                            *BROWSE.write() = if active {
                                                                Selection::Course(parent.clone())
                                                            } else {
                                                                Selection::Lecture(id.clone())
                                                            };
                                                        } else {
                                                            crate::lecture::open(ui, &id);
                                                        }
                                                    },
                                                    if active && has_lessons {
                                                        Shown { id: shown_id, next_id: next_id.clone() }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
