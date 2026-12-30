use super::*;
use crate::content::Lecture;
use crate::review::{Grade, Origin};
use crate::stats::Clock;

const DAY_MS: i64 = 86_400_000;
const NOW: i64 = 20_000 * DAY_MS + 12 * 3_600_000;

fn lecture(id: &str, items: &[(&str, &[&str])]) -> Lecture {
    let mut yaml = format!(
        "schema: steps.content/v1\nlecture: {id}\ntitle: T\nbook: {{ chapter: 1, pages: [1, 2] }}\ntopics:\n  - {{ id: a, title: Topic A }}\nitems:\n"
    );
    for (n, tags) in items {
        yaml.push_str(&format!(
            "  - id: {id}.{n}\n    kind: card\n    topic: a\n    front: F\n    back: B\n    src: {{ page: 1 }}\n    status: unverified\n    tags: [{}]\n",
            tags.join(", ")
        ));
    }
    serde_yaml_ng::from_str(&yaml).unwrap()
}

fn ev(id: &str, grade: Grade, days_ago: i64) -> ReviewEvent {
    ReviewEvent {
        item_id: id.into(),
        grade,
        origin: Origin::Review,
        at_ms: NOW - days_ago * DAY_MS,
        took_ms: 5000,
        confidence: None,
        reason: None,
    }
}

fn settings(today: Day) -> PlanSettings {
    PlanSettings { exam: Some(today.plus(9)), ..PlanSettings::default() }
}

#[test]
fn every_course_from_21_days_before_the_exam() {
    let today = Day(20_000);
    let got = courses(&settings(today), today, ["res", "hem", "res"]);
    let ids: Vec<&str> = got.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(ids, ["res", "hem"], "in the order given, each once");
    assert_eq!(got[0].days_left, 9);
    assert!(covers(&got, "res.L01.012"));
    assert!(!covers(&got, "rheum.L01"));
    let at = |n: i32| PlanSettings { exam: Some(today.plus(n)), ..PlanSettings::default() };
    assert!(courses(&at(22), today, ["res"]).is_empty());
    assert_eq!(courses(&at(21), today, ["res"]).len(), 1);
    assert_eq!(courses(&at(0), today, ["res"])[0].days_left, 0);
    assert!(courses(&at(-1), today, ["res"]).is_empty());
    assert!(courses(&PlanSettings::default(), today, ["res"]).is_empty());
}

#[test]
fn session_takes_every_courses_mistakes_then_weak_then_high_yield() {
    let today = Day(20_000);
    let lectures = vec![
        lecture("hem.L01", &[("001", &[]), ("002", &["high-yield"]), ("003", &[])]),
        lecture("res.L01", &[("001", &[]), ("002", &[]), ("003", &["high-yield"]), ("004", &["high-yield"])]),
        lecture("rheum.L01", &[("001", &["high-yield"])]),
    ];
    let events = [
        ev("res.L01.001", Grade::Again, 2), // a mistake, still weak
        ev("res.L01.002", Grade::Good, 3),
        ev("res.L01.002", Grade::Again, 1), // weak (last answer a miss), and a mistake
        ev("res.L01.004", Grade::Good, 1),  // high-yield, seen
        ev("hem.L01.003", Grade::Again, 1),
        ev("rheum.L01.001", Grade::Again, 1), // not a course asked for
    ];
    let marks = BTreeMap::new();
    let clock = Clock { now_ms: NOW, zone: crate::zone::Zone::fixed(0), rollover_hour: 4 };
    let stats = stats::lecture_stats(&lectures, &events, &marks, clock);
    let mistakes = stats::mistakes(&lectures, &events, &marks, NOW);
    let weak: BTreeSet<String> =
        ["res.L01.001", "res.L01.002", "hem.L01.003", "rheum.L01.001"].map(String::from).into();
    let input = Input {
        lectures: &lectures,
        stats: &stats,
        events: &events,
        marks: &marks,
        mistakes: &mistakes,
        weak: &weak,
        playable: &|_| true,
        clock,
    };
    let review = courses(&settings(today), today, ["res", "hem"]);
    let (ids, counts) = session(&review, input, SESSION_ITEMS);
    assert_eq!(
        ids,
        [
            // Every course's mistakes first (one exam day): equal misses,
            // newest first, then book order…
            "hem.L01.003",
            "res.L01.002",
            "res.L01.001",
            // …then high-yield, seen first (too few answers yet for a weakest topic).
            "res.L01.004",
            "hem.L01.002",
            "res.L01.003",
        ]
    );
    assert_eq!(counts, Counts { mistakes: 3, weak: 0, high_yield: 3, done_today: 0 });
    // A limit cuts the tail and the counts follow.
    let (short, counts) = session(&review, input, 2);
    assert_eq!(short, ["hem.L01.003", "res.L01.002"]);
    assert_eq!(counts, Counts { mistakes: 2, weak: 0, high_yield: 0, done_today: 0 });
    // A rejected high-yield item is left out.
    let marks = BTreeMap::from([("res.L01.003".to_string(), Status::Rejected)]);
    let (ids, _) = session(&review, Input { marks: &marks, ..input }, SESSION_ITEMS);
    assert!(!ids.contains(&"res.L01.003".to_string()));
    // So is one the player can't show.
    let (ids, _) = session(&review, Input { playable: &|id| id != "hem.L01.002", ..input }, SESSION_ITEMS);
    assert_eq!(ids.last().map(String::as_str), Some("res.L01.003"));
    assert!(!ids.contains(&"hem.L01.002".to_string()));
}

/// The session's input over `lectures` and `events`, every item weak that
/// was last missed, at [`NOW`].
fn run(lectures: &[Lecture], events: &[ReviewEvent], review: &[Course]) -> (Vec<String>, Counts) {
    let marks = BTreeMap::new();
    let clock = Clock { now_ms: NOW, zone: crate::zone::Zone::fixed(0), rollover_hour: 4 };
    let stats = stats::lecture_stats(lectures, events, &marks, clock);
    let mistakes = stats::mistakes(lectures, events, &marks, NOW);
    let mut weak = BTreeSet::new();
    for e in events {
        if e.grade == Grade::Again {
            weak.insert(e.item_id.clone());
        } else {
            weak.remove(&e.item_id);
        }
    }
    let input = Input {
        lectures,
        stats: &stats,
        events,
        marks: &marks,
        mistakes: &mistakes,
        weak: &weak,
        playable: &|_| true,
        clock,
    };
    session(review, input, SESSION_ITEMS)
}

#[test]
fn items_answered_today_wait_so_a_second_tap_brings_the_next() {
    let today = Day(20_000);
    let lectures =
        vec![lecture("res.L01", &[("001", &["high-yield"]), ("002", &["high-yield"]), ("003", &[])])];
    let review = courses(&settings(today), today, ["res"]);
    let before = [ev("res.L01.001", Grade::Good, 3), ev("res.L01.003", Grade::Again, 2)];
    let (ids, _) = run(&lectures, &before, &review);
    assert_eq!(ids, ["res.L01.003", "res.L01.001", "res.L01.002"]);
    // He does that session today: the next tap brings nothing he just
    // answered (they come back tomorrow), and says why it is empty.
    let mut after = before.to_vec();
    for id in &ids {
        after.push(ev(id, Grade::Good, 0));
    }
    let (ids, counts) = run(&lectures, &after, &review);
    assert!(ids.is_empty(), "{ids:?}");
    assert_eq!(counts.done_today, 3);
    // Tomorrow they are back.
    let tomorrow: Vec<ReviewEvent> =
        after.iter().map(|e| ReviewEvent { at_ms: e.at_ms - DAY_MS, ..e.clone() }).collect();
    assert_eq!(run(&lectures, &tomorrow, &review).0.len(), 3);
}

#[test]
fn same_as_twins_come_once_and_share_what_was_seen() {
    let today = Day(20_000);
    let mut lectures = vec![
        lecture("res.L01", &[("001", &["high-yield"]), ("002", &["high-yield"])]),
        lecture("res.L02", &[("001", &["high-yield"])]),
    ];
    lectures[1].items[0].same_as = Some("res.L01.001".into());
    let review = courses(&settings(today), today, ["res"]);
    // Nothing answered: one of the pair, then the other item.
    let (ids, _) = run(&lectures, &[], &review);
    assert_eq!(ids, ["res.L01.001", "res.L01.002"]);
    // The twin answered (an answer to either counts for both): the pair is
    // seen, so it comes before the unseen item, once.
    let (ids, _) = run(&lectures, &[ev("res.L02.001", Grade::Good, 2)], &review);
    assert_eq!(ids, ["res.L01.001", "res.L01.002"]);
    // Answered today under the twin's id: the pair waits for tomorrow.
    let (ids, counts) = run(&lectures, &[ev("res.L02.001", Grade::Good, 0)], &review);
    assert_eq!(ids, ["res.L01.002"]);
    assert_eq!(counts.done_today, 1);
}

#[test]
fn every_courses_mistakes_come_before_any_high_yield() {
    let today = Day(20_000);
    let lectures = vec![
        lecture("hem.L01", &[("001", &["high-yield"]), ("002", &["high-yield"]), ("003", &[])]),
        lecture("res.L01", &[("001", &[]), ("002", &["high-yield"])]),
    ];
    let events = [ev("hem.L01.003", Grade::Again, 2), ev("res.L01.001", Grade::Again, 1)];
    // One exam day: First Aid order (hem first) must not let hem's long
    // high-yield list crowd out res's mistakes.
    let review = courses(&settings(today), today, ["hem", "res"]);
    let (ids, counts) = run(&lectures, &events, &review);
    assert_eq!(ids, ["res.L01.001", "hem.L01.003", "hem.L01.001", "hem.L01.002", "res.L01.002"]);
    assert_eq!(counts.mistakes, 2);
}
