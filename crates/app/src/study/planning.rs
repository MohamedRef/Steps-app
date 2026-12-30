//! Session selection decisions shared by the study setup and start requests.
//! Keep composition and item filtering separate from Dioxus rendering.

use std::collections::{HashMap, HashSet};

use steps_core::content::{Item, Lecture, Status};
use steps_core::session::{Inputs, Planned, compose};

use super::{PLAYABLE, StudyStoreHandle, find, now_ms};

pub(super) fn plan(
    store: &StudyStoreHandle,
    lectures: &[&Lecture],
    topics: &HashSet<String>,
    minutes: u32,
) -> Vec<Planned> {
    let now = now_ms();
    let s = store.0.borrow();
    let all = lectures.iter().flat_map(|l| l.items.iter());
    let seen: HashSet<String> = all.clone().filter(|i| !s.is_new(&i.id)).map(|i| i.id.clone()).collect();
    let hidden: HashSet<String> = all.filter(|i| s.is_hidden(&i.id)).map(|i| i.id.clone()).collect();
    // A running catch-up plan (catchup.rs) cuts today's reviews to its
    // share and may pause new items.
    let due = playable_due(lectures, topics, &hidden, s.due(now));
    let (due, max_new) = match dioxus::prelude::try_consume_context::<crate::store::Review>() {
        Some(r) => {
            let b = r.backend.borrow();
            let today = b.study_day(now);
            (
                crate::catchup::share_of(today, b.answers_today(now), due),
                crate::catchup::new_left(today, crate::plan::new_left_today(&*s, now)),
            )
        }
        None => (due, crate::plan::new_left_today(&*s, now)),
    };
    compose(&Inputs {
        lectures,
        topics,
        kinds: PLAYABLE,
        due: &due,
        seen: &seen,
        hidden: &hidden,
        max_new,
        budget_secs: minutes * 60,
        pages: s.pages_read(),
    })
}

/// The due items (most overdue first) this session can play: in the picked
/// lectures and topics, a kind the player shows, not hidden, and one of each
/// `same_as` group. A catch-up share is cut from these, so it is never spent
/// on a case, another lecture's review or a twin the session won't show.
pub(super) fn playable_due(
    lectures: &[&Lecture],
    topics: &HashSet<String>,
    hidden: &HashSet<String>,
    due: Vec<String>,
) -> Vec<String> {
    let here: HashMap<&str, (&Lecture, &Item)> =
        lectures.iter().flat_map(|l| l.items.iter().map(move |i| (i.id.as_str(), (*l, i)))).collect();
    let mut groups = HashSet::new();
    due.into_iter()
        .filter(|id| {
            let Some((l, i)) = here.get(id.as_str()) else { return false };
            let topic = i.topic.as_ref().map_or_else(|| l.lecture.clone(), |t| format!("{}/{t}", l.lecture));
            PLAYABLE.contains(&i.body.kind())
                && i.status != Status::Rejected
                && !hidden.contains(&i.id)
                && (topics.is_empty() || topics.contains(&topic))
                && groups.insert(i.same_as.as_deref().unwrap_or(&i.id).to_owned())
        })
        .collect()
}

/// A session on exactly the given items, in order, skipping duplicates and
/// anything this player can't show or the learner hid. Items linked by
/// `same_as` share one schedule, so only the first of each group plays
/// (Today's due list names every member, one per lecture).
pub(super) fn plan_items(store: &StudyStoreHandle, ids: &[String]) -> Vec<Planned> {
    let s = store.0.borrow();
    let mut seen = HashSet::new();
    ids.iter()
        .filter_map(|id| find(id))
        .filter(|(_, i)| PLAYABLE.contains(&i.body.kind()) && !s.is_hidden(&i.id))
        .filter(|(_, i)| seen.insert(i.same_as.as_deref().unwrap_or(&i.id)))
        .map(|(l, i)| Planned {
            item_id: i.id.clone(),
            lecture: l.lecture.clone(),
            topic: i.topic.as_ref().map_or_else(|| l.lecture.clone(), |t| format!("{}/{t}", l.lecture)),
            est_secs: steps_core::session::estimate_secs(&i.body),
            fresh: s.is_new(&i.id),
        })
        .collect()
}
