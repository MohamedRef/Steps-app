//! One content item as an entry on the exam-night sheet. An MCQ shows its
//! educational objective, or its stem with the right answer only: never
//! the option list, so the shuffled order (`exam::option_order`) has
//! nothing to follow here.

use steps_core::content::{Body, Item, OutlineEntry};
use study_ui::SheetEntry;

use crate::content::Library;

/// `{{c1::answer::hint}}` → `**answer**`, so the answer stands out.
pub fn cloze_bold(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find("{{") {
        out.push_str(&rest[..open]);
        let inner = &rest[open + 2..];
        let Some(close) = inner.find("}}") else {
            out.push_str(&rest[open..]);
            return out;
        };
        let blank = &inner[..close];
        let answer = blank.split("::").nth(1).unwrap_or(blank);
        out.push_str("**");
        out.push_str(answer);
        out.push_str("**");
        rest = &inner[close + 2..];
    }
    out.push_str(rest);
    out
}

/// "ص 284": the First Aid page an item cites (another source's page is
/// left out, its numbers are not First Aid's).
fn cite_item(_lib: &Library, item: &Item) -> String {
    item.src.first_aid_page().map(cite).unwrap_or_default()
}

pub(super) fn cite(page: u32) -> String {
    crate::i18n::cite::page(page)
}

/// One item as an entry on the sheet: the fact it teaches, in the shortest
/// form that still holds the answer.
pub fn item_entry(lib: &Library, item: &Item) -> SheetEntry {
    let cite = cite_item(lib, item);
    let fact = |text: String, answer: Option<String>| SheetEntry::Fact { text, answer, cite: cite.clone() };
    match &item.body {
        Body::Card { front, back } => fact(front.clone(), Some(back.clone())),
        Body::Cloze { text, extra } => {
            let mut t = cloze_bold(text);
            if let Some(extra) = extra.as_deref().filter(|e| !e.trim().is_empty()) {
                t = format!("{t} ({extra})");
            }
            fact(t, None)
        }
        Body::Mcq { stem, options, answer, objective, .. } => match objective {
            Some(o) => fact(o.clone(), None),
            None => fact(stem.clone(), options.get(*answer).cloned()),
        },
        Body::Enumerate { prompt, points, hook, .. } => {
            SheetEntry::List { prompt: prompt.clone(), points: points.clone(), hook: hook.clone(), cite }
        }
        Body::Order { prompt, steps } => {
            SheetEntry::List { prompt: prompt.clone(), points: steps.clone(), hook: None, cite }
        }
        Body::Essay { prompt, outline } => {
            let points = outline
                .iter()
                .flat_map(|e| match e {
                    OutlineEntry::Heading(h) => vec![h.clone()],
                    OutlineEntry::Section(s) => {
                        s.iter().map(|(k, v)| format!("{k}: {}", v.join("; "))).collect()
                    }
                })
                .collect();
            SheetEntry::List { prompt: prompt.clone(), points, hook: None, cite }
        }
        Body::Table { title, columns, rows, .. } => {
            SheetEntry::Table { title: title.clone(), columns: columns.clone(), rows: rows.clone(), cite }
        }
        Body::Case { stem, steps } => {
            let answers: Vec<String> = steps
                .iter()
                .map(|s| match s.answer.and_then(|a| s.options.get(a)) {
                    Some(o) => format!("{} → {o}", s.question),
                    None => format!("{} → {}", s.question, s.why),
                })
                .collect();
            SheetEntry::List { prompt: stem.clone(), points: answers, hook: None, cite }
        }
    }
}
