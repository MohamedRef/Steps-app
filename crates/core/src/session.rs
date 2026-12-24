//! The study session: which items to show, in what order, and how a typed
//! answer is checked. Pure logic; the app's `study` screen drives it.
//!
//! Order: due reviews first, interleaved across topics (mixing helps
//! retrieval), then new items blocked by topic in book order (one idea at a
//! time while it is first learned). Everything is capped at a time budget.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::content::{Body, Item, Lecture, OutlineEntry, Status};
use crate::pages::PagesRead;
use crate::review::Grade;

/// A rough time for one item, in seconds, used to fit a session to its budget.
pub fn estimate_secs(body: &Body) -> u32 {
    match body {
        Body::Card { .. } => 20,
        Body::Cloze { text, .. } => {
            let blanks = crate::content::cloze_blanks(text).map_or(1, |b| b.len().max(1));
            15 + 10 * blanks as u32
        }
        Body::Mcq { .. } => 45,
        Body::Enumerate { points, .. } => 30 + 6 * points.len() as u32,
        Body::Essay { outline, .. } => 60 + 20 * outline.len() as u32,
        Body::Case { steps, .. } => 30 + 40 * steps.len() as u32,
        Body::Table { blanks, .. } => 15 + 20 * blanks.len() as u32,
        Body::Order { steps, .. } => 10 + 8 * steps.len() as u32,
    }
}

/// What the composer gets from the review store and the learner's choices.
#[derive(Debug, Clone)]
pub struct Inputs<'a> {
    /// The lectures to study from, in book order.
    pub lectures: &'a [&'a Lecture],
    /// Only these topics (`cvs.L04/valves`); empty means every topic.
    pub topics: &'a HashSet<String>,
    /// Item kinds the player can show (`card`, `cloze`, …).
    pub kinds: &'a [&'a str],
    /// Due item ids, most overdue first.
    pub due: &'a [String],
    /// Ids already studied at least once (not new).
    pub seen: &'a HashSet<String>,
    /// Ids the learner marked wrong (✗): kept out until fixed.
    pub hidden: &'a HashSet<String>,
    /// How many new items may still start today.
    pub max_new: usize,
    /// Time budget in seconds.
    pub budget_secs: u32,
    /// First Aid pages read, when the page gate is on: a new item starts
    /// only once its page is read ([`crate::pages::unlocks`]). Due reviews
    /// and Mohamed's own cards are never held back. `None` = no gate.
    pub pages: Option<&'a PagesRead>,
}

/// One planned item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Planned {
    pub item_id: String,
    pub lecture: String,
    /// `cvs.L04/valves`, or the lecture id when the item has no topic.
    pub topic: String,
    pub est_secs: u32,
    /// First time ever seen.
    pub fresh: bool,
}

/// Builds the ordered session. Always returns at least one item when anything
/// is available, even if that one item is longer than the budget.
pub fn compose(input: &Inputs<'_>) -> Vec<Planned> {
    // Every eligible item, with its book position for stable ordering.
    let mut pool: BTreeMap<&str, (usize, Planned)> = BTreeMap::new();
    let mut book_pos = 0usize;
    for lecture in input.lectures {
        for item in &lecture.items {
            book_pos += 1;
            if !eligible(item, input) {
                continue;
            }
            let topic = topic_key(&lecture.lecture, item);
            if !input.topics.is_empty() && !input.topics.contains(&topic) {
                continue;
            }
            let fresh = !input.seen.contains(&item.id);
            if fresh && !page_read(item, lecture, input.pages) {
                continue;
            }
            let planned = Planned {
                item_id: item.id.clone(),
                lecture: lecture.lecture.clone(),
                topic,
                est_secs: estimate_secs(&item.body),
                fresh,
            };
            pool.insert(item.id.as_str(), (book_pos, planned));
        }
    }

    // Items linked by `same_as` share one schedule (docs/CONTENT.md
    // § Duplicates): a session plays one of each group, the first due or,
    // for new ones, the first in book order.
    let group: HashMap<&str, &str> = input
        .lectures
        .iter()
        .flat_map(|l| &l.items)
        .filter_map(|i| i.same_as.as_deref().map(|k| (i.id.as_str(), k)))
        .collect();
    let key = |id: &str| group.get(id).copied().unwrap_or(id).to_owned();
    let mut taken: HashSet<String> = HashSet::new();
    let due: Vec<Planned> = input
        .due
        .iter()
        .filter_map(|id| pool.get(id.as_str()))
        .filter(|(_, p)| taken.insert(key(&p.item_id)))
        .map(|(_, p)| Planned { fresh: false, ..p.clone() })
        .collect();

    let mut fresh: Vec<(usize, Planned)> =
        pool.values().filter(|(_, p)| p.fresh && !taken.contains(&key(&p.item_id))).cloned().collect();
    fresh.sort_by_key(|(pos, _)| *pos);
    fresh.retain(|(_, p)| taken.insert(key(&p.item_id)));
    let fresh = block_by_topic(fresh.into_iter().map(|(_, p)| p).collect());
    let mut new_left = input.max_new;

    let mut out = Vec::new();
    let mut used = 0u32;
    for p in interleave(due).into_iter().chain(fresh) {
        if p.fresh && new_left == 0 {
            continue;
        }
        if out.is_empty() || used + p.est_secs <= input.budget_secs {
            new_left -= usize::from(p.fresh);
            used += p.est_secs;
            out.push(p);
        }
    }
    out
}

fn eligible(item: &Item, input: &Inputs<'_>) -> bool {
    item.status != Status::Rejected
        && !input.hidden.contains(&item.id)
        && input.kinds.contains(&item.body.kind())
}

/// Whether the page gate lets a new item start (always, with no gate).
pub fn page_read(item: &Item, lecture: &Lecture, pages: Option<&PagesRead>) -> bool {
    pages.is_none_or(|read| crate::own::is_own(&item.id) || crate::pages::unlocks(item, &lecture.book, read))
}

fn topic_key(lecture: &str, item: &Item) -> String {
    match &item.topic {
        Some(t) => format!("{lecture}/{t}"),
        None => lecture.to_string(),
    }
}

/// Keeps book order but pulls every item of a topic together, topics in the
/// order they first appear.
fn block_by_topic(items: Vec<Planned>) -> Vec<Planned> {
    let mut order: Vec<String> = Vec::new();
    let mut groups: BTreeMap<String, Vec<Planned>> = BTreeMap::new();
    for p in items {
        if !groups.contains_key(&p.topic) {
            order.push(p.topic.clone());
        }
        groups.entry(p.topic.clone()).or_default().push(p);
    }
    order.into_iter().flat_map(|t| groups.remove(&t).unwrap_or_default()).collect()
}

/// Reorders so that two neighbours share a topic only when nothing else is
/// left, while keeping the most overdue items near the front.
fn interleave(mut items: Vec<Planned>) -> Vec<Planned> {
    let mut out: Vec<Planned> = Vec::with_capacity(items.len());
    while !items.is_empty() {
        let last = out.last().map(|p| p.topic.clone());
        let pick = items.iter().position(|p| Some(&p.topic) != last.as_ref()).unwrap_or(0);
        out.push(items.remove(pick));
    }
    out
}

// ---------------------------------------------------------------------------
// A running session

/// How one item went.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Outcome {
    pub item_id: String,
    pub grade: Grade,
    pub fresh: bool,
    /// Graded again later in the same session after an Again.
    pub retry: bool,
}

/// A session in progress. An item graded Again comes back once at the end of
/// the session, so it is retrieved again while it is still fresh.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Session {
    queue: Vec<Planned>,
    pos: usize,
    retried: HashSet<String>,
    pub outcomes: Vec<Outcome>,
    /// One per grade, newest last, so [`Self::undo`] can put it all back.
    steps: Vec<Step>,
}

/// What one grade changed, to take it back exactly.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Step {
    /// The position before the grade (hidden items it skipped included).
    pos: usize,
    /// Where the grade queued its Again retry, if it did.
    retry_at: Option<usize>,
    /// The review event the grade logged, for the store to take back.
    event: Option<String>,
}

/// A grade [`Session::undo`] took back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Undone {
    pub outcome: Outcome,
    /// The logged review event to retract (`StudyStore::retract`).
    pub event: Option<String>,
}

impl Session {
    pub fn new(plan: Vec<Planned>) -> Self {
        Self { queue: plan, ..Self::default() }
    }

    pub fn current(&self) -> Option<&Planned> {
        self.queue.get(self.pos)
    }

    /// 0-based position and the current queue length (it grows on Again).
    pub fn progress(&self) -> (usize, usize) {
        (self.pos, self.queue.len())
    }

    pub fn is_done(&self) -> bool {
        self.pos >= self.queue.len()
    }

    /// Whether the current item is a same-session retry.
    pub fn is_retry(&self) -> bool {
        self.current().is_some_and(|p| self.queue[..self.pos].iter().any(|q| q.item_id == p.item_id))
    }

    pub fn grade(&mut self, grade: Grade) {
        self.grade_unless(grade, |_| false);
    }

    /// Grades the current item, then skips every item `hidden` says he
    /// marked ✗ (here or by sync) from what's left (#246). A hidden item is
    /// not queued for a retry either.
    pub fn grade_unless(&mut self, grade: Grade, hidden: impl Fn(&str) -> bool) {
        self.grade_logged(grade, None, hidden);
    }

    /// [`Self::grade_unless`], remembering the review event the grade was
    /// logged as, so [`Self::undo`] can hand it back for retraction.
    pub fn grade_logged(&mut self, grade: Grade, event: Option<String>, hidden: impl Fn(&str) -> bool) {
        let Some(p) = self.current().cloned() else { return };
        let retry = self.is_retry();
        let mut step = Step { pos: self.pos, retry_at: None, event };
        self.outcomes.push(Outcome { item_id: p.item_id.clone(), grade, fresh: p.fresh, retry });
        if grade == Grade::Again && !hidden(&p.item_id) && self.retried.insert(p.item_id.clone()) {
            step.retry_at = Some(self.queue.len());
            self.queue.push(Planned { fresh: false, ..p });
        }
        self.steps.push(step);
        self.pos += 1;
        while self.current().is_some_and(|q| hidden(&q.item_id)) {
            self.pos += 1;
        }
    }

    /// Whether there is a grade [`Self::undo`] can take back.
    pub fn can_undo(&self) -> bool {
        !self.steps.is_empty()
    }

    /// Takes back the newest grade: the item is current again, its outcome
    /// and its Again retry are gone, and the event it was logged as comes
    /// back for the store to retract. Grades before it stay; calling it again
    /// takes those back one by one.
    pub fn undo(&mut self) -> Option<Undone> {
        let step = self.steps.pop()?;
        let outcome = self.outcomes.pop()?;
        if let Some(at) = step.retry_at {
            if at < self.queue.len() {
                self.queue.remove(at);
            }
            self.retried.remove(&outcome.item_id);
        }
        self.pos = step.pos;
        Some(Undone { outcome, event: step.event })
    }

    /// Queues more items after what's left, skipping any still to come, so
    /// "study this page" during a session adds to it instead of replacing it.
    /// Returns how many were added.
    pub fn append(&mut self, more: Vec<Planned>) -> usize {
        let mut added = 0;
        for p in more {
            if !self.queue[self.pos..].iter().any(|q| q.item_id == p.item_id) {
                self.queue.push(p);
                added += 1;
            }
        }
        added
    }

    /// Whether a saved session can be reopened after a restart: every grade
    /// it holds must still be in the review log as the same Study answer, so
    /// a corrupt or stale snapshot never replays a grade (adapted from
    /// batna-app main: crates/core/src/session/running.rs).
    pub(crate) fn valid_for_restore(
        &self,
        reviews: &std::collections::HashMap<String, crate::review::ReviewEvent>,
        playable: impl Fn(&str) -> bool,
    ) -> bool {
        if self.queue.is_empty()
            || self.pos >= self.queue.len()
            || self.steps.len() != self.outcomes.len()
            || self.queue.iter().any(|p| !playable(&p.item_id))
        {
            return false;
        }
        let mut used_events = HashSet::new();
        let mut again_retry_ids = HashSet::new();
        let mut last_pos = None;
        for (step, outcome) in self.steps.iter().zip(&self.outcomes) {
            if step.pos >= self.queue.len()
                || self.queue[step.pos].item_id != outcome.item_id
                || last_pos.is_some_and(|pos| step.pos <= pos)
            {
                return false;
            }
            let Some(id) = step.event.as_deref() else { return false };
            let Some(event) = reviews.get(id) else { return false };
            if !used_events.insert(id)
                || event.origin != crate::review::Origin::Study
                || event.item_id != outcome.item_id
                || event.grade != outcome.grade
            {
                return false;
            }
            if let Some(index) = step.retry_at
                && (index >= self.queue.len()
                    || self.queue[index].item_id != outcome.item_id
                    || outcome.grade != Grade::Again
                    || !again_retry_ids.insert(outcome.item_id.clone()))
            {
                return false;
            }
            last_pos = Some(step.pos);
        }
        last_pos.is_none_or(|pos| self.pos > pos) && self.retried == again_retry_ids
    }

    pub fn summary(&self) -> Summary {
        // The first grade of each item is the one that counts for "right".
        let mut first: Vec<&Outcome> = Vec::new();
        for o in &self.outcomes {
            if !first.iter().any(|f| f.item_id == o.item_id) {
                first.push(o);
            }
        }
        let right = first.iter().filter(|o| matches!(o.grade, Grade::Good | Grade::Easy)).count();
        let shaky: Vec<String> = first
            .iter()
            .filter(|o| matches!(o.grade, Grade::Again | Grade::Hard))
            .map(|o| o.item_id.clone())
            .collect();
        Summary { items: first.len(), right, fresh: first.iter().filter(|o| o.fresh).count(), shaky }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Summary {
    /// Distinct items answered.
    pub items: usize,
    /// Answered Good or Easy the first time.
    pub right: usize,
    /// Seen for the first time.
    pub fresh: usize,
    /// Graded Again or Hard the first time: these come back sooner.
    pub shaky: Vec<String>,
}

// ---------------------------------------------------------------------------
// Typed answers

/// How close a typed answer is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Match {
    Right,
    /// The numbers are right but a sign (≥, <) is missing, or a word has a
    /// small typo. Shown with the full answer.
    Close,
    Wrong,
}

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Num(f64),
    Op(&'static str),
    Word(String),
}

/// Lower-cases, maps Arabic-Indic digits and look-alike symbols to ASCII, and
/// splits into numbers, comparison signs and words. Spacing, dashes and other
/// punctuation are dropped, so "5 - 6", "5-6" and "5 to 6" read the same.
fn tokens(s: &str) -> Vec<Tok> {
    let mut norm = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '٠'..='٩' => norm.push(char::from(b'0' + (c as u32 - '٠' as u32) as u8)),
            '۰'..='۹' => norm.push(char::from(b'0' + (c as u32 - '۰' as u32) as u8)),
            '٫' => norm.push('.'),
            '≥' | '⩾' => norm.push_str(">="),
            '≤' | '⩽' => norm.push_str("<="),
            '×' => norm.push('x'),
            '−' | '–' | '—' => norm.push('-'),
            'µ' | 'μ' => norm.push('u'),
            _ => norm.extend(c.to_lowercase()),
        }
    }
    let chars: Vec<char> = norm.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    // A dash before a number is a minus sign unless it joins a range ("5-6");
    // after "to" or a comparison sign it is a minus again ("-2.6 to -1.4").
    let mut after_to = false;
    while i < chars.len() {
        let c = chars[i];
        let digit_at = |j: usize| {
            chars.get(j).is_some_and(|d| d.is_ascii_digit())
                || (chars.get(j) == Some(&'.') && chars.get(j + 1).is_some_and(|d| d.is_ascii_digit()))
        };
        if c == '-' && digit_at(i + 1) && (after_to || !matches!(out.last(), Some(Tok::Num(_)))) {
            i += 1;
            let start = i;
            while i < chars.len() {
                let d = chars[i];
                let sep_then_digit =
                    (d == '.' || d == ',') && chars.get(i + 1).is_some_and(|n| n.is_ascii_digit());
                if d.is_ascii_digit() || sep_then_digit {
                    i += 1;
                } else {
                    break;
                }
            }
            let raw: String = chars[start..i].iter().collect();
            out.push(Tok::Num(-parse_number(&raw)));
            after_to = false;
        } else if c.is_ascii_digit() || (c == '.' && chars.get(i + 1).is_some_and(|d| d.is_ascii_digit())) {
            after_to = false;
            let start = i;
            while i < chars.len() {
                let d = chars[i];
                let sep_then_digit =
                    (d == '.' || d == ',') && chars.get(i + 1).is_some_and(|n| n.is_ascii_digit());
                if d.is_ascii_digit() || sep_then_digit {
                    i += 1;
                } else {
                    break;
                }
            }
            let raw: String = chars[start..i].iter().collect();
            out.push(Tok::Num(parse_number(&raw)));
        } else if c == '>' || c == '<' {
            let eq = chars.get(i + 1) == Some(&'=');
            out.push(Tok::Op(match (c, eq) {
                ('>', true) => ">=",
                ('>', false) => ">",
                ('<', true) => "<=",
                _ => "<",
            }));
            i += if eq { 2 } else { 1 };
            after_to = true;
        } else if c.is_alphanumeric() {
            let start = i;
            while i < chars.len() && chars[i].is_alphanumeric() && !chars[i].is_ascii_digit() {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            if word == "to" {
                after_to = true;
            } else {
                after_to = false;
                out.push(Tok::Word(us_spelling(word)));
            }
        } else {
            i += 1;
        }
    }
    out
}

/// `1,000` and `1,000,000` are thousands, `1,5` is one and a half, `2.5` is
/// two and a half, `1,000.5` is a thousand and a half.
fn parse_number(raw: &str) -> f64 {
    let int_part = raw.split('.').next().unwrap_or(raw);
    let thousands = int_part.contains(',') && int_part.split(',').skip(1).all(|g| g.len() == 3);
    let cleaned = if thousands || raw.contains('.') {
        raw.replace(',', "")
    } else {
        raw.replacen(',', ".", 1).replace(',', "")
    };
    cleaned.parse().unwrap_or(f64::NAN)
}

/// Unit words and their spellings. Typed units are optional, but a different
/// unit is a different answer ("7 weeks" for "7 days").
const UNITS: &[(&str, &[&str])] = &[
    ("sec", &["s", "sec", "secs", "second", "seconds"]),
    ("min", &["min", "mins", "minute", "minutes"]),
    ("hour", &["h", "hr", "hrs", "hour", "hours"]),
    ("day", &["d", "day", "days"]),
    ("week", &["wk", "wks", "week", "weeks"]),
    ("month", &["mo", "mos", "month", "months"]),
    ("year", &["y", "yr", "yrs", "year", "years"]),
    ("kg", &["kg"]),
    ("g", &["g", "gm", "gram", "grams"]),
    ("mg", &["mg"]),
    ("ug", &["ug", "mcg"]),
    ("ng", &["ng"]),
    ("l", &["l", "liter", "litre", "liters", "litres"]),
    ("dl", &["dl"]),
    ("ml", &["ml"]),
    ("mmol", &["mmol"]),
    ("umol", &["umol"]),
    ("meq", &["meq"]),
    ("iu", &["iu"]),
    ("mmhg", &["mmhg"]),
    ("cmh", &["cmh"]),
    ("cm", &["cm"]),
    ("mm", &["mm"]),
    ("copies", &["copies", "copy"]),
];

fn unit_of(word: &str) -> Option<&'static str> {
    UNITS.iter().find(|(_, spellings)| spellings.contains(&word)).map(|(unit, _)| *unit)
}

/// British spellings mapped to American ones, so both read the same
/// (haemolysis = hemolysis, oesophagus = esophagus, anaemia = anemia).
const SPELLINGS: &[(&str, &str)] = &[
    ("haem", "hem"),
    ("aem", "em"),
    ("oesoph", "esoph"),
    ("oedem", "edem"),
    ("oestr", "estr"),
    ("paed", "ped"),
    ("foet", "fet"),
    ("coeli", "celi"),
    ("isation", "ization"),
    ("ise", "ize"),
    ("our", "or"),
];

fn us_spelling(word: String) -> String {
    let mut w = word;
    for (uk, us) in SPELLINGS {
        // "our" and "ise" only as endings (tumour, localise), not "four", "wise".
        if matches!(*uk, "our" | "ise") {
            if w.len() >= uk.len() + 3 && w.ends_with(uk) {
                w.truncate(w.len() - uk.len());
                w.push_str(us);
            }
        } else if w.contains(uk) {
            w = w.replace(uk, us);
        }
    }
    w
}

/// Opposite prefixes: one edit apart, opposite meanings. A typed word that
/// swaps one for another is wrong, not a typo. Each group lists prefixes that
/// stand for each other on the same stem; nothing else counts as a swap.
const CONTRASTS: &[&[&str]] = &[
    &["hypo", "hyper", "normo", "eu"],
    &["intra", "extra", "inter"],
    &["pre", "post"],
    &["ante", "retro"],
    &["brady", "tachy"],
    &["micro", "macro"],
    &["endo", "exo"],
    &["ab", "ad"],
    &["af", "ef"],
    &["in", "ex"],
    &["sub", "supra"],
    &["mono", "poly", "oligo"],
];

/// Whether two words are the same stem behind opposite prefixes
/// (hypokalaemia vs hyperkalaemia, abduct vs adduct). The stems must be
/// identical, so a typo or an unrelated word never counts as a swap.
fn contrasting(a: &str, b: &str) -> bool {
    CONTRASTS.iter().any(|group| {
        group.iter().any(|pa| {
            group.iter().any(|pb| {
                pa != pb
                    && a.strip_prefix(pa)
                        .zip(b.strip_prefix(pb))
                        .is_some_and(|(sa, sb)| sa.len() >= 3 && sa == sb)
            })
        })
    })
}

/// Checks a typed cloze answer against the expected one.
///
/// With numbers: the numbers must match in order; units and spacing don't
/// matter; a missing comparison sign is Close, a different one is Wrong.
/// Without numbers: the words must match, ignoring case and punctuation; a
/// small typo is Close.
pub fn check_typed(expected: &str, typed: &str) -> Match {
    let whole = check_one(expected, typed);
    if whole != Match::Wrong {
        return whole;
    }
    // A list answer ("vitamin A and retinoids", "CK-MB or troponin"): every listed
    // part typed, in any order, is Right; some of an "and" list is Close; any
    // one of an "or" list is as good as that part.
    let (exp_parts, either) = list_parts(expected);
    if exp_parts.len() < 2 || exp_parts.iter().any(|p| p.chars().any(|c| c.is_ascii_digit())) {
        return whole;
    }
    let (got_parts, _) = list_parts(typed);
    let mut covered = vec![Match::Wrong; exp_parts.len()];
    for g in &got_parts {
        let best =
            exp_parts.iter().enumerate().map(|(i, e)| (i, check_one(e, g))).min_by_key(|(_, m)| match m {
                Match::Right => 0,
                Match::Close => 1,
                Match::Wrong => 2,
            });
        match best {
            Some((i, m)) if m != Match::Wrong => {
                if covered[i] != Match::Right {
                    covered[i] = m;
                }
            }
            // Something typed that is not on the list.
            _ => return Match::Wrong,
        }
    }
    let hits: Vec<Match> = covered.into_iter().filter(|m| *m != Match::Wrong).collect();
    if hits.is_empty() {
        Match::Wrong
    } else if (either || hits.len() == exp_parts.len()) && hits.iter().all(|m| *m == Match::Right) {
        Match::Right
    } else {
        Match::Close
    }
}

/// Splits "a, b and c" / "a or b" / "a/b" into its parts, and says whether
/// they are alternatives ("or", "/").
fn list_parts(s: &str) -> (Vec<String>, bool) {
    let lower = s.to_lowercase();
    let either = lower.contains(" or ") || lower.contains('/');
    let parts = lower
        .replace(" and ", ",")
        .replace(" or ", ",")
        .replace(['/', ';', '&'], ",")
        .split(',')
        .map(|p| p.trim().to_string())
        .filter(|p| !p.is_empty())
        .collect();
    (parts, either)
}

fn check_one(expected: &str, typed: &str) -> Match {
    let exp = tokens(expected);
    let got = tokens(typed);
    if got.is_empty() {
        return Match::Wrong;
    }
    let nums = |t: &[Tok]| -> Vec<f64> {
        t.iter().filter_map(|x| if let Tok::Num(n) = x { Some(*n) } else { None }).collect()
    };
    let ops = |t: &[Tok]| -> Vec<&'static str> {
        t.iter().filter_map(|x| if let Tok::Op(o) = x { Some(*o) } else { None }).collect()
    };
    let words = |t: &[Tok]| -> Vec<String> {
        t.iter().filter_map(|x| if let Tok::Word(w) = x { Some(w.clone()) } else { None }).collect()
    };

    let exp_nums = nums(&exp);
    if !exp_nums.is_empty() {
        let got_nums = nums(&got);
        let same = got_nums.len() == exp_nums.len()
            && got_nums.iter().zip(&exp_nums).all(|(a, b)| (a - b).abs() <= 1e-9 * b.abs().max(1.0));
        if !same {
            return Match::Wrong;
        }
        let units = |t: &[Tok]| -> Vec<&'static str> {
            t.iter().filter_map(|x| if let Tok::Word(w) = x { unit_of(w) } else { None }).collect()
        };
        let got_units = units(&got);
        if !got_units.is_empty() && got_units != units(&exp) {
            return Match::Wrong;
        }
        let (exp_ops, got_ops) = (ops(&exp), ops(&got));
        return if got_ops == exp_ops {
            Match::Right
        } else if got_ops.is_empty() {
            Match::Close
        } else {
            Match::Wrong
        };
    }

    let (exp_words, got_words) = (words(&exp), words(&got));
    if exp_words == got_words {
        return Match::Right;
    }
    let (a, b) = (exp_words.concat(), got_words.concat());
    if a == b {
        return Match::Right;
    }
    let swapped = if exp_words.len() == got_words.len() {
        exp_words.iter().zip(&got_words).any(|(e, g)| contrasting(e, g))
    } else {
        contrasting(&a, &b)
    };
    if swapped {
        return Match::Wrong;
    }
    let len = a.chars().count();
    let allowed = if len >= 9 {
        2
    } else if len >= 5 {
        1
    } else {
        0
    };
    if allowed > 0 && edit_distance(&a, &b) <= allowed { Match::Close } else { Match::Wrong }
}

fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut cur = vec![i + 1; b.len() + 1];
        for (j, cb) in b.iter().enumerate() {
            cur[j + 1] = (prev[j] + usize::from(ca != cb)).min(prev[j + 1] + 1).min(cur[j] + 1);
        }
        prev = cur;
    }
    prev[b.len()]
}

/// The grade a cloze attempt suggests: all right is Good, near misses Hard,
/// anything wrong or revealed Again. The learner can still pick another.
pub fn suggest_cloze(results: &[Match]) -> Grade {
    if results.contains(&Match::Wrong) {
        Grade::Again
    } else if results.contains(&Match::Close) {
        Grade::Hard
    } else {
        Grade::Good
    }
}

const STOP: &[&str] =
    &["the", "and", "of", "in", "with", "for", "a", "an", "or", "on", "by", "to", "from", "its"];

fn key_words(s: &str) -> Vec<String> {
    tokens(s)
        .into_iter()
        .filter_map(|t| match t {
            Tok::Word(w) if w.chars().count() >= 2 && !STOP.contains(&w.as_str()) => Some(w),
            Tok::Num(n) => Some(n.to_string()),
            _ => None,
        })
        .collect()
}

/// Words that name a kind of thing rather than the thing ("syndrome",
/// "hypertension") or qualify it ("recurrent"). A point is only recalled when
/// its most specific word is.
const GENERIC: &[&str] = &[
    "syndrome",
    "disease",
    "disorder",
    "failure",
    "injury",
    "hypertension",
    "infection",
    "infections",
    "deficiency",
    "cancer",
    "carcinoma",
    "tumor",
    "tumour",
    "test",
    "level",
    "levels",
    "cell",
    "cells",
    "type",
    "liver",
    "hepatic",
    "acute",
    "chronic",
    "primary",
    "secondary",
    "recurrent",
    "refractory",
    "severe",
    "mild",
    "early",
    "late",
    "high",
    "low",
    "increased",
    "decreased",
    "raised",
    "reduced",
    "elevated",
    "risk",
    "factor",
    "factors",
];

/// A typed word covers a wanted one when they match, or share a stem that
/// is most of the wanted word ("regurg" for "regurgitation", not "card" for
/// "cardiomyopathy").
fn word_hit(want: &str, have: &[String]) -> bool {
    let want_len = want.chars().count();
    have.iter().any(|h| {
        h == want || {
            let common = want.chars().zip(h.chars()).take_while(|(a, b)| a == b).count();
            common >= 4 && common * 5 >= want_len * 3
        }
    })
}

/// Which points a free-typed recall already covers, to pre-tick them. A point
/// counts when at least half of its key words appear somewhere in what was
/// typed, its most specific word among them ("cardiomyopathy" covers
/// "Hypertrophic cardiomyopathy"; "pulmonary hypertension" doesn't cover
/// "Systemic hypertension").
pub fn recalled(points: &[String], typed: &str) -> Vec<bool> {
    let have = key_words(typed);
    points
        .iter()
        .map(|p| {
            let want = key_words(p);
            if want.is_empty() || have.is_empty() {
                return false;
            }
            let hits = want.iter().filter(|w| word_hit(w, &have)).count();
            let key =
                want.iter().filter(|w| !GENERIC.contains(&w.as_str())).max_by_key(|w| w.chars().count());
            hits * 2 >= want.len() && key.is_none_or(|k| word_hit(k, &have))
        })
        .collect()
}

/// The headings of an essay outline with their bullet points.
pub fn outline_sections(outline: &[OutlineEntry]) -> Vec<(String, Vec<String>)> {
    outline
        .iter()
        .flat_map(|e| match e {
            OutlineEntry::Heading(h) => vec![(h.clone(), Vec::new())],
            OutlineEntry::Section(map) => map.iter().map(|(h, b)| (h.clone(), b.clone())).collect(),
        })
        .collect()
}

mod checkpoint;
pub use checkpoint::*;

#[cfg(test)]
mod tests;
