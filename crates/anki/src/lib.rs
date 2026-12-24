//! Anki decks from Steps content: one `.apkg` with a `Steps` deck, a level
//! per course and a subdeck per lecture (`Steps::Cardiovascular::01 Embryology`).
//! Shared by `steps-tools anki` and the app's «export to Anki» button.
//!
//! An `.apkg` is a zip of an Anki SQLite collection (`collection.anki2`, the
//! schema-11 layout every Anki and AnkiDroid imports) and a `media` index.
//! Model, deck and note ids, field names and GUIDs match the interim
//! `/mnt/project-files/steps/anki/make_apkg.py` (genanki), so decks
//! imported from either one update in place and keep their review history.
//!
//! Note types: Steps Basic (Front, Back, Source, Update, Id, Notes) and Steps
//! Cloze (Text, Extra, Source, Update, Id, Notes). `Notes` holds Mohamed's
//! own note on the item (`steps_core::note`), shown last on the back; it was
//! added after make_apkg.py, so the first import of a deck with it asks Anki
//! to update the note type. MCQ, enumerate, essay and order
//! items become Basic notes; a case becomes one note per step and a table one
//! note per blank. Tags: `cvs::L01`, `topic::<slug>`, `approved` or
//! `unverified`, `draft` for unmerged lectures, and the item's own tags.

use std::collections::{BTreeMap, BTreeSet};

#[cfg(test)]
use rusqlite::Connection;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use steps_core::content::{Body, Item, Lecture, OutlineEntry, Status};
use study_anki::{CollectionNote, encode_collection, write_apkg};
pub use study_anki::{guid_for, stable_id};

/// Same CSS as make_apkg.py; Anki's night mode adds `.nightMode`.
const CSS: &str = ".card{font-family:system-ui,sans-serif;font-size:18px;line-height:1.5;text-align:left;color:#1d2420;background:#fff}
.nightMode .card{color:#e6ebe7;background:#1b211e}
.src{margin-top:14px;font-size:13px;color:#6b766f}
.upd{margin-top:10px;padding:6px 8px;border-left:3px solid #c08a1e;font-size:14px}
.why{font-size:15px}.cloze{font-weight:bold;color:#2f6b4f}
.mine{margin-top:10px;padding:6px 8px;border-left:3px solid #2f6b4f;font-size:15px}";

const BACK_TAIL: &str = r#"<div class="src">{{Source}}</div>{{#Update}}<div class="upd">Update: {{Update}}</div>{{/Update}}{{#Notes}}<div class="mine">My note: {{Notes}}</div>{{/Notes}}"#;

const LETTERS: &[u8] = b"ABCDEFGH";

/// What decides which items go in, and how they are tagged.
#[derive(Default)]
pub struct Options<'a> {
    /// Item ids Mohamed approved: tagged `approved`, like items whose file
    /// status is `approved`.
    pub approved: Option<&'a BTreeSet<String>>,
    /// Item ids he marked ✗ wrong: left out.
    pub wrong: Option<&'a BTreeSet<String>>,
    /// Items he edited (✎), already applied: used instead of the book version.
    pub edits: Option<&'a BTreeMap<String, Item>>,
    /// Lectures not merged yet: tagged `draft`.
    pub drafts: Option<&'a BTreeSet<String>>,
    /// The program's courses: every course gets its own level,
    /// `Steps::Cardiovascular::04 Pathology`. Without it, lectures sit straight
    /// under `Steps` with their old names (`Steps::L01 …`).
    pub program: Option<&'a steps_core::program::Program>,
    /// His notes by item id: each goes in the `Notes` field of the item's notes.
    pub notes: Option<&'a BTreeMap<String, String>>,
}

fn has(set: Option<&BTreeSet<String>>, id: &str) -> bool {
    set.is_some_and(|s| s.contains(id))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Model {
    Basic,
    Cloze,
}

impl Model {
    pub fn id(self) -> i64 {
        match self {
            Model::Basic => stable_id("steps-basic-v1"),
            Model::Cloze => stable_id("steps-cloze-v1"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Note {
    pub model: Model,
    pub deck: i64,
    /// Front/Back/Source/Update/Id/Notes, or Text/Extra/Source/Update/Id/Notes.
    pub fields: [String; 6],
    pub tags: Vec<String>,
    pub guid: String,
}

impl Note {
    /// Card ordinals: one for Basic, one per distinct `{{cN::…}}` for Cloze.
    fn card_ords(&self) -> Vec<u32> {
        match self.model {
            Model::Basic => vec![0],
            Model::Cloze => {
                let ords: BTreeSet<u32> = steps_core::content::cloze_blanks(&self.fields[0])
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|(n, _)| *n > 0)
                    .map(|(n, _)| n - 1)
                    .collect();
                if ords.is_empty() { vec![0] } else { ords.into_iter().collect() }
            }
        }
    }
}

pub struct Deck {
    /// (deck id, full name, description)
    pub decks: Vec<(i64, String, String)>,
    pub notes: Vec<Note>,
    /// Notes per lecture, in order.
    pub per_lecture: Vec<(String, usize)>,
    /// Items left out: rejected or marked ✗.
    pub skipped: usize,
}

impl Deck {
    pub fn card_count(&self) -> usize {
        self.notes.iter().map(|n| n.card_ords().len()).sum()
    }
}

/// `Steps::Cardiovascular::04 Pathology`: course, then the lecture's
/// number in it and its real title (Mohamed, 2026-10-29), so decks nest the
/// way the app lists them. Anki keeps cards it already has in their old
/// deck on import (`Steps::L03 …` from before), so the import note says how
/// to move them. Without a program: `Steps::L04 Pathology`.
pub fn deck_name(lec: &Lecture, program: Option<&steps_core::program::Program>) -> String {
    if lec.lecture == steps_core::own::LECTURE {
        return format!("Steps::{}", steps_core::own::TITLE);
    }
    let num = lec.lecture.split_once('.').map(|(_, n)| n).unwrap_or(&lec.lecture);
    match course_deck(lec, program) {
        Some(course) => format!("{course}::{:0>2} {}", num.trim_start_matches('L'), lec.title),
        None => format!("Steps::{num} {}", lec.title),
    }
}

/// `Steps::Cardiovascular`: the lecture's course level.
fn course_deck(lec: &Lecture, program: Option<&steps_core::program::Program>) -> Option<String> {
    let course = program?.course_for(&lec.lecture)?;
    Some(format!("Steps::{}", course.title))
}

pub fn build(lectures: &[Lecture], opts: &Options<'_>) -> Deck {
    let mut deck = Deck {
        decks: vec![(stable_id("steps-deck-root"), "Steps".into(), ROOT_DESC.into())],
        notes: Vec::new(),
        per_lecture: Vec::new(),
        skipped: 0,
    };
    for lec in lectures {
        let did = stable_id(&format!("steps-deck-{}", lec.lecture));
        let desc = if lec.lecture == steps_core::own::LECTURE {
            "Cards Mohamed wrote himself in Steps.".to_string()
        } else {
            let what =
                if opts.program.is_some_and(|p| p.slides(&lec.lecture)) { "Slides" } else { "Book pp." };
            format!(
                "{} · {what} {}–{}{}",
                esc(&lec.title),
                lec.book.pages[0],
                lec.book.pages[1],
                lec.author.as_deref().map(|a| format!(" · {}", esc(a))).unwrap_or_default()
            )
        };
        if let Some(name) = course_deck(lec, opts.program)
            && !deck.decks.iter().any(|(_, n, _)| *n == name)
        {
            let id =
                stable_id(&format!("steps-deck-course-{}", steps_core::program::course_of(&lec.lecture)));
            deck.decks.push((id, name, String::new()));
        }
        deck.decks.push((did, deck_name(lec, opts.program), desc));
        let before = deck.notes.len();
        let draft = has(opts.drafts, &lec.lecture);
        for item in &lec.items {
            if item.status == Status::Rejected || has(opts.wrong, &item.id) {
                deck.skipped += 1;
                continue;
            }
            // An edit is his own text, not yet checked against the book.
            let (item, approved) = match opts.edits.and_then(|e| e.get(&item.id)) {
                Some(edited) => (edited, false),
                // Approved in the content file, or by his ✓ / approved.txt (#254).
                None => (item, item.status == Status::Approved || has(opts.approved, &item.id)),
            };
            let mut notes = notes_for(item, lec, did, approved);
            if let Some(mine) = opts.notes.and_then(|n| n.get(&item.id)) {
                notes.iter_mut().for_each(|n| n.fields[5] = esc(mine));
            }
            if draft {
                notes.iter_mut().for_each(|n| n.tags.push("draft".into()));
            }
            deck.notes.extend(notes);
        }
        deck.per_lecture.push((lec.lecture.clone(), deck.notes.len() - before));
    }
    deck
}

const ROOT_DESC: &str = "Steps: USMLE Step 1, following First Aid for the USMLE Step 1 2026. \
Re-import a newer steps.apkg to update the cards; your reviews are kept. Cards tagged <b>unverified</b> \
are not checked yet: trust the book page on the back.";

/// The notes for one item, ported from make_apkg.py's `notes_for`.
pub fn notes_for(item: &Item, lec: &Lecture, deck: i64, approved: bool) -> Vec<Note> {
    let own = steps_core::own::is_own(&item.id);
    let src = match (own, item.src.page) {
        (true, 0) => esc(&lec.title),
        _ => format!("{} · Book p. {}", esc(&lec.title), item.src.page),
    };
    let upd =
        item.update.as_ref().map(|u| format!("{} ({})", esc(&u.text), esc(&u.reference))).unwrap_or_default();
    let (chapter, num) = lec.lecture.split_once('.').unwrap_or((&lec.lecture, ""));
    let mut tags = vec![
        format!("{chapter}::{num}"),
        format!("topic::{}", item.topic.as_deref().unwrap_or("misc")),
        if approved { "approved" } else { "unverified" }.to_string(),
    ];
    if own {
        // His own cards carry `own` (from the item) and the lecture they belong with.
        tags.truncate(1);
    }
    tags.extend(item.tags.iter().cloned());
    let tags: Vec<String> = tags.iter().map(|t| t.split_whitespace().collect::<Vec<_>>().join("-")).collect();
    let id = item.id.as_str();

    let basic = |front: String, back: String, suffix: &str| Note {
        model: Model::Basic,
        deck,
        fields: [front, back, src.clone(), upd.clone(), format!("{id}{suffix}"), String::new()],
        tags: tags.clone(),
        guid: guid_for(&format!("{id}{suffix}")),
    };
    let letter = |i: usize| LETTERS.get(i).map(|&b| b as char).unwrap_or('?');
    // `order[shown] = original index`; see `option_order`.
    let options = |opts: &[String], order: &[usize]| {
        order
            .iter()
            .enumerate()
            .map(|(shown, &i)| format!("{}. {}", letter(shown), esc(&opts[i])))
            .collect::<Vec<_>>()
            .join("<br>")
    };
    let shown_letter = |order: &[usize], i: usize| letter(order.iter().position(|&o| o == i).unwrap_or(i));

    match &item.body {
        Body::Card { front, back } => vec![basic(esc(front), esc(back), "")],
        Body::Cloze { text, extra } => vec![Note {
            model: Model::Cloze,
            deck,
            fields: [
                esc(text),
                esc(extra.as_deref().unwrap_or("")),
                src.clone(),
                upd.clone(),
                id.to_string(),
                String::new(),
            ],
            tags: tags.clone(),
            guid: guid_for(id),
        }],
        Body::Mcq { stem, options: opts, answer, why, explanation, objective } => {
            let order = option_order(id, opts);
            let why = why_lines(&order, why);
            vec![basic(
                format!("{}<br><br>{}", esc(stem), options(opts, &order)),
                format!(
                    "<b>{}</b><br>{}{why}{}",
                    shown_letter(&order, *answer),
                    explanation_html(explanation),
                    objective_html(objective.as_deref())
                ),
                "",
            )]
        }
        Body::Enumerate { prompt, points, pass, hook } => vec![basic(
            format!("{}<br><i>({} points; pass at {pass})</i>", esc(prompt), points.len()),
            match hook {
                Some(h) => format!(r#"{}<div dir="rtl">😄 {}</div>"#, list(points), esc(h)),
                None => list(points),
            },
            "",
        )],
        Body::Essay { prompt, outline } => {
            let mut body = String::from("<ol>");
            for entry in outline {
                match entry {
                    OutlineEntry::Heading(h) => body.push_str(&format!("<li>{}</li>", esc(h))),
                    OutlineEntry::Section(map) => {
                        for (head, points) in map {
                            body.push_str(&format!("<li><b>{}</b>{}</li>", esc(head), list(points)));
                        }
                    }
                }
            }
            body.push_str("</ol>");
            vec![basic(format!("Essay outline: {}", esc(prompt)), body, "")]
        }
        Body::Case { stem, steps } => {
            let mut shown = esc(stem);
            let mut out = Vec::new();
            for (n, step) in steps.iter().enumerate() {
                let n = n + 1;
                if let Some(reveal) = step.reveal.as_deref().filter(|r| !r.is_empty()) {
                    shown.push_str(&format!("<br><br>{}", esc(reveal)));
                }
                let order = option_order(&format!("{id}#s{n}"), &step.options);
                let answer = match step.answer {
                    Some(a) if !step.options.is_empty() => format!("<b>{}</b> ", shown_letter(&order, a)),
                    _ => String::new(),
                };
                out.push(basic(
                    format!(
                        "{shown}<br><br><b>Step {n}:</b> {}<br>{}",
                        esc(&step.question),
                        options(&step.options, &order)
                    ),
                    format!("{answer}{}{}", esc(&step.why), why_lines(&order, &step.why_options)),
                    &format!("#s{n}"),
                ));
            }
            out
        }
        Body::Table { title, columns, rows, blanks } => blanks
            .iter()
            .filter_map(|&[r, c]| {
                let row = rows.get(r)?;
                Some(basic(
                    format!(
                        "{}: <b>{}</b> → <b>{}</b>?",
                        esc(title),
                        esc(row.first()?),
                        esc(columns.get(c)?)
                    ),
                    esc(row.get(c)?),
                    &format!("#r{r}c{c}"),
                ))
            })
            .collect(),
        Body::Order { prompt, steps } => {
            vec![basic(format!("Put in order: {}", esc(prompt)), list(steps), "")]
        }
    }
}

/// Python's `html.escape`, then newlines as `<br>` (make_apkg.py's `esc`).
pub fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#x27;"),
            '\n' => out.push_str("<br>"),
            c => out.push(c),
        }
    }
    out
}

/// One `why` line per option, in the order the note shows them (UWorld
/// style: why each option is right or wrong). Empty when there are none.
/// Adapted from batna-app main: crates/anki/src/lib.rs.
fn why_lines(order: &[usize], why: &[String]) -> String {
    let letter = |i: usize| LETTERS.get(i).map(|&b| b as char).unwrap_or('?');
    order
        .iter()
        .enumerate()
        .filter_map(|(shown, &i)| Some((shown, why.get(i)?)))
        .map(|(shown, w)| format!(r#"<div class="why"><b>{}</b>: {}</div>"#, letter(shown), esc(w)))
        .collect()
}

/// An MCQ's teaching explanation before its why lines: paragraphs with
/// `**bold**` runs and small tables; empty when it has none (adapted from
/// batna-app main: crates/anki/src/lib.rs).
fn explanation_html(blocks: &[steps_core::content::Explain]) -> String {
    use steps_core::content::Explain;
    let rich = |t: &str| {
        let mut out = String::new();
        for (i, part) in esc(t).split("**").enumerate() {
            if i % 2 == 1 {
                out.push_str(&format!("<b>{part}</b>"));
            } else {
                out.push_str(part);
            }
        }
        out
    };
    let mut html = String::new();
    for block in blocks {
        match block {
            Explain::Para(p) => html.push_str(&format!("<p>{}</p>", rich(p))),
            Explain::Table { table } => {
                html.push_str(r#"<table class="explain">"#);
                html.push_str("<tr>");
                for c in &table.columns {
                    html.push_str(&format!("<th>{}</th>", rich(c)));
                }
                html.push_str("</tr>");
                for row in &table.rows {
                    html.push_str("<tr>");
                    for c in row {
                        html.push_str(&format!("<td>{}</td>", rich(c)));
                    }
                    html.push_str("</tr>");
                }
                html.push_str("</table>");
            }
        }
    }
    if html.is_empty() { html } else { format!(r#"<div class="explanation">{html}</div>"#) }
}

/// An MCQ's educational objective after its why lines; empty when it has none.
fn objective_html(objective: Option<&str>) -> String {
    match objective.map(str::trim).filter(|o| !o.is_empty()) {
        Some(o) => format!(r#"<div class="objective"><b>Educational objective:</b> {}</div>"#, esc(o)),
        None => String::new(),
    }
}

fn list(items: &[String]) -> String {
    let lis: String = items.iter().map(|i| format!("<li>{}</li>", esc(i))).collect();
    format!("<ol>{lis}</ol>")
}

/// The order a note shows its options in (`order[shown] = original index`):
/// the bank's rule (`steps_core::exam::option_order`), seeded by the note id,
/// so the book's key isn't always A and a re-import keeps the same order.
pub fn option_order(note_id: &str, options: &[String]) -> Vec<usize> {
    let digest = Sha256::digest(note_id.as_bytes());
    let seed = u64::from_be_bytes(digest[..8].try_into().unwrap());
    steps_core::exam::option_order(options, &mut steps_core::exam::Rng::new(seed))
}

fn model_json(model: Model, deck: i64, now_s: i64) -> Value {
    let (name, fields, qfmt, afmt, kind) = match model {
        Model::Basic => (
            "Steps Basic",
            ["Front", "Back", "Source", "Update", "Id", "Notes"],
            "{{Front}}".to_string(),
            format!(r#"{{{{FrontSide}}}}<hr id="answer">{{{{Back}}}}{BACK_TAIL}"#),
            0,
        ),
        Model::Cloze => (
            "Steps Cloze",
            ["Text", "Extra", "Source", "Update", "Id", "Notes"],
            "{{cloze:Text}}".to_string(),
            format!("{{{{cloze:Text}}}}<br>{{{{Extra}}}}{BACK_TAIL}"),
            1,
        ),
    };
    let flds: Vec<Value> = fields
        .iter()
        .enumerate()
        .map(|(i, f)| {
            json!({"name": f, "ord": i, "font": "Liberation Sans", "media": [], "rtl": false, "size": 20, "sticky": false})
        })
        .collect();
    json!({
        "css": CSS,
        "did": deck,
        "flds": flds,
        "id": model.id().to_string(),
        "latexPost": "\\end{document}",
        "latexPre": "\\documentclass[12pt]{article}\n\\special{papersize=3in,5in}\n\\usepackage[utf8]{inputenc}\n\\usepackage{amssymb,amsmath}\n\\pagestyle{empty}\n\\setlength{\\parindent}{0in}\n\\begin{document}\n",
        "latexsvg": false,
        "mod": now_s,
        "name": name,
        "req": [[0, "all", [0]]],
        "sortf": 0,
        "tags": [],
        "tmpls": [{
            "name": if model == Model::Basic { "Card 1" } else { "Cloze" },
            "ord": 0, "qfmt": qfmt, "afmt": afmt,
            "bafmt": "", "bqfmt": "", "bfont": "", "bsize": 0, "did": null
        }],
        "type": kind,
        "usn": -1,
        "vers": []
    })
}

/// The deck as `.apkg` bytes with Steps models and ordered notes.
pub fn to_apkg(deck: &Deck, now_ms: i64) -> Result<Vec<u8>, String> {
    let first_deck = deck.decks.last().map(|d| d.0).unwrap_or(1);
    let models = [Model::Basic, Model::Cloze]
        .into_iter()
        .map(|model| (model.id().to_string(), model_json(model, first_deck, now_ms / 1000)))
        .collect();
    let notes = deck.notes.iter().map(|note| CollectionNote {
        guid: &note.guid,
        model_id: note.model.id(),
        deck_id: note.deck,
        fields: &note.fields,
        tags: &note.tags,
        card_ordinals: note.card_ords(),
    });
    let collection = encode_collection(&models, &deck.decks, notes, now_ms)?;

    write_apkg(&collection, [])
}

#[cfg(test)]
mod tests;
