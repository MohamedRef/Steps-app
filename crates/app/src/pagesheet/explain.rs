//! Which lesson steps explain a book page (#831): the page sheet lists them
//! so a page leads to its explanation, and the lecture's book-order outline
//! uses the same list.

use crate::content::Library;
use dioxus::prelude::*;

use super::{Scope, in_scope};

/// One lesson step that cites a page.
#[derive(Clone, Debug, PartialEq)]
pub struct Explain {
    pub lesson: String,
    pub title: String,
    /// 0-based step index.
    pub step: usize,
}

/// Every lesson step citing `page` in `scope`'s book, in book order
/// (lecture, then lesson, then step).
pub fn explains(lib: &Library, page: u32, scope: &Scope) -> Vec<Explain> {
    lib.all_lessons()
        .filter(|(lec, _)| in_scope(lib, scope, lec))
        .flat_map(|(_, l)| {
            l.steps.iter().enumerate().filter(|(_, s)| s.page == Some(page)).map(|(k, _)| Explain {
                lesson: l.id.clone(),
                title: l.title.clone(),
                step: k,
            })
        })
        .collect()
}

/// Keep the current attempt and the sheet mounted while reading a reference.
#[component]
pub(super) fn ExplanationList(entries: Vec<Explain>, held: bool) -> Element {
    let mut selected = use_signal(|| None::<usize>);
    rsx! {
        ul { class: "tap-list bk-explain-list",
            for (i, e) in entries.iter().enumerate() {
                li { key: "{e.lesson}#{e.step}",
                    button {
                        class: "tap tap-row bk-explain-row",
                        aria_expanded: selected() == Some(i),
                        aria_controls: "bk-step-{e.lesson}-{e.step}",
                        onclick: move |_| {
                            let next = (selected() != Some(i)).then_some(i);
                            selected.set(next);
                        },
                        span { class: "tap-row-main",
                            {e.title.as_str()}
                            span { class: "muted small", "خطوة {e.step + 1}" }
                        }
                        span { class: "bk-disclosure", aria_hidden: "true", "⌄" }
                    }
                    div { id: "bk-step-{e.lesson}-{e.step}", hidden: selected() != Some(i),
                        if selected() == Some(i) {
                            if held {
                                p { class: "bk-step-preview muted", {crate::i18n::book::QUOTE_HELD} }
                            } else if let Some(step) = Library::get().lesson(&e.lesson).and_then(|(_, l)| l.steps.get(e.step)) {
                                div { class: "bk-step-preview", crate::learn::StepPreview { step, of: e.lesson.clone() } }
                            }
                        }
                    }
                }
            }
        }
    }
}
