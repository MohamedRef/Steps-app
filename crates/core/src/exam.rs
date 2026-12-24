//! The question bank and mock exams: which MCQs to ask, in what order, how
//! long the paper may take, and how it scored. Pure logic: the app passes in
//! the clock, the seed and the answer history. What he does to a question
//! on the paper (marks, struck options, highlighted words) is kept on its
//! [`Answer`]; [`stem`] holds the highlight ranges and [`summary`] the
//! numbers of the end-of-paper screen.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::content::{Body, Lecture, Status};
use crate::review::{Confidence, ErrorReason, Grade, Origin, ReviewEvent};

pub mod stem;
mod summary;

pub use stem::Span;
pub use summary::{Graded, Summary, retake, summary};

/// 90 seconds per question in timed mode and in blocks, as on Step 1
/// (since 14 May 2026: fourteen 30-minute blocks of at most 20 items,
/// usmle.org/step-exams/step-1).
pub const MS_PER_QUESTION: u64 = 90_000;
/// The default block length: a full Step 1 block.
pub const MOCK_SIZE: usize = 20;

/// One MCQ from the library, with the lecture it came from.
#[derive(Debug, Clone, Copy)]
pub struct Mcq<'a> {
    pub lecture: &'a str,
    pub id: &'a str,
    pub topic: Option<&'a str>,
    pub tags: &'a [String],
    pub stem: &'a str,
    pub options: &'a [String],
    pub answer: usize,
    /// The id its last result is kept under: the item it is `same_as`, or
    /// its own id (docs/CONTENT.md § Duplicates).
    pub key: &'a str,
}

/// Every askable MCQ in these lectures, in file order. Items Mohamed marked
/// wrong (`rejected`) never come up.
pub fn mcqs<'a>(lectures: impl IntoIterator<Item = &'a Lecture>) -> Vec<Mcq<'a>> {
    let mut out = Vec::new();
    for lecture in lectures {
        for item in &lecture.items {
            if item.status == Status::Rejected {
                continue;
            }
            if let Body::Mcq { stem, options, answer, .. } = &item.body {
                out.push(Mcq {
                    lecture: &lecture.lecture,
                    id: &item.id,
                    key: item.same_as.as_deref().unwrap_or(&item.id),
                    topic: item.topic.as_deref(),
                    tags: &item.tags,
                    stem,
                    options,
                    answer: *answer,
                });
            }
        }
    }
    out
}

/// The last result of each item answered in the bank, by item id. Items
/// linked by `same_as` share one entry, under the id they link to.
pub type LastResults = BTreeMap<String, bool>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Only {
    #[default]
    All,
    /// Never answered, or wrong the last time.
    WrongOrUnseen,
    /// Marked on a paper and not unmarked since ([`History::marked`]).
    Marked,
}

/// Which questions the bank draws from: Steps' own, Mohamed's VQ bank,
/// which he keeps apart as «أسئلة MH» (2026-11-19), or a category of the
/// questions he added from a file (`crate::ownq`). A paper never mixes them.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Set {
    #[default]
    Steps,
    /// Questions tagged [`crate::sealed::TAG`].
    Vq,
    /// His questions of one category (tagged `mine:<category>`).
    Own(String),
}

impl Set {
    /// The set `q` belongs to.
    pub fn of(q: &Mcq) -> Set {
        Set::of_tags(q.tags)
    }

    /// The set an item with these tags belongs to.
    pub fn of_tags(tags: &[String]) -> Set {
        if tags.iter().any(|t| t == crate::sealed::TAG) {
            Set::Vq
        } else if let Some(c) = crate::ownq::category_of(tags) {
            Set::of_category(c)
        } else {
            Set::Steps
        }
    }

    /// The set his questions of `category` are in: their own, except that
    /// MH questions join the MH bank.
    pub fn of_category(category: &str) -> Set {
        if crate::ownq::is_mh(category) { Set::Vq } else { Set::Own(category.to_string()) }
    }

    pub fn holds(&self, q: &Mcq) -> bool {
        Set::of(q) == *self
    }

    /// Every set `pool` has questions of, Steps' first, then the VQ bank,
    /// then his categories by name.
    pub fn present(pool: &[Mcq]) -> Vec<Set> {
        let mut out: BTreeSet<Set> = BTreeSet::new();
        for q in pool {
            out.insert(Set::of(q));
        }
        out.into_iter().collect()
    }
}

/// What the bank screen asks for. An empty set means "any".
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Filter {
    /// The questions it draws from; filters saved before sets read as Steps'.
    #[serde(default)]
    pub set: Set,
    pub lectures: BTreeSet<String>,
    /// `(lecture, topic)`: topic ids are only unique inside a lecture.
    pub topics: BTreeSet<(String, String)>,
    /// Any of these tags.
    pub tags: BTreeSet<String>,
    pub only: Only,
}

impl Filter {
    /// Whether `q` is in scope, given what the bank remembers (the last
    /// results and the marks).
    pub fn matches(&self, q: &Mcq, history: &History) -> bool {
        let lecture_ok = self.lectures.is_empty() || self.lectures.contains(q.lecture);
        let topic_ok = self.topics.is_empty()
            || q.topic.is_some_and(|t| self.topics.contains(&(q.lecture.to_string(), t.to_string())));
        let tags_ok = self.tags.is_empty() || q.tags.iter().any(|t| self.tags.contains(t));
        let only_ok = match self.only {
            Only::All => true,
            Only::WrongOrUnseen => history.last.get(q.key) != Some(&true),
            Only::Marked => history.marked.contains(q.id),
        };
        self.set.holds(q) && lecture_ok && topic_ok && tags_ok && only_ok
    }

    /// Whether it narrows its set at all: a lecture, topic, tag or result.
    pub fn narrowed(&self) -> bool {
        *self != Filter { set: self.set.clone(), ..Filter::default() }
    }

    /// The matching questions, one of each `same_as` group (the first).
    pub fn select<'a>(&self, pool: &[Mcq<'a>], history: &History) -> Vec<Mcq<'a>> {
        once_per_group(pool.iter().filter(|q| self.matches(q, history)).copied())
    }
}

/// One question of each `same_as` group, the first in `pool` order: the
/// twins ask the same thing, so a paper never asks it twice.
pub fn once_per_group<'a>(pool: impl IntoIterator<Item = Mcq<'a>>) -> Vec<Mcq<'a>> {
    let mut seen = BTreeSet::new();
    pool.into_iter().filter(|q| seen.insert(q.key)).collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    /// Explanation after every question, no clock.
    Tutor,
    /// A clock, and the review at the end.
    Timed,
    /// A timed paper mixed across lectures, scored per lecture and topic.
    Mock,
}

impl Mode {
    pub fn timed(self) -> bool {
        self != Self::Tutor
    }

    pub fn origin(self) -> Origin {
        match self {
            Self::Mock => Origin::Mock,
            _ => Origin::Bank,
        }
    }
}

/// One question on a paper. `order[shown] = original option index`, so the
/// options can be shuffled while `answer` keeps pointing at the original.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Question {
    pub id: String,
    pub lecture: String,
    pub topic: Option<String>,
    pub answer: usize,
    pub order: Vec<usize>,
    /// The item it is `same_as`, whose last result it shares.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub same_as: Option<String>,
}

impl Question {
    fn new(q: &Mcq, rng: &mut Rng) -> Self {
        let order = option_order(q.options, rng);
        Self {
            id: q.id.to_string(),
            lecture: q.lecture.to_string(),
            topic: q.topic.map(str::to_string),
            answer: q.answer,
            order,
            same_as: (q.key != q.id).then(|| q.key.to_string()),
        }
    }
}

pub use study_assessment::{Rng, option_order, shufflable};

/// A practice set from the bank: the filtered questions in random order,
/// at most `count` of them.
pub fn practice(selected: &[Mcq], count: usize, seed: u64) -> Vec<Question> {
    let mut rng = Rng::new(seed);
    let selected = once_per_group(selected.iter().copied());
    let mut picked: Vec<&Mcq> = selected.iter().collect();
    rng.shuffle(&mut picked);
    picked.truncate(count);
    picked.into_iter().map(|q| Question::new(q, &mut rng)).collect()
}

/// A mock paper of `count` questions, spread across lectures in proportion
/// to how many MCQs each has, and across each lecture's topics in turn.
pub fn mock(pool: &[Mcq], count: usize, seed: u64) -> Vec<Question> {
    let mut rng = Rng::new(seed);
    let pool = once_per_group(pool.iter().copied());
    let count = count.min(pool.len());
    let mut by_lecture: BTreeMap<&str, Vec<&Mcq>> = BTreeMap::new();
    for q in &pool {
        by_lecture.entry(q.lecture).or_default().push(q);
    }
    let sizes: Vec<usize> = by_lecture.values().map(Vec::len).collect();
    let quotas = largest_remainder(&sizes, count);

    let mut picked = Vec::with_capacity(count);
    for (qs, quota) in by_lecture.into_values().zip(quotas) {
        // Shuffle, then deal round-robin across topics so one topic can't
        // fill a lecture's whole share.
        let mut by_topic: BTreeMap<Option<&str>, Vec<&Mcq>> = BTreeMap::new();
        for q in qs {
            by_topic.entry(q.topic).or_default().push(q);
        }
        let mut piles: Vec<Vec<&Mcq>> = by_topic.into_values().collect();
        for pile in &mut piles {
            rng.shuffle(pile);
        }
        rng.shuffle(&mut piles);
        let mut taken = 0;
        while taken < quota {
            for pile in &mut piles {
                if taken < quota
                    && let Some(q) = pile.pop()
                {
                    picked.push(q);
                    taken += 1;
                }
            }
        }
    }
    rng.shuffle(&mut picked);
    picked.into_iter().map(|q| Question::new(q, &mut rng)).collect()
}

/// Split `total` across groups in proportion to `sizes`, never more than a
/// group has.
fn largest_remainder(sizes: &[usize], total: usize) -> Vec<usize> {
    let sum: usize = sizes.iter().sum();
    if sum == 0 {
        return vec![0; sizes.len()];
    }
    let total = total.min(sum);
    let mut quotas: Vec<usize> = sizes.iter().map(|s| s * total / sum).collect();
    let mut rest: Vec<(usize, usize)> = sizes.iter().enumerate().map(|(i, s)| (s * total % sum, i)).collect();
    rest.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    let mut left = total - quotas.iter().sum::<usize>();
    for (_, i) in rest.iter().cycle() {
        if left == 0 {
            break;
        }
        if quotas[*i] < sizes[*i] {
            quotas[*i] += 1;
            left -= 1;
        }
    }
    quotas
}

/// How long a timed paper of `n` questions may take.
pub fn time_limit_ms(n: usize) -> u64 {
    n as u64 * MS_PER_QUESTION
}

/// Time left on a timed paper; 0 once it is over.
pub fn remaining_ms(n: usize, started_ms: i64, now_ms: i64) -> u64 {
    let used = now_ms.saturating_sub(started_ms).max(0) as u64;
    time_limit_ms(n).saturating_sub(used)
}

/// What Mohamed did with one question.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answer {
    /// The original option index, not the shown position.
    pub chosen: Option<usize>,
    pub took_ms: u32,
    /// Marked («متعلّم عليه»). A mark outlives the paper: the bank keeps
    /// every marked question in [`History::marked`].
    pub flagged: bool,
    /// How sure he was before checking, when he said.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confidence: Option<Confidence>,
    /// Why he missed it, when he said (wrong answers only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<ErrorReason>,
    /// Options he struck out, by original index: drawn muted and crossed
    /// out, and still selectable.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub struck: BTreeSet<usize>,
    /// Words of the stem he highlighted ([`stem`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub highlights: Vec<Span>,
}

impl Answer {
    pub fn correct(&self, q: &Question) -> bool {
        self.chosen == Some(q.answer)
    }

    /// Right, wrong, or left blank.
    pub fn graded(&self, q: &Question) -> Graded {
        match self.chosen {
            None => Graded::Blank,
            Some(_) if self.correct(q) => Graded::Right,
            Some(_) => Graded::Wrong,
        }
    }

    /// Strikes the option out, or brings it back.
    pub fn toggle_strike(&mut self, option: usize) {
        if !self.struck.remove(&option) {
            self.struck.insert(option);
        }
    }

    /// Highlights the stem's characters `start..end`, or takes the
    /// highlight off them when they are all highlighted already.
    pub fn toggle_highlight(&mut self, start: usize, end: usize) {
        stem::toggle(&mut self.highlights, Span(start, end));
    }
}

/// An MCQ answered wrong is Again for that item, a right one is Good.
/// Questions left blank on a timed paper send nothing: he never got to them.
pub fn review_event(q: &Question, a: &Answer, mode: Mode, at_ms: i64) -> Option<ReviewEvent> {
    a.chosen?;
    Some(ReviewEvent {
        item_id: q.id.clone(),
        grade: if a.correct(q) { Grade::Good } else { Grade::Again },
        origin: mode.origin(),
        at_ms,
        took_ms: a.took_ms,
        confidence: a.confidence,
        // A reason left over from a changed answer doesn't follow a right one.
        reason: a.reason.filter(|_| !a.correct(q)),
    })
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Score {
    pub right: u32,
    pub total: u32,
}

impl Score {
    fn add(&mut self, right: bool) {
        self.total += 1;
        self.right += u32::from(right);
    }

    /// Whole percent, rounded half up.
    pub fn percent(self) -> u32 {
        (self.right * 200 + self.total).checked_div(self.total * 2).unwrap_or(0)
    }
}

/// A finished paper. Blank answers count as wrong.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Outcome {
    pub mode: Mode,
    /// The questions it was drawn from; papers from before sets read as Steps'.
    #[serde(default)]
    pub set: Set,
    pub at_ms: i64,
    pub took_ms: u64,
    pub total: Score,
    pub unanswered: u32,
    pub by_lecture: BTreeMap<String, Score>,
    /// Keyed `lecture/topic`.
    pub by_topic: BTreeMap<String, Score>,
}

pub fn score(questions: &[Question], answers: &[Answer], mode: Mode, at_ms: i64, took_ms: u64) -> Outcome {
    // A paper is the VQ bank's when every question on it is one of its own.
    let vq = !questions.is_empty() && questions.iter().all(|q| crate::sealed::number(&q.id).is_some());
    let mut out = Outcome {
        mode,
        set: if vq { Set::Vq } else { Set::Steps },
        at_ms,
        took_ms,
        total: Score::default(),
        unanswered: 0,
        by_lecture: BTreeMap::new(),
        by_topic: BTreeMap::new(),
    };
    let blank = Answer::default();
    for (i, q) in questions.iter().enumerate() {
        let a = answers.get(i).unwrap_or(&blank);
        let right = a.correct(q);
        out.total.add(right);
        out.unanswered += u32::from(a.chosen.is_none());
        out.by_lecture.entry(q.lecture.clone()).or_default().add(right);
        if let Some(t) = &q.topic {
            out.by_topic.entry(format!("{}/{t}", q.lecture)).or_default().add(right);
        }
    }
    out
}

/// Topics scoring under `below` percent with at least `min` questions,
/// weakest first: "what to revise next" on the result screen.
pub fn weak_topics(o: &Outcome, below: u32, min: u32) -> Vec<(&str, Score)> {
    let mut weak: Vec<(&str, Score)> = o
        .by_topic
        .iter()
        .filter(|(_, s)| s.total >= min && s.percent() < below)
        .map(|(k, s)| (k.as_str(), *s))
        .collect();
    weak.sort_by_key(|(k, s)| (s.percent(), *k));
    weak
}

/// What to revise first after a paper: topics under `below` percent with at
/// least two questions, or, when a mixed mock spreads too thin for that, any
/// topic under `below` (#233). Empty only when no topic is under `below`.
pub fn focus_topics(o: &Outcome, below: u32) -> Vec<(&str, Score)> {
    let weak = weak_topics(o, below, 2);
    if weak.is_empty() { weak_topics(o, below, 1) } else { weak }
}

/// The bank's own memory: the last result per item (for "wrong or unseen"),
/// every finished timed paper, and the questions he marked. Serde so the
/// store can keep it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct History {
    pub last: LastResults,
    pub papers: Vec<Outcome>,
    /// Item ids marked on any paper and not unmarked since: a mark outlives
    /// its paper, so a later paper can be drawn from them ([`Only::Marked`]).
    #[serde(default)]
    pub marked: BTreeSet<String>,
}

impl History {
    pub fn record(&mut self, questions: &[Question], answers: &[Answer]) {
        for (q, a) in questions.iter().zip(answers) {
            if a.chosen.is_some() {
                self.last.insert(q.same_as.clone().unwrap_or_else(|| q.id.clone()), a.correct(q));
            }
        }
    }

    /// Marks `id` (or unmarks it); whether that changed anything.
    pub fn mark(&mut self, id: &str, on: bool) -> bool {
        if on { self.marked.insert(id.to_string()) } else { self.marked.remove(id) }
    }

    /// Shows the marks he already made on a new paper's questions, so
    /// unmarking one there takes it off the list.
    pub fn marks_on(&self, questions: &[Question], answers: &mut [Answer]) {
        for (q, a) in questions.iter().zip(answers) {
            a.flagged = self.marked.contains(&q.id);
        }
    }
}

#[cfg(test)]
mod tests;
