//! The bank's start screen: filters, tutor/timed start, the Step 1 style
//! block (systems he picks, 10–20 questions, 90 s each, timed or with the
//! explanation after each), and the history of finished papers.

use std::collections::BTreeSet;

use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
use steps_core::exam::{self, Filter, MOCK_SIZE, Mode, Only, Set};
use steps_core::program::{Group, course_of};

use super::{
    HISTORY, PAUSED, date, lecture_title, minutes, now_ms, resume, short_lecture_title, start, start_paper,
    study_lectures, study_lectures_where, submit_paused, topic_title,
};
use crate::content::Library;
use crate::i18n::bank as tx;
use crate::i18n::count::{LECTURE, MINUTE, QUESTION, TOPIC, count as counted};

/// The filters stay put between papers, and across launches (`SETUP_KEY`).
static FILTER: GlobalSignal<Filter> = Signal::global(Filter::default);
static COUNT: GlobalSignal<usize> = Signal::global(|| 20);
static MOCK_COUNT: GlobalSignal<usize> = Signal::global(|| MOCK_SIZE);
/// The block's systems and disciplines (course ids); empty = all of them.
static BLOCK_COURSES: GlobalSignal<BTreeSet<String>> = Signal::global(BTreeSet::new);
/// A block with the explanation after each question instead of the clock.
static BLOCK_TUTOR: GlobalSignal<bool> = Signal::global(|| false);
/// Practice with the explanation, practice against the clock, or a mock.
static MODE: GlobalSignal<Mode> = Signal::global(|| Mode::Tutor);
/// Whether the lecture, topic and tag filters are open.
static ADVANCED: GlobalSignal<bool> = Signal::global(|| false);
static RESTORED: GlobalSignal<bool> = Signal::global(|| false);

/// The last scope, count and mode, kept on this device: the bank opens the
/// way he left it.
const SETUP_KEY: &str = "bank.setup";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Saved {
    #[serde(default = "tutor")]
    mode: Mode,
    #[serde(default)]
    filter: Filter,
    #[serde(default = "twenty")]
    count: usize,
    #[serde(default = "mock_size")]
    mock_count: usize,
    #[serde(default)]
    advanced: bool,
    #[serde(default)]
    block_courses: BTreeSet<String>,
    #[serde(default)]
    block_tutor: bool,
}

fn tutor() -> Mode {
    Mode::Tutor
}
fn twenty() -> usize {
    20
}
fn mock_size() -> usize {
    MOCK_SIZE
}

impl Saved {
    fn now() -> Self {
        Saved {
            mode: *MODE.peek(),
            filter: FILTER.peek().clone(),
            count: *COUNT.peek(),
            mock_count: *MOCK_COUNT.peek(),
            advanced: *ADVANCED.peek(),
            block_courses: BLOCK_COURSES.peek().clone(),
            block_tutor: *BLOCK_TUTOR.peek(),
        }
    }

    /// Drop lectures, topics and tags the content no longer has, and counts
    /// the screen doesn't offer, so an old scope never hides every question.
    fn pruned(mut self, pool: &[exam::Mcq]) -> Self {
        let lectures: BTreeSet<&str> = pool.iter().map(|q| q.lecture).collect();
        let topics: BTreeSet<(&str, &str)> =
            pool.iter().filter_map(|q| Some((q.lecture, q.topic?))).collect();
        let tags: BTreeSet<&str> = pool.iter().flat_map(|q| q.tags.iter().map(String::as_str)).collect();
        self.filter.lectures.retain(|l| lectures.contains(l.as_str()));
        self.filter.topics.retain(|(l, t)| topics.contains(&(l.as_str(), t.as_str())));
        self.filter.tags.retain(|t| tags.contains(t.as_str()));
        if !pool.iter().any(|q| self.filter.set.holds(q)) {
            self.filter.set = Set::Steps;
        }
        let lib = Library::get();
        self.block_courses.retain(|c| lib.program.course(c).is_some());
        if !COUNTS.contains(&self.count) {
            self.count = twenty();
        }
        if !MOCK_COUNTS.contains(&self.mock_count) {
            self.mock_count = mock_size();
        }
        self
    }
}

/// Once per launch: the scope and mode he used last.
fn restore(pool: &[exam::Mcq]) {
    if *RESTORED.peek() {
        return;
    }
    *RESTORED.write() = true;
    let Some(saved) = crate::store::shared().local_setting::<Saved>(SETUP_KEY) else { return };
    let saved = saved.pruned(pool);
    *MODE.write() = saved.mode;
    *FILTER.write() = saved.filter;
    *COUNT.write() = saved.count;
    *MOCK_COUNT.write() = saved.mock_count;
    *ADVANCED.write() = saved.advanced;
    *BLOCK_COURSES.write() = saved.block_courses;
    *BLOCK_TUTOR.write() = saved.block_tutor;
}

/// The MCQs a block draws from: every written lecture of the chosen
/// systems, whatever course is in view.
fn block_lectures() -> Vec<steps_core::content::Lecture> {
    let chosen = BLOCK_COURSES.peek().clone();
    study_lectures_where(|l| chosen.is_empty() || chosen.contains(course_of(l)))
}

/// Courses with MCQs, in the book's order, with how many: the block's
/// system chips.
fn block_courses(pool: &[exam::Mcq]) -> Vec<(Group, String, String, usize)> {
    Library::get()
        .program
        .courses
        .iter()
        .map(|c| {
            (
                c.group,
                c.id.clone(),
                c.short.clone(),
                pool.iter().filter(|q| course_of(q.lecture) == c.id).count(),
            )
        })
        .filter(|(.., n)| *n > 0)
        .collect()
}

/// Narrows the filters to one lecture, or one of its topics (a lecture
/// page's "questions", a weak topic after a paper), as practice.
pub fn focus(lecture: &str, topic: Option<String>) {
    let mut f = Filter {
        lectures: BTreeSet::from([lecture.to_string()]),
        topics: topic.into_iter().map(|t| (lecture.to_string(), t)).collect(),
        set: FILTER.peek().set.clone(),
        ..Filter::default()
    };
    // The set in view, if it has questions there; else the one that has.
    let owned = study_lectures();
    let pool = exam::mcqs(&owned);
    let history = HISTORY.peek();
    if f.select(&pool, &history).is_empty()
        && let Some(other) = Set::present(&pool).into_iter().find(|s| {
            *s != f.set && !Filter { set: s.clone(), ..f.clone() }.select(&pool, &history).is_empty()
        })
    {
        f.set = other;
    }
    drop(history);
    *FILTER.write() = f;
    if *MODE.peek() == Mode::Mock {
        *MODE.write() = Mode::Tutor;
    }
}

/// Keeps only the lecture and topic picks of the course in view.
pub fn course_changed() {
    let shows = crate::courses::focus::shows;
    let mut f = FILTER.peek().clone();
    f.lectures.retain(|l| shows(l));
    f.topics.retain(|(l, _)| shows(l));
    if f != *FILTER.peek() {
        *FILTER.write() = f;
    }
}

/// "All lectures", or "all of <course>" with one course in view.
fn all_lectures() -> String {
    let lib = Library::get();
    crate::courses::focus::current()
        .and_then(|id| lib.program.courses.iter().find(|c| c.id == id))
        .map_or_else(|| tx::ALL_LECTURES.to_string(), |c| tx::all_of(&c.short))
}

const COUNTS: [usize; 4] = [10, 20, 40, usize::MAX];
/// Step 1 blocks hold up to 20 questions (30 minutes) since May 2026.
const MOCK_COUNTS: [usize; 3] = [10, 15, 20];
const TAGS: [(&str, &str); 3] =
    [("high-yield", tx::TAG_HIGH_YIELD), ("book-question", tx::TAG_BOOK), ("numbers", tx::TAG_NUMBERS)];
const MODES: [(Mode, &str, &str); 3] = [
    (Mode::Tutor, tx::MODE_TUTOR_NAME, tx::MODE_TUTOR_HINT),
    (Mode::Timed, tx::MODE_TIMED_NAME, tx::MODE_TIMED_HINT),
    (Mode::Mock, tx::MODE_MOCK_NAME, tx::MODE_MOCK_HINT),
];

/// Why a scope has no questions, so the empty state can say it and offer
/// the one change that brings questions back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Empty {
    /// Every question in scope was right last time.
    AllRight,
    /// No question in scope is marked.
    NoneMarked,
    /// No question of the chosen kinds in scope.
    Tags,
    /// The chosen topics have no questions.
    Topics,
}

fn why_empty(filter: &Filter, pool: &[exam::Mcq], history: &exam::History) -> Empty {
    let any = |f: &Filter| pool.iter().any(|q| f.matches(q, history));
    if filter.only != Only::All && any(&Filter { only: Only::All, ..filter.clone() }) {
        if filter.only == Only::Marked { Empty::NoneMarked } else { Empty::AllRight }
    } else if !filter.tags.is_empty()
        && any(&Filter { tags: BTreeSet::new(), only: Only::All, ..filter.clone() })
    {
        Empty::Tags
    } else {
        Empty::Topics
    }
}

/// Undo just the restriction that emptied the scope.
fn widen(reason: Empty) {
    let mut f = FILTER.write();
    match reason {
        Empty::AllRight | Empty::NoneMarked => f.only = Only::All,
        Empty::Tags => {
            f.tags.clear();
            f.only = Only::All;
        }
        Empty::Topics => *f = Filter { set: f.set.clone(), ..Filter::default() },
    }
}

/// Moves the bank to another set of questions, with its own scope: the
/// lectures, topics and kinds picked in one set mean nothing in the other.
pub(super) fn choose_set(set: Set) {
    let mut f = FILTER.write();
    if f.set != set {
        let only = f.only;
        *f = Filter { set, only, ..Filter::default() };
    }
}

/// The sets with questions, each with how many: none when Steps' own are
/// all there is, so the switch only shows once the VQ bank is open.
fn sets(all: &[exam::Mcq]) -> Vec<(Set, usize)> {
    let mut present = Set::present(all);
    if !present.contains(&Set::Steps) {
        present.insert(0, Set::Steps);
    }
    let counts: Vec<(Set, usize)> = present
        .into_iter()
        .map(|s| {
            let n = all.iter().filter(|q| s.holds(q)).count();
            (s, n)
        })
        .collect();
    if counts.len() > 1 { counts } else { Vec::new() }
}

/// `set`, or Steps' own when `pool` has none of it (the VQ key was let go).
fn in_view(set: Set, pool: &[exam::Mcq]) -> Set {
    if pool.iter().any(|q| set.holds(q)) { set } else { Set::Steps }
}

/// The MH questions the pack carries sealed but this device didn't open:
/// how many, and the way to the key in Settings › بياناتك.
#[component]
fn MhLocked(n: usize) -> Element {
    let settings = use_context::<crate::settings::SettingsNav>();
    rsx! {
        // The whole card leads to the key (the button's click bubbles up).
        crate::ui::Card { class: "card-action bank-mh-locked",
            onclick: move |_| settings.show(Some(crate::settings::Section::Data)),
            p { {crate::i18n::vq::locked_here(n)} }
            button { class: "btn btn-secondary", r#type: "button", {crate::i18n::vq::TO_KEY} }
        }
    }
}

fn set_name(set: &Set) -> String {
    match set {
        Set::Steps => tx::SET_STEPS.to_string(),
        Set::Vq => crate::i18n::vq::SET.to_string(),
        Set::Own(c) => crate::i18n::ownq::set(c),
    }
}

/// The bank's heading with `set` in view.
fn bank_title(set: &Set) -> String {
    match set {
        Set::Steps => tx::TITLE.to_string(),
        Set::Vq => crate::i18n::vq::BANK_TITLE.to_string(),
        Set::Own(c) => crate::i18n::ownq::bank_title(c),
    }
}

/// The scope in a few words: its title (English titles flagged `latin`) and
/// what else narrows it.
fn scope_title(filter: &Filter, lectures: &[(String, usize)]) -> (String, bool) {
    match (filter.lectures.len(), filter.topics.len()) {
        (_, 1) => {
            let (l, t) = filter.topics.iter().next().expect("one topic");
            (topic_title(l, t), true)
        }
        (_, n) if n > 1 => (counted(n, &TOPIC), false),
        (1, _) => (short_lecture_title(filter.lectures.iter().next().expect("one lecture")), true),
        (0, _) if lectures.len() == 1 => (short_lecture_title(&lectures[0].0), true),
        (0, _) => (all_lectures(), false),
        (n, _) => (counted(n, &LECTURE), false),
    }
}

#[component]
pub fn Setup() -> Element {
    let lib = Library::get();
    let owned = study_lectures();
    let all = exam::mcqs(&owned);
    use_hook(|| restore(&all));
    // Keep the scope and mode for the next launch whenever they change.
    use_effect(|| {
        let _ = (MODE.read(), FILTER.read(), COUNT.read(), MOCK_COUNT.read(), ADVANCED.read());
        let _ = (BLOCK_COURSES.read(), BLOCK_TUTOR.read());
        let _ = crate::store::shared().put_local_setting(SETUP_KEY, &Saved::now());
    });
    if all.is_empty() {
        return rsx! {
            crate::ui::Card {
                h1 { {tx::TITLE} }
                h2 { class: "muted", {tx::EMPTY_TITLE} }
                p { {tx::EMPTY_BODY} }
            }
            History { set: Set::Steps }
        };
    }

    let mode = *MODE.read();
    let advanced = *ADVANCED.read() && mode != Mode::Mock;
    let mh_locked = if lib.vq.opened() == 0 { lib.vq.sealed } else { 0 };
    // Steps' own questions or the VQ bank's, never both on one paper.
    let sets = sets(&all);
    let mut filter = FILTER.read().clone();
    if sets.is_empty() {
        filter.set = Set::Steps;
    }
    let set = filter.set.clone();
    let pool: Vec<exam::Mcq> = all.iter().filter(|q| set.holds(q)).copied().collect();
    let history = HISTORY.read();
    let selected = filter.select(&pool, &history);
    let empty_reason = selected.is_empty().then(|| why_empty(&filter, &pool, &history));
    drop(history);
    let available = selected.len();
    let count = *COUNT.read();
    let mock_count = *MOCK_COUNT.read();

    // Lectures that have MCQs, with how many.
    let mut lectures: Vec<(String, usize)> = Vec::new();
    for q in &pool {
        match lectures.last_mut() {
            Some((l, n)) if l == q.lecture => *n += 1,
            _ => lectures.push((q.lecture.to_string(), 1)),
        }
    }
    // Topics of the chosen lectures, in book order. With several lectures and
    // none chosen there would be dozens, so they wait for a lecture pick.
    let several_lectures = lectures.len() > 1;
    let mut topics: Vec<(String, String)> = Vec::new();
    if !several_lectures || !filter.lectures.is_empty() {
        for q in pool.iter().filter(|q| filter.lectures.is_empty() || filter.lectures.contains(q.lecture)) {
            if let Some(t) = q.topic {
                let key = (q.lecture.to_string(), t.to_string());
                if !topics.contains(&key) {
                    topics.push(key);
                }
            }
        }
        let rank = |(l, t): &(String, String)| {
            let pos = lib.lectures.get(l).and_then(|lec| lec.topics.iter().position(|x| &x.id == t));
            (l.clone(), pos.unwrap_or(usize::MAX))
        };
        topics.sort_by_key(rank);
    }
    let tags_present: BTreeSet<&str> = pool.iter().flat_map(|q| q.tags.iter().map(String::as_str)).collect();
    let tags: Vec<(&str, &str)> = TAGS.into_iter().filter(|(t, _)| tags_present.contains(t)).collect();
    // What else narrows the scope, said under its title.
    let mut narrowing: Vec<String> = Vec::new();
    if set != Set::Steps {
        narrowing.push(set_name(&set));
    }
    narrowing
        .extend(TAGS.iter().filter(|(t, _)| filter.tags.contains(*t)).map(|(_, label)| label.to_string()));
    match filter.only {
        Only::WrongOrUnseen => narrowing.push(tx::ONLY_WRONG.to_string()),
        Only::Marked => narrowing.push(tx::ONLY_MARKED.to_string()),
        Only::All => {}
    }
    let (title, latin) = scope_title(&filter, &lectures);
    let filtered = filter.narrowed();

    let start_practice = move |_| {
        let mut filter = FILTER.read().clone();
        let lectures = study_lectures();
        let pool = exam::mcqs(&lectures);
        filter.set = in_view(filter.set.clone(), &pool);
        let selected = filter.select(&pool, &HISTORY.read());
        start(*MODE.read(), exam::practice(&selected, *COUNT.read(), now_ms() as u64));
    };
    let start_mock = move |_| {
        let lectures = block_lectures();
        let all = exam::mcqs(&lectures);
        let set = in_view(FILTER.read().set.clone(), &all);
        let pool: Vec<exam::Mcq> = all.into_iter().filter(|q| set.holds(q)).collect();
        let mode = if *BLOCK_TUTOR.read() { Mode::Tutor } else { Mode::Mock };
        start_paper(mode, true, exam::mock(&pool, *MOCK_COUNT.read(), now_ms() as u64));
    };
    let shown = count.min(available);
    // The block draws from every course, not just the one in view.
    let all_owned = study_lectures_where(|_| true);
    let all_pool: Vec<exam::Mcq> = exam::mcqs(&all_owned).into_iter().filter(|q| set.holds(q)).collect();
    let systems = block_courses(&all_pool);
    let chosen = BLOCK_COURSES.read().clone();
    let block_tutor = *BLOCK_TUTOR.read();
    let pool_size =
        all_pool.iter().filter(|q| chosen.is_empty() || chosen.contains(course_of(q.lecture))).count();
    let mock_shown = mock_count.min(pool_size);
    let has_history = HISTORY.read().papers.iter().any(|o| o.set == set);
    let mode_hint = if mode == Mode::Tutor { tx::PRESET_TUTOR } else { tx::PRESET_TIMED };

    rsx! {
        // Tablet landscape and the Mac: the setup in the wide column, past
        // papers beside it.
        div { class: if has_history { "tab-cols bank-cols" } else { "bank-cols" }, "data-wide": "main",
            div { class: "tab-main bank-setup",
                Paused {}
                header { class: "page-head",
                    crate::courses::CourseChip {}
                    h1 { "{bank_title(&set)}" }
                }
                // Which questions: Steps' own or the VQ bank's (MH).
                if !sets.is_empty() {
                    div { class: "segmented bank-sets", role: "radiogroup", "aria-label": tx::SET_LABEL,
                        for (s, n) in sets.iter().cloned() {
                            button {
                                key: "{s:?}",
                                role: "radio",
                                "aria-checked": if set == s { "true" } else { "false" },
                                onclick: { let s = s.clone(); move |_| choose_set(s.clone()) },
                                span { bdi { "{set_name(&s)}" } }
                                span { class: "seg-hint", {tx::questions(n)} }
                            }
                        }
                    }
                }
                // The MH set in view while this device can't open the sealed
                // MH questions (no key here, or the key went missing): say how
                // many wait and lead to the key, never just a smaller count.
                if set == Set::Vq && mh_locked > 0 {
                    MhLocked { n: mh_locked }
                }
                div { class: "segmented bank-modes", role: "radiogroup", "aria-label": tx::MODE_LABEL,
                    for (m, name, hint) in MODES {
                        button {
                            key: "{m:?}",
                            role: "radio",
                            "aria-checked": if mode == m { "true" } else { "false" },
                            onclick: move |_| *MODE.write() = m,
                            span { {name} }
                            span { class: "seg-hint", {hint} }
                        }
                    }
                }

                if mode == Mode::Mock {
                    crate::ui::Card { class: "bank-preset",
                        span { class: "chip", "data-tone": "accent", {tx::MOCK_SCOPE_CHIP} }
                        h2 { class: "bank-scope",
                            if chosen.is_empty() { {tx::BLOCK_ALL_SYSTEMS} } else { {tx::block_systems(chosen.len())} }
                        }
                        div { class: "bank-systems", role: "group", aria_label: tx::BLOCK_SYSTEMS,
                            span { class: "muted small", {tx::BLOCK_SYSTEMS} }
                            div { class: "chips",
                                Chip { on: chosen.is_empty(), onclick: move |_| BLOCK_COURSES.write().clear(), {tx::BLOCK_ALL_SYSTEMS} }
                            }
                            for g in [Group::General, Group::Systems] {
                                if systems.iter().any(|s| s.0 == g) {
                                    h3 { key: "{g:?}", class: "label course-label",
                                        bdi { if g == Group::General { {crate::i18n::courses::G_GENERAL} } else { {crate::i18n::courses::G_SYSTEMS} } }
                                    }
                                    div { class: "chips",
                                        for (_, id, short, n) in systems.iter().filter(|s| s.0 == g).cloned() {
                                            Chip {
                                                key: "{id}",
                                                on: chosen.contains(&id),
                                                onclick: {
                                                    let id = id.clone();
                                                    move |_| {
                                                        let mut c = BLOCK_COURSES.write();
                                                        if !c.remove(&id) {
                                                            c.insert(id.clone());
                                                        }
                                                    }
                                                },
                                                span { class: "chip-label", "{short}" }
                                                span { class: "count", {tx::questions(n)} }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        div { class: "bank-count",
                            span { class: "muted small", id: "bank-mock-count", {tx::COUNT} }
                            div { class: "chips", role: "radiogroup", "aria-labelledby": "bank-mock-count",
                                for c in MOCK_COUNTS {
                                    Count { key: "{c}", on: mock_count == c, onclick: move |_| *MOCK_COUNT.write() = c, bdi { "{c}" } }
                                }
                            }
                        }
                        div { class: "segmented bank-block-mode", role: "radiogroup", aria_label: tx::MODE_LABEL,
                            button {
                                role: "radio",
                                "aria-checked": if block_tutor { "false" } else { "true" },
                                onclick: move |_| *BLOCK_TUTOR.write() = false,
                                span { {tx::BLOCK_TIMED} }
                                span { class: "seg-hint", {tx::BLOCK_TIMED_HINT} }
                            }
                            button {
                                role: "radio",
                                "aria-checked": if block_tutor { "true" } else { "false" },
                                onclick: move |_| *BLOCK_TUTOR.write() = true,
                                span { {tx::BLOCK_TUTOR} }
                                span { class: "seg-hint", {tx::BLOCK_TUTOR_HINT} }
                            }
                        }
                        p { class: "bank-sum",
                            strong { {counted(mock_shown, &QUESTION)} }
                            if !block_tutor {
                                " · " {counted(minutes(exam::time_limit_ms(mock_shown)), &MINUTE)}
                            }
                            span { class: "muted", " · {tx::POOL_OF} " {counted(pool_size, &QUESTION)} }
                        }
                        button { class: "btn btn-primary btn-lg bank-go", disabled: mock_shown == 0, onclick: start_mock,
                            {tx::START_MOCK}
                        }
                    }
                    p { class: "note bank-scope-note", {tx::MOCK_SCOPE_NOTE} }
                } else {
                    crate::ui::Card { class: "bank-preset",
                        // The scope is what the card shows: tapping it opens
                        // the lecture, topic and tag choices.
                        button {
                            class: "tap tap-plain bank-scope-tap",
                            "aria-expanded": if advanced { "true" } else { "false" },
                            "aria-controls": "bank-advanced",
                            title: tx::CUSTOMISE,
                            onclick: move |_| { let open = *ADVANCED.peek(); *ADVANCED.write() = !open; },
                            span { class: "chip", "data-tone": "accent", if filtered { {tx::SCOPE_CHOSEN} } else { {tx::SCOPE_ALL} } }
                            if latin {
                                bdi { class: "bank-scope", lang: "en", "{title}" }
                            } else {
                                span { class: "bank-scope", "{title}" }
                            }
                            if !narrowing.is_empty() {
                                span { class: "muted small", {narrowing.join(" · ")} }
                            }
                        }
                        p { class: "muted small", {mode_hint} }
                        div { class: "bank-count",
                            span { class: "muted small", id: "bank-count", {tx::COUNT} }
                            div { class: "chips", role: "radiogroup", "aria-labelledby": "bank-count",
                                for c in COUNTS {
                                    Count {
                                        key: "{c}",
                                        on: count == c,
                                        onclick: move |_| *COUNT.write() = c,
                                        if c == usize::MAX { {tx::ALL} } else { bdi { "{c}" } }
                                    }
                                }
                            }
                        }
                        if let Some(reason) = empty_reason {
                            div { class: "note bank-empty", role: "status",
                                p { strong { {tx::NONE_MATCH} } }
                                p { class: "small",
                                    match reason {
                                        Empty::AllRight => tx::EMPTY_ALL_RIGHT,
                                        Empty::NoneMarked => tx::EMPTY_NONE_MARKED,
                                        Empty::Tags => tx::EMPTY_TAGS,
                                        Empty::Topics => tx::EMPTY_TOPICS,
                                    }
                                }
                                button { class: "btn btn-tonal", onclick: move |_| widen(reason),
                                    match reason {
                                        Empty::AllRight | Empty::NoneMarked => tx::WIDEN_ALL_RIGHT,
                                        Empty::Tags => tx::WIDEN_TAGS,
                                        Empty::Topics => tx::WIDEN_ALL,
                                    }
                                }
                            }
                        } else {
                            p { class: "bank-sum",
                                strong { {counted(shown, &QUESTION)} }
                                " · " {tx::ABOUT} " " {counted(minutes(exam::time_limit_ms(shown)), &MINUTE)}
                                span { class: "muted", " · {tx::POOL_OF} " {counted(available, &QUESTION)} }
                            }
                            button { class: "btn btn-primary btn-lg bank-go", "aria-keyshortcuts": "Enter", onclick: start_practice,
                                if mode == Mode::Tutor { {tx::START_TUTOR} } else { {tx::START_TIMED} }
                            }
                        }
                    }

                    button {
                        class: "btn btn-secondary bank-customise",
                        "aria-expanded": if advanced { "true" } else { "false" },
                        "aria-controls": "bank-advanced",
                        onclick: move |_| { let open = *ADVANCED.peek(); *ADVANCED.write() = !open; },
                        span { aria_hidden: "true", "⚙" }
                        if advanced { {tx::CUSTOMISE_CLOSE} } else { {tx::CUSTOMISE} }
                    }

                    if advanced {
                        crate::ui::Card { class: "bank-advanced", id: "bank-advanced",
                            if several_lectures {
                                h2 { class: "label", {tx::LECTURES} }
                                if filter.lectures.is_empty() {
                                    p { class: "muted small", {tx::PICK_LECTURE_FOR_TOPICS} }
                                }
                                // Nothing picked is every lecture, and says so (UX-28).
                                div { class: "chips",
                                    Chip {
                                        on: filter.lectures.is_empty() && filter.topics.is_empty(),
                                        onclick: move |_| {
                                            let mut f = FILTER.write();
                                            f.lectures.clear();
                                            f.topics.clear();
                                        },
                                        {all_lectures()}
                                    }
                                }
                                for group in crate::content::Library::get().by_course(lectures, |(id, _)| id.as_str()) {
                                    h3 { key: "{group.id}", class: "label course-label", "{group.short()}" }
                                    div { class: "chips",
                                        for (id, n) in group.rows.iter().cloned() {
                                            Chip {
                                                key: "{id}",
                                                on: filter.lectures.contains(&id),
                                                onclick: {
                                                    let id = id.clone();
                                                    move |_| {
                                                        let mut f = FILTER.write();
                                                        if !f.lectures.remove(&id) {
                                                            f.lectures.insert(id.clone());
                                                        }
                                                        // A lecture let go takes its topics with it.
                                                        let keep = f.lectures.clone();
                                                        f.topics.retain(|(l, _)| keep.contains(l));
                                                    }
                                                },
                                                title: lecture_title(&id),
                                                bdi { class: "chip-label", "{short_lecture_title(&id)}" }
                                                span { class: "count", {tx::questions(n)} }
                                            }
                                        }
                                    }
                                    // A picked lecture's topics open right under its
                                    // course, not under every lecture of the bank (UX-27).
                                    for (id, _) in group.rows.iter().filter(|(id, _)| filter.lectures.contains(id)).cloned() {
                                        div { key: "topics-{id}", class: "bank-topics", role: "group",
                                            "aria-label": "{tx::TOPICS_IN} {short_lecture_title(&id)}",
                                            span { class: "label",
                                                "{tx::TOPICS_IN} "
                                                bdi { "{short_lecture_title(&id)}" }
                                            }
                                            TopicChips {
                                                topics: topics.iter().filter(|(l, _)| *l == id).cloned().collect::<Vec<_>>(),
                                                picked: filter.topics.clone(),
                                            }
                                        }
                                    }
                                }
                            } else {
                                h2 { class: "label", {tx::TOPICS} }
                                if topics.is_empty() {
                                    p { class: "muted small", {tx::NO_TOPICS} }
                                } else {
                                    TopicChips { topics: topics.clone(), picked: filter.topics.clone() }
                                }
                            }

                            h2 { class: "label", {tx::TAGS} }
                            div { class: "chips",
                                for (tag, label) in tags {
                                    Chip {
                                        key: "{tag}",
                                        on: filter.tags.contains(tag),
                                        onclick: move |_| {
                                            let mut f = FILTER.write();
                                            if !f.tags.remove(tag) {
                                                f.tags.insert(tag.to_string());
                                            }
                                        },
                                        {label}
                                    }
                                }
                                // One at a time: wrong or unseen, or the marked ones.
                                for (only, label) in [(Only::WrongOrUnseen, tx::ONLY_WRONG), (Only::Marked, tx::ONLY_MARKED)] {
                                    Chip {
                                        key: "{only:?}",
                                        on: filter.only == only,
                                        onclick: move |_| {
                                            let mut f = FILTER.write();
                                            f.only = if f.only == only { Only::All } else { only };
                                        },
                                        {label}
                                    }
                                }
                            }
                            if filtered {
                                button { class: "btn btn-ghost bank-reset",
                                    onclick: move |_| {
                                        let set = FILTER.peek().set.clone();
                                        *FILTER.write() = Filter { set, ..Filter::default() };
                                    },
                                    {tx::RESET_SCOPE}
                                }
                            }
                            // The count and the start stay at hand while he
                            // picks, however long the list (UX-27).
                            div { class: "bank-pin",
                                if empty_reason.is_some() {
                                    p { class: "small", strong { {tx::NONE_MATCH} } }
                                } else {
                                    p { class: "small",
                                        strong { {counted(shown, &QUESTION)} }
                                        span { class: "muted", " · {tx::POOL_OF} " {counted(available, &QUESTION)} }
                                    }
                                    button { class: "btn btn-primary", onclick: start_practice,
                                        if mode == Mode::Tutor { {tx::START_TUTOR} } else { {tx::START_TIMED} }
                                    }
                                }
                            }
                        }
                    }
                    p { class: "note bank-scope-note",
                        span { aria_hidden: "true", "ⓘ " }
                        "{tx::SCOPE_NOW} "
                        if latin { bdi { lang: "en", "{title}" } } else { "{title}" }
                        " · " {counted(available, &QUESTION)}
                    }
                }
            }
            if has_history {
                div { class: "tab-aside tab-sticky",
                    History { set: set.clone() }
                }
            }
        }
    }
}

/// A lecture's topic chips, in book order: each picked or not (UX-27).
#[component]
fn TopicChips(topics: Vec<(String, String)>, picked: BTreeSet<(String, String)>) -> Element {
    rsx! {
        div { class: "chips",
            for (lecture, topic) in topics {
                Chip {
                    key: "{lecture}/{topic}",
                    on: picked.contains(&(lecture.clone(), topic.clone())),
                    onclick: {
                        let key = (lecture.clone(), topic.clone());
                        move |_| {
                            let mut f = FILTER.write();
                            if !f.topics.remove(&key) {
                                f.topics.insert(key.clone());
                            }
                        }
                    },
                    bdi { {topic_title(&lecture, &topic)} }
                }
            }
        }
    }
}

#[component]
fn Chip(
    on: bool,
    onclick: EventHandler<MouseEvent>,
    /// The full text when the label is shortened (long press or hover).
    #[props(default)]
    title: String,
    children: Element,
) -> Element {
    rsx! {
        button {
            class: "chip toggle",
            title,
            "aria-pressed": if on { "true" } else { "false" },
            onclick: move |e| onclick.call(e),
            {children}
        }
    }
}

/// One of a paper's sizes: a radio, since exactly one is picked (UX-42).
#[component]
fn Count(on: bool, onclick: EventHandler<MouseEvent>, children: Element) -> Element {
    rsx! {
        button {
            class: "chip toggle",
            role: "radio",
            "aria-checked": if on { "true" } else { "false" },
            onclick: move |e| onclick.call(e),
            {children}
        }
    }
}

#[component]
fn History(set: Set) -> Element {
    let ui = use_context::<crate::Ui>();
    // Each set keeps its own past papers.
    let papers: Vec<exam::Outcome> = HISTORY.read().papers.iter().filter(|o| o.set == set).cloned().collect();
    if papers.is_empty() {
        return rsx! {};
    }
    rsx! {
        crate::ui::Card {
            h2 { {tx::HISTORY} }
            ol { class: "history", reversed: true,
                // A paper opens to its score per lecture; each lecture opens its page.
                for (i, o) in papers.iter().enumerate().rev() {
                    li { key: "{i}",
                        details { class: "history-paper",
                            summary {
                                span { class: "chip", if o.mode == Mode::Mock { {tx::MODE_MOCK} } else { {tx::MODE_TIMED} } }
                                bdi { class: "muted small", {date(crate::store::zone().local_ms(o.at_ms))} }
                                span { class: "grow" }
                                bdi { class: "score", "{o.total.right}/{o.total.total}" }
                                bdi { class: "pct", "{o.total.percent()}%" }
                            }
                            ul { class: "tap-list",
                                for (l, s) in o.by_lecture.iter() {
                                    li { key: "{l}",
                                        button {
                                            class: "tap tap-row",
                                            title: tx::OPEN_LECTURE,
                                            onclick: { let l = l.clone(); move |_| crate::lecture::open(ui, &l) },
                                            bdi { class: "tap-row-main", "{crate::content::Library::get().crumb(l)}" }
                                            bdi { class: "score", "{s.right}/{s.total}" }
                                            span { class: "chev", aria_hidden: "true" }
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

/// A paper he left part-way (✕), timed or tutor: go back to it, or end it
/// as it is. Only a timed paper has a clock to tell.
#[component]
fn Paused() -> Element {
    let Some(p) = PAUSED.read().clone() else {
        return rsx! {};
    };
    let n = p.questions.len();
    let timed = p.mode.timed();
    let answered = p.answers.iter().filter(|a| a.chosen.is_some()).count();
    let left = exam::remaining_ms(n, p.started_ms, now_ms());
    rsx! {
        crate::ui::Card { class: "paused",
            div { class: "paused-head",
                h2 { {tx::PAUSED_TITLE} }
                span { class: "chip", "data-tone": "accent", {tx::kind(p.block, timed)} }
            }
            p { class: "muted small",
                "{tx::PAUSED_BODY} " bdi { "{answered}/{n}" }
                if timed && left > 0 {
                    " {tx::PAUSED_LEFT} " {counted(minutes(left), &MINUTE)}
                } else if timed {
                    " · {tx::PAUSED_OVER}"
                }
            }
            div { class: "start-row",
                button { class: "btn btn-primary", onclick: move |_| resume(), {tx::RESUME} }
                button { class: "btn btn-secondary", onclick: move |_| submit_paused(),
                    if timed { {tx::SUBMIT_NOW} } else { {tx::END} }
                }
            }
        }
    }
}

#[cfg(test)]
mod block_tests;
