//! A VQ question's figure, above its options: at most as wide as the card,
//! and a tap opens it full size over the screen. Its educational objective,
//! with the explanation, and the video that explains it. And the `VQ-0001`
//! chip a question-bank item shows where a First Aid item shows its page.

use dioxus::prelude::*;

use super::CSS;
use crate::content::Library;
use crate::i18n::vq as tx;

/// Nothing when the question has no figure (or isn't a VQ question).
#[component]
pub fn Figure(item_id: String) -> Element {
    let lib = Library::get();
    let src = lib.vq.image(&item_id).map(str::to_owned).or_else(|| crate::ownq::image_url(&item_id));
    let Some(src) = src else {
        // One of his own, whose figure another device is still sending.
        if crate::ownq::image_waiting(&item_id) {
            return rsx! { p { class: "muted small ownq-wait", role: "status", {crate::i18n::ownq::WAITING_FIGURE} } };
        }
        return rsx! {};
    };
    let name = super::name(&item_id).or_else(|| crate::ownq::name(&item_id)).unwrap_or_default();
    let alt = tx::figure_alt(&name);
    let mut big = use_signal(|| false);
    rsx! {
        style { {CSS.text()} }
        button {
            class: "vq-figure",
            r#type: "button",
            title: tx::FIGURE_ZOOM,
            aria_label: "{tx::FIGURE_ZOOM}: {alt}",
            onclick: move |e| {
                // Inside an answer or a row with its own action, only the figure opens.
                e.stop_propagation();
                big.set(true);
            },
            img { src: "{src}", alt: "{alt}", decoding: "async" }
        }
        if big() {
            div {
                class: "vq-full",
                role: "dialog",
                aria_modal: "true",
                aria_label: "{alt}",
                tabindex: "-1",
                onkeydown: move |e: KeyboardEvent| {
                    if e.key() == Key::Escape {
                        big.set(false);
                    }
                },
                onmounted: move |e: MountedEvent| async move {
                    let _ = e.set_focus(true).await;
                },
                header { class: "vq-full-bar",
                    button {
                        class: "icon-button",
                        r#type: "button",
                        "data-back": "true",
                        "aria-keyshortcuts": "Escape",
                        aria_label: tx::FIGURE_CLOSE,
                        title: tx::FIGURE_CLOSE,
                        onclick: move |_| big.set(false),
                        "×"
                    }
                    bdi { class: "vq-full-name", dir: "ltr", "{name}" }
                }
                div { class: "vq-full-scroll", dir: "ltr",
                    img { src: "{src}", alt: "{alt}" }
                }
            }
        }
    }
}

/// The question's educational objective, after the why lines of its
/// explanation; nothing when it has none. English, as it was written: an
/// open item's `objective`, a VQ question's from its sealed file, or one of
/// his own. Drawn by `study_ui::Objective`, shared with Batna.
#[component]
pub fn Objective(item_id: String) -> Element {
    let lib = Library::get();
    let lecture = steps_core::program::lecture_of(&item_id);
    let open = lib
        .lectures
        .get(lecture)
        .and_then(|l| l.items.iter().find(|i| i.id == item_id))
        .and_then(|i| i.body.objective().map(str::to_owned));
    let text = open
        .or_else(|| lib.vq.objective(&item_id).map(str::to_owned))
        .or_else(|| lib.mine.get(&item_id).and_then(|q| q.objective.clone()));
    let Some(text) = text else { return rsx! {} };
    rsx! {
        study_ui::Objective { heading: tx::OBJECTIVE, text, class: "vq-objective", lang: "en", dir: "ltr" }
    }
}

/// The video that explains the question, after its objective: its title,
/// which opens it in the browser, and its link, to read or copy. The app
/// never plays or fetches it. Nothing when the question has none.
#[component]
pub fn VideoLink(item_id: String) -> Element {
    let lib = Library::get();
    let video =
        lib.vq.video(&item_id).cloned().or_else(|| lib.mine.get(&item_id).and_then(|q| q.video.clone()));
    let Some(video) = video else { return rsx! {} };
    let url = video.url();
    // His own may come without a title: the link stands for it.
    let title = if video.title.trim().is_empty() { url.clone() } else { video.title.clone() };
    let mut copied = use_signal(|| false);
    rsx! {
        style { {CSS.text()} }
        aside { class: "note vq-video",
            h3 { class: "vq-video-head", {tx::VIDEO} }
            button {
                class: "tap tap-plain vq-video-open",
                r#type: "button",
                title: tx::VIDEO_OPEN,
                onclick: {
                    let url = url.clone();
                    move |e: MouseEvent| {
                        e.stop_propagation();
                        if let Err(err) = crate::cloud::open_url(&url) {
                            crate::diag::report!("the question's video didn't open: {err}");
                        }
                    }
                },
                span { class: "vq-video-play", aria_hidden: "true", "▶" }
                bdi { class: "vq-video-title", lang: "en", dir: "ltr", "{title}" }
            }
            div { class: "vq-video-link",
                bdi { class: "vq-video-url", lang: "en", dir: "ltr", "{url}" }
                button {
                    class: "btn btn-tonal vq-video-copy",
                    r#type: "button",
                    onclick: move |e: MouseEvent| {
                        e.stop_propagation();
                        crate::qbank::copy_text(&url);
                        copied.set(true);
                    },
                    if copied() { {tx::VIDEO_COPIED} } else { {tx::VIDEO_COPY} }
                }
            }
        }
    }
}

/// `VQ-0001` in place of a page chip. The bank has no page to open, so it
/// is a label, not a button.
#[component]
pub fn SourceChip(label: String) -> Element {
    rsx! {
        span { class: "chip vq-chip", bdi { dir: "ltr", lang: "en", "{label}" } }
    }
}
