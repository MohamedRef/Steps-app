//! Inline page and slide citations in rich study text. Offsets are in the
//! original UTF-8 text so bold, highlighted and bidirectional runs survive.
use crate::content::Library;
use crate::i18n::book as tx;
use dioxus::prelude::*;
use regex::Regex;
use std::{collections::BTreeSet, ops::Range, sync::OnceLock};
use steps_core::lesson::Span;

#[derive(Clone)]
pub(crate) struct Source {
    pub id: String,
    pub book: String,
    pub page: Option<u32>,
    pub quote: Option<String>,
    pub held: Option<Memo<bool>>,
}

fn reference_pattern() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?i)\b(?:(?:ال)?صفحات|(?:ال)?صفحة|ص|(?:ال)?سلايد(?:ات)?|slides?|pages?|pp?\.)[ \t]*([0-9٠-٩۰-۹]+)(?:\s*[-–—]\s*([0-9٠-٩۰-۹]+))?\b").unwrap())
}

fn number(s: &str) -> Option<u32> {
    s.chars().try_fold(0u32, |n, c| {
        let d = match c {
            '٠'..='٩' => c as u32 - '٠' as u32,
            '۰'..='۹' => c as u32 - '۰' as u32,
            _ => c.to_digit(10)?,
        };
        n.checked_mul(10)?.checked_add(d)
    })
}

fn slice(spans: &[Span], range: Range<usize>) -> Vec<Span> {
    let mut pos = 0;
    spans
        .iter()
        .filter_map(|s| {
            let start = pos;
            pos += s.text.len();
            let a = start.max(range.start);
            let b = pos.min(range.end);
            (a < b).then(|| Span { text: s.text[a - start..b - start].into(), ..s.clone() })
        })
        .collect()
}

impl Source {
    fn excerpt(&self, lo: u32, hi: u32, preceding: &[Span]) -> String {
        if self.held.is_some_and(|held| held()) {
            return tx::QUOTE_HELD.into();
        }
        let lib = Library::get();
        let scope = crate::pagesheet::scope(lib, &self.id);
        let mut quotes = BTreeSet::new();
        for (id, lecture) in &lib.lectures {
            if !crate::pagesheet::in_scope(lib, &scope, id) {
                continue;
            }
            for item in &lecture.items {
                if item.src.book_id() == self.book
                    && (lo..=hi).contains(&item.src.page)
                    && let Some(q) = item.src.quote.as_deref()
                {
                    quotes.insert(q.trim());
                }
            }
            if self.book == steps_core::content::PRIMARY_SOURCE
                && let Some(file) = lib.lessons.get(id)
            {
                for step in file.lessons.iter().flat_map(|l| &l.steps) {
                    if step.page.is_some_and(|p| (lo..=hi).contains(&p))
                        && let Some(q) = step.quote.as_deref()
                    {
                        quotes.insert(q.trim());
                    }
                }
            }
        }
        quotes.remove("");
        // A verbatim term immediately before the citation can identify a
        // different passage from the one the current step is teaching.
        if let Some(term) = preceding
            .iter()
            .rev()
            .find(|s| s.text.chars().any(char::is_alphanumeric))
            .filter(|s| s.latin)
            .map(|s| s.text.trim().to_lowercase())
            .filter(|s| s.len() >= 4)
        {
            let mut matched = quotes.iter().filter(|q| q.to_lowercase().contains(&term));
            if let Some(q) = matched.next()
                && matched.next().is_none()
            {
                return steps_core::quote::plain(q);
            }
        }
        if self.page.is_some_and(|p| (lo..=hi).contains(&p))
            && let Some(q) = self.quote.as_deref().filter(|q| !q.trim().is_empty())
        {
            return steps_core::quote::plain(q);
        }
        if quotes.len() == 1 {
            return steps_core::quote::plain(quotes.first().unwrap());
        }
        if quotes.is_empty() {
            return tx::NO_INLINE_QUOTE.into();
        }
        let passages: Vec<_> = quotes.into_iter().map(steps_core::quote::plain).collect();
        format!("{}\n\n{}", tx::INLINE_PAGE_PASSAGES, passages.join("\n\n"))
    }
}

pub(super) fn line(spans: Vec<Span>, source: Option<&Source>, button: bool) -> Element {
    let Some(source) = source else {
        return super::text::runs(spans);
    };
    let plain: String = spans.iter().map(|s| s.text.as_str()).collect();
    let mut end = 0;
    let mut parts = Vec::new();
    for hit in reference_pattern().captures_iter(&plain) {
        let matched = hit.get(0).unwrap();
        let Some(lo) = number(&hit[1]).filter(|n| *n > 0) else { continue };
        let hi = hit.get(2).and_then(|m| number(m.as_str())).unwrap_or(lo);
        if hi < lo {
            continue;
        }
        let before = slice(&spans, end..matched.start());
        let hint = source.excerpt(lo, hi, &before);
        parts.push(super::text::runs(before));
        let label = matched.as_str();
        parts.push(if button {
            rsx! { button { class: "inline-ref", r#type: "button", "data-inline-hint": "true", "data-peek": hint.clone(),
                aria_label: "{label}", "aria-description": hint, bdi { "{label}" } } }
        } else {
            // A Line is also used inside answer buttons. Keep its text valid
            // inside a control and let the enclosing button handle activation.
            rsx! { span { class: "inline-ref", "data-peek": hint, bdi { "{label}" } } }
        });
        end = matched.end();
    }
    if end == 0 {
        return super::text::runs(spans);
    }
    parts.push(super::text::runs(slice(&spans, end..plain.len())));
    rsx! { for part in parts { {part} } }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_references_accept_script_digits_and_ranges_without_matching_identifiers() {
        let line = "AS4، الصفحات ۱۲–١٤، ص ٣٧، page 25، slides 33-34.";
        let refs: Vec<_> = reference_pattern()
            .captures_iter(line)
            .map(|c| (number(&c[1]).unwrap(), c.get(2).map(|m| number(m.as_str()).unwrap())))
            .collect();
        assert_eq!(refs, vec![(12, Some(14)), (37, None), (25, None), (33, Some(34))]);
    }

    #[test]
    fn secondary_book_cannot_borrow_first_aid_text_at_the_same_page() {
        let context = Source {
            id: "cvs.L01.lesson1".into(),
            book: "fixture-source".into(),
            page: Some(7),
            quote: Some("Own source excerpt".into()),
            held: None,
        };
        assert_eq!(context.excerpt(7, 7, &[]), "Own source excerpt");
        assert_eq!(context.excerpt(8, 8, &[]), tx::NO_INLINE_QUOTE);
    }
}
