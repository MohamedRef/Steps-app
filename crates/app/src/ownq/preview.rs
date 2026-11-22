//! Read-only question preview, with figures from the archive before saving.

use std::rc::Rc;

use dioxus::prelude::*;
use steps_core::ownq::{Image, letter};

use super::report::{Line, set_name};
use crate::i18n::ownq as tx;

/// Share the archive's validated figures with the preview without copying the bytes.
pub type Figures = Rc<[(Image, Vec<u8>)]>;

#[component]
pub(super) fn QuestionPreview(
    line: Line,
    done: bool,
    figures: Figures,
    onclose: EventHandler<()>,
) -> Element {
    let ui = use_context::<crate::Ui>();
    let settings = use_context::<crate::settings::SettingsNav>();
    let q = &line.question;
    let figure = q.image.as_ref().and_then(|image| {
        if done {
            super::image_url(&line.item_id)
        } else {
            figures
                .iter()
                .find(|(candidate, _)| candidate.sha256 == image.sha256)
                .map(|(_, bytes)| super::image_data_url(image, bytes))
        }
    });
    let bank = set_name(&q.category);
    let item = line.item_id.clone();
    rsx! {
        dialog {
            class: "ownq-preview",
            role: "dialog",
            aria_modal: "true",
            aria_labelledby: "ownq-preview-title",
            onmounted: move |_| {
                document::eval(r#"
                    const dialog = document.querySelector('.ownq-preview');
                    if (dialog && !dialog.open) {
                        const opener = document.activeElement;
                        dialog.showModal();
                        const observer = new MutationObserver(() => {
                            if (dialog.isConnected) return;
                            observer.disconnect();
                            if (opener?.isConnected) opener.focus({ preventScroll: true });
                        });
                        observer.observe(document.body, { childList: true, subtree: true });
                    }
                "#);
            },
            onkeydown: move |event: KeyboardEvent| {
                if event.key() == Key::Escape {
                    event.prevent_default();
                    onclose.call(());
                }
            },
            header { class: "ownq-preview-head",
                h3 { id: "ownq-preview-title", "{tx::PREVIEW} · " bdi { dir: "ltr", "{q.id}" } }
                button {
                    class: "icon-button ownq-preview-close",
                    "data-back": "true",
                    aria_label: crate::i18n::settings::CLOSE,
                    onclick: move |_| onclose.call(()),
                    "×"
                }
            }
            div { class: "ownq-preview-body",
                p { class: "muted small", bdi { "{bank}" } " · " bdi { "{line.place}" }
                    if let Some(page) = q.page { " · {tx::page(page)}" }
                }
                if !line.changes.is_empty() {
                    p { class: "small", {tx::changed(&line.changes, line.was, line.answer)} }
                }
                p { class: "ownq-preview-text", dir: "auto", "{q.stem}" }
                if let Some(src) = figure {
                    img { class: "ownq-preview-figure", src, alt: crate::i18n::vq::figure_alt(&q.id) }
                } else if q.image.is_some() {
                    p { class: "muted small", {tx::WAITING_FIGURE} }
                }
                ol { class: "ownq-preview-options", role: "list",
                    for (i, option) in q.options.iter().enumerate() {
                        li { key: "{i}", class: "ownq-preview-option",
                            "data-correct": if i == q.answer { "true" } else { "false" },
                            strong { dir: "ltr", "{letter(i)}." }
                            div {
                                p { class: "ownq-preview-text", dir: "auto", "{option}" }
                                if let Some(why) = q.why.get(i) {
                                    p { class: "muted small ownq-preview-text", dir: "auto", "{why}" }
                                }
                            }
                        }
                    }
                }
                p { strong { {tx::answer(line.answer)} } }
                if let Some(text) = &q.explanation {
                    h4 { {tx::EXPLANATION} }
                    p { class: "ownq-preview-text", dir: "auto", "{text}" }
                }
                if let Some(text) = &q.objective {
                    h4 { lang: "en", dir: "ltr", {crate::i18n::vq::OBJECTIVE} }
                    p { class: "ownq-preview-text", dir: "auto", "{text}" }
                }
                if let Some(video) = &q.video {
                    p { "{tx::VIDEO} · " bdi { dir: "auto", "{video.title}" }
                        " · " bdi { dir: "ltr", "https://www.youtube.com/watch?v={video.youtube}" }
                    }
                }
                if !q.tags.is_empty() {
                    p { class: "muted small", bdi { dir: "auto", {q.tags.join(" · ")} } }
                }
            }
            if done {
                footer { class: "ownq-preview-foot",
                    button {
                        class: "btn btn-secondary",
                        onclick: move |_| {
                            onclose.call(());
                            settings.close();
                            crate::bank::open_question(ui, &item);
                        },
                        {tx::OPEN_QUESTION}
                    }
                }
            }
        }
    }
}
