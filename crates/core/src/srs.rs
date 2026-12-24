//! FSRS-6 scheduling, with each item's state derived from the review log.
//! Every device replays the same events in HLC order and gets the same
//! state, so reviews on the phone and the tablet never conflict.
// adapted from batna-app main: crates/core/src/srs.rs

use std::collections::{BTreeMap, HashMap, HashSet};

use fsrs::{FSRS, FSRSItem, FSRSReview, MemoryState};
use serde::{Deserialize, Serialize};

pub use study_review::same_as::Twins;

use crate::zone::Zone;

use crate::review::{Grade, LoggedReview, ReviewEvent};

const DAY_MS: i64 = 86_400_000;
pub use study_review::MIN_REVIEWS_TO_OPTIMIZE;
/// Personal parameters are refitted at most once a week.
pub const REFIT_EVERY_MS: i64 = 7 * DAY_MS;
/// Reviews before 4 am still count for the day before, like Anki.
pub const ROLLOVER_HOUR: u8 = 4;

/// Where Mohamed's day starts, so "due today" matches his evening, not UTC.
/// Each moment uses the offset in force then (`zone::Zone`), so a change to
/// or from summer time never moves past answers to another day (#40).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DayClock {
    pub zone: Zone,
    /// Answers after midnight but before this hour still count for yesterday.
    pub rollover_hour: u8,
}

impl Default for DayClock {
    fn default() -> Self {
        Self::local(120)
    }
}

impl DayClock {
    /// A fixed offset, in minutes east of UTC.
    pub fn local(utc_offset_minutes: i32) -> Self {
        Self::zoned(Zone::fixed(utc_offset_minutes))
    }

    pub fn zoned(zone: Zone) -> Self {
        Self { zone, rollover_hour: ROLLOVER_HOUR }
    }

    /// The study day number for a timestamp.
    pub fn day(&self, at_ms: i64) -> i64 {
        self.zone.day_from(at_ms, self.rollover_hour)
    }

    /// UTC ms at which study day `day` starts.
    pub fn day_start_ms(&self, day: i64) -> i64 {
        self.zone.day_start_from(day, self.rollover_hour)
    }
}

/// Desired retention: how likely he should be to recall an item when it
/// comes due. Higher means more reviews.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Retention {
    #[serde(rename = "85")]
    R85,
    #[default]
    #[serde(rename = "90")]
    R90,
    #[serde(rename = "95")]
    R95,
}

impl Retention {
    pub const ALL: [Retention; 3] = [Self::R85, Self::R90, Self::R95];

    pub fn as_f32(self) -> f32 {
        match self {
            Self::R85 => 0.85,
            Self::R90 => 0.90,
            Self::R95 => 0.95,
        }
    }

    pub fn percent(self) -> u32 {
        (self.as_f32() * 100.0).round() as u32
    }
}

/// FSRS parameters fitted on his own review log ([`Scheduler::optimize`]).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FsrsParams {
    pub weights: Vec<f32>,
    /// Training items (reviews after an item's first) they were fitted on.
    pub reviews: u32,
    pub trained_at_ms: i64,
}

/// Review settings; synced last-writer-wins as one row.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ReviewSettings {
    pub retention: Retention,
    /// New items a day, across all lectures.
    pub new_per_day: u32,
    pub fsrs: Option<FsrsParams>,
}

pub const NEW_PER_DAY_CHOICES: [u32; 4] = [15, 30, 45, 60];

impl Default for ReviewSettings {
    fn default() -> Self {
        Self { retention: Retention::default(), new_per_day: 30, fsrs: None }
    }
}

impl ReviewSettings {
    /// A refit is due: never fitted, or the last fit is a week old.
    pub fn refit_due(&self, now_ms: i64) -> bool {
        self.fsrs.as_ref().is_none_or(|p| now_ms - p.trained_at_ms >= REFIT_EVERY_MS)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Memory {
    pub stability: f32,
    pub difficulty: f32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CardState {
    pub item_id: String,
    pub memory: Option<Memory>,
    pub first_review_ms: Option<i64>,
    pub last_review_ms: Option<i64>,
    /// `None` for a new item.
    pub due_ms: Option<i64>,
    pub reps: u32,
    pub lapses: u32,
}

impl CardState {
    pub fn new(item_id: impl Into<String>) -> Self {
        Self { item_id: item_id.into(), ..Self::default() }
    }

    pub fn is_new(&self) -> bool {
        self.reps == 0
    }
}

pub struct Scheduler {
    fsrs: FSRS,
    decay: f32,
    pub desired_retention: f32,
    pub day: DayClock,
    pub max_interval_days: f32,
    /// Items linked by `same_as` (docs/CONTENT.md § Duplicates): each group
    /// is replayed as one item and every member gets its state.
    pub twins: Twins,
}

impl Default for Scheduler {
    fn default() -> Self {
        Self::new(&fsrs::DEFAULT_PARAMETERS, 0.9, DayClock::default()).expect("default parameters are valid")
    }
}

impl Scheduler {
    pub fn new(parameters: &[f32], desired_retention: f32, day: DayClock) -> Result<Self, fsrs::FSRSError> {
        let fsrs = FSRS::new(parameters)?;
        let decay = parameters.get(20).copied().unwrap_or(fsrs::DEFAULT_PARAMETERS[20]);
        Ok(Self { fsrs, decay, desired_retention, day, max_interval_days: 3650.0, twins: Twins::default() })
    }

    /// His scheduler: personal parameters when he has valid ones (else the
    /// FSRS defaults), his desired retention, and his day.
    /// `zone`: his time zone (or a fixed offset in minutes east of UTC).
    pub fn from_settings(settings: &ReviewSettings, zone: impl Into<Zone>) -> Self {
        let day = DayClock::zoned(zone.into());
        let retention = settings.retention.as_f32();
        // Only a full FSRS-6 set: FSRS fills shorter ones with FSRS-5 values,
        // and then the decay used for retrievability wouldn't match the intervals.
        if let Some(params) = &settings.fsrs
            && params.weights.len() == fsrs::DEFAULT_PARAMETERS.len()
            && params.weights.iter().all(|w| w.is_finite())
            && let Ok(s) = Self::new(&params.weights, retention, day)
        {
            return s;
        }
        Self::new(&fsrs::DEFAULT_PARAMETERS, retention, day).expect("default parameters are valid")
    }

    fn elapsed_days(&self, state: &CardState, at_ms: i64) -> u32 {
        state.last_review_ms.map_or(0, |last| (self.day.day(at_ms) - self.day.day(last)).max(0) as u32)
    }

    fn next_states(&self, state: &CardState, at_ms: i64) -> fsrs::NextStates {
        let memory = state.memory.map(|m| MemoryState { stability: m.stability, difficulty: m.difficulty });
        self.fsrs
            .next_states(memory, self.desired_retention, self.elapsed_days(state, at_ms))
            .expect("FSRS states stay finite for valid parameters")
    }

    /// Applies one answer.
    pub fn apply(&self, state: &CardState, grade: Grade, at_ms: i64) -> CardState {
        let next = self.next_states(state, at_ms);
        let chosen = match grade {
            Grade::Again => next.again,
            Grade::Hard => next.hard,
            Grade::Good => next.good,
            Grade::Easy => next.easy,
        };
        let interval = chosen.interval.min(self.max_interval_days);
        CardState {
            item_id: state.item_id.clone(),
            memory: Some(Memory { stability: chosen.memory.stability, difficulty: chosen.memory.difficulty }),
            first_review_ms: state.first_review_ms.or(Some(at_ms)),
            last_review_ms: Some(at_ms),
            due_ms: Some(self.due_after(at_ms, interval)),
            reps: state.reps + 1,
            lapses: state.lapses + u32::from(grade == Grade::Again && !state.is_new()),
        }
    }

    /// Under a day: due after the exact interval (at least 10 min).
    /// Otherwise: due at the start of his day `interval` days later.
    fn due_after(&self, at_ms: i64, interval_days: f32) -> i64 {
        match study_review::review_delay(interval_days) {
            study_review::ReviewDelay::Millis(millis) => at_ms + millis,
            study_review::ReviewDelay::StudyDays(days) => self.day.day_start_ms(self.day.day(at_ms) + days),
        }
    }

    /// Whether an answer moves the item's schedule. Study, review, case and
    /// oral answers always do. A question-bank or mock-exam answer is
    /// evidence about an item, and counts only when it says something real:
    ///
    /// - not for a new item (it waits for its first proper study);
    /// - not on a day the item was already answered (same-day repeats say
    ///   little about memory);
    /// - a right answer only once the item is due, so a mock the day after a
    ///   review doesn't inflate its interval. A miss always counts.
    ///
    /// Answers that don't count stay in the log for stats.
    pub fn admits(&self, state: &CardState, event: &ReviewEvent) -> bool {
        if !event.origin.is_evidence() {
            return true;
        }
        if state.is_new() {
            return false;
        }
        if state.last_review_ms.is_some_and(|l| self.day.day(l) == self.day.day(event.at_ms)) {
            return false;
        }
        event.grade == Grade::Again || state.due_ms.is_some_and(|d| d <= event.at_ms)
    }

    /// The same scheduler with these `same_as` groups.
    pub fn with_twins(mut self, twins: Twins) -> Self {
        self.twins = twins;
        self
    }

    /// Replays a whole log in one pass: sorted by HLC, duplicate ids
    /// ignored, each admitted answer applied to its item's running state.
    /// `visit` sees every admitted answer with the state just before it.
    /// Answers to linked items (`same_as`) run under their group's key, so
    /// the map holds the key's state, not each member's (see
    /// [`Scheduler::replay_all`]). The log itself is never rewritten.
    pub fn fold_log<'a>(
        &'a self,
        log: &'a [LoggedReview],
        mut visit: impl FnMut(&'a LoggedReview, &CardState),
    ) -> HashMap<&'a str, CardState> {
        let mut sorted: Vec<&LoggedReview> = log.iter().collect();
        sorted.sort_by(|a, b| a.hlc.cmp(&b.hlc));
        let mut seen = HashSet::with_capacity(log.len());
        let mut states: HashMap<&str, CardState> = HashMap::new();
        for e in sorted.into_iter().filter(|e| seen.insert(e.id.as_str())) {
            let id = self.twins.key(e.event.item_id.as_str());
            let state = states.entry(id).or_insert_with(|| CardState::new(id));
            if self.admits(state, &e.event) {
                visit(e, state);
                *state = self.apply(state, e.event.grade, e.event.at_ms);
            }
        }
        states
    }

    /// Every item's state from the log (items never answered are absent).
    /// Every member of a `same_as` group has its group's state, under its own id.
    pub fn replay_all(&self, log: &[LoggedReview]) -> BTreeMap<String, CardState> {
        let mut states: BTreeMap<String, CardState> =
            self.fold_log(log, |_, _| {}).into_iter().map(|(id, s)| (id.to_string(), s)).collect();
        for (key, _) in self.twins.groups() {
            self.share(&mut states, key);
        }
        states
    }

    /// Copies the state of `key`'s group to every other member of it.
    fn share(&self, states: &mut BTreeMap<String, CardState>, key: &str) {
        let Some(shared) = states.get(key).cloned() else { return };
        for member in self.twins.members(key).iter().filter(|m| m.as_str() != key) {
            states.insert(member.clone(), CardState { item_id: member.clone(), ..shared.clone() });
        }
    }

    /// Each `same_as` group once: the first member `states` yields stands
    /// for the group, the other members are left out.
    fn once_per_group<'a>(&self, states: impl IntoIterator<Item = &'a CardState>) -> Vec<&'a CardState> {
        self.twins.first_per_group(states, |s| s.item_id.as_str())
    }

    /// The interval in days each grade (Again, Hard, Good, Easy) would give now.
    pub fn intervals(&self, state: &CardState, at_ms: i64) -> [f32; 4] {
        let n = self.next_states(state, at_ms);
        [n.again, n.hard, n.good, n.easy].map(|s| s.interval.min(self.max_interval_days))
    }

    /// Probability of recall now, `None` for new items.
    pub fn retrievability(&self, state: &CardState, at_ms: i64) -> Option<f32> {
        let m = state.memory?;
        let last = state.last_review_ms?;
        let days = (at_ms - last).max(0) as f32 / DAY_MS as f32;
        Some(fsrs::current_retrievability(
            MemoryState { stability: m.stability, difficulty: m.difficulty },
            days,
            self.decay,
        ))
    }

    /// Items due now, most forgotten first. New items are not included.
    pub fn due<'a>(&self, states: impl IntoIterator<Item = &'a CardState>, at_ms: i64) -> Vec<&'a CardState> {
        let mut due: Vec<(&CardState, f32)> = states
            .into_iter()
            .filter(|s| s.due_ms.is_some_and(|d| d <= at_ms))
            .map(|s| (s, self.retrievability(s, at_ms).unwrap_or(0.0)))
            .collect();
        due.sort_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.0.item_id.cmp(&b.0.item_id)));
        due.into_iter().map(|(s, _)| s).collect()
    }

    /// Items that started (were first answered) on today's study day; a
    /// `same_as` group counts once.
    pub fn started_today<'a>(&self, states: impl IntoIterator<Item = &'a CardState>, at_ms: i64) -> usize {
        let today = self.day.day(at_ms);
        self.once_per_group(states)
            .into_iter()
            .filter(|s| s.first_review_ms.is_some_and(|f| self.day.day(f) == today))
            .count()
    }

    /// How many items fall due on each of the next `days` study days
    /// (index 0 = today, overdue included). A `same_as` group counts once.
    pub fn forecast<'a>(
        &self,
        states: impl IntoIterator<Item = &'a CardState>,
        at_ms: i64,
        days: usize,
    ) -> Vec<u32> {
        let today = self.day.day(at_ms);
        let mut out = vec![0; days];
        for due in self.once_per_group(states).into_iter().filter_map(|s| s.due_ms) {
            let d = (self.day.day(due) - today).max(0) as usize;
            if d < days {
                out[d] += 1;
            }
        }
        out
    }

    /// FSRS training items from the log: every admitted answer after an
    /// item's first that came on a later study day, with the history
    /// before it.
    pub fn training_items(&self, log: &[LoggedReview]) -> Vec<FSRSItem> {
        let mut by_item: BTreeMap<&str, Vec<&ReviewEvent>> = BTreeMap::new();
        self.fold_log(log, |e, _| {
            by_item.entry(self.twins.key(e.event.item_id.as_str())).or_default().push(&e.event)
        });
        let mut items = Vec::new();
        for evs in by_item.values() {
            let reviews = evs.iter().map(|e| (self.day.day(e.at_ms), e.grade.rating()));
            items.extend(
                study_review::training_prefixes(reviews, |rating, delta_t| FSRSReview { rating, delta_t })
                    .map(|reviews| FSRSItem { reviews }),
            );
        }
        items
    }

    /// Personal parameters from his own history, once there is enough of it.
    pub fn optimize(&self, log: &[LoggedReview], now_ms: i64) -> Option<FsrsParams> {
        let items = self.training_items(log);
        if items.len() < MIN_REVIEWS_TO_OPTIMIZE {
            return None;
        }
        let reviews = items.len() as u32;
        let weights =
            fsrs::compute_parameters(fsrs::ComputeParametersInput { train_set: items, ..Default::default() })
                .ok()?;
        // Keep only parameters FSRS itself accepts.
        FSRS::new(&weights).ok()?;
        Some(FsrsParams { weights, reviews, trained_at_ms: now_ms })
    }
}

/// How many new items may still start today.
pub fn new_left_today(settings: &ReviewSettings, started_today: usize) -> usize {
    (settings.new_per_day as usize).saturating_sub(started_today)
}

#[cfg(test)]
mod tests;
