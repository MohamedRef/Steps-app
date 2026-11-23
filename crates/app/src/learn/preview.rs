//! Read a cited step in the book sheet without mounting a player or recording an attempt.
use super::text::{Line, Rich};
use dioxus::prelude::*;
use steps_core::lesson::{Step, StepBody};

#[component]
pub(crate) fn StepPreview(step: &'static Step, of: String) -> Element {
    use_context_provider(|| super::inline_ref::Source {
        id: of.clone(),
        book: steps_core::content::PRIMARY_SOURCE.into(),
        page: step.page,
        quote: step.quote.clone(),
        held: None,
    });
    match &step.body {
        StepBody::Figure { title, svg, image, alt, caption } => rsx! {
            figure {
                if let Some(title) = title { strong { Line { text: title.clone() } } }
                if let Some(image) = image {
                    img { src: image.data.clone(), alt: alt.clone() }
                    if let (Some(author), Some(license)) = (&image.credit, &image.license) {
                        small { bdi { "{author} · {license}" } }
                    }
                } else {
                    div { role: "img", aria_label: alt.clone(), dangerous_inner_html: svg.clone() }
                }
                figcaption { Rich { text: caption.clone() } }

            }
        },
        StepBody::Table { title, columns, rows, .. } => rsx! {
            div { class: "bk-preview-table",
                table {
                    caption { Line { text: title.clone() } }
                    thead { tr { for col in columns { th { scope: "col", Line { text: col.clone() } } } } }
                    tbody { for row in rows { tr { for cell in row { td { Line { text: cell.clone() } } } } } }
                }
            }
        },
        StepBody::Mnemonic { word, parts, hook } => rsx! {
            strong { Line { text: word.clone() } }
            dl { for part in parts { dt { Line { text: part.key.clone() } } dd { Rich { text: part.text.clone() } } } }
            if let Some(hook) = hook { Rich { text: hook.clone() } }
        },
        StepBody::Try { items } => rsx! {
            for id in items {
                if let Some((_, item)) = super::practice::find(id) {
                    div { key: "{id}",
                        Rich { text: crate::study::short_text(item) }
                        if let Some(quote) = &item.src.quote { blockquote { {quote.as_str()} } }
                    }
                }
            }
        },
        StepBody::Check { .. } | StepBody::Order { .. } | StepBody::Match { .. } | StepBody::Sort { .. } => {
            rsx! {
                super::steps::AnsweredBefore { body: step.body.clone() }
            }
        }
        StepBody::Case { stem, steps } => rsx! {
            Rich { text: stem.clone() }
            for part in steps {
                if let Some(text) = &part.reveal { Rich { text: text.clone() } }
                strong { Line { text: part.question.clone() } }
                if let Some(answer) = part.answer.and_then(|i| part.options.get(i)) { Rich { text: answer.clone() } }
                Rich { text: part.why.clone() }
            }
        },
        StepBody::Explain { title, text } => rsx! {
            if let Some(title) = title { strong { Line { text: title.clone() } } }
            Rich { text: text.clone() }
        },
        StepBody::Aside { text, .. } => rsx! { Rich { text: text.clone() } },
        StepBody::Reveal { prompt, answer } => {
            rsx! { strong { Line { text: prompt.clone() } } Rich { text: answer.clone() } }
        }
        StepBody::Update { text, reference } => {
            rsx! { Rich { text: text.clone() } small { bdi { "{reference}" } } }
        }
    }
}
