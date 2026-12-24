use super::*;
use crate::content::{Item, Source};

fn mcq(id: &str, topic: &str, tags: &[&str], options: &[&str], answer: usize) -> Item {
    Item {
        same_as: None,
        id: id.into(),
        body: Body::Mcq {
            stem: format!("stem {id}"),
            options: options.iter().map(|s| s.to_string()).collect(),
            answer,
            why: options.iter().map(|_| "because".to_string()).collect(),
            explanation: Vec::new(),
            objective: None,
        },
        topic: Some(topic.into()),
        src: Source { book: None, page: 1, quote: None },
        status: Status::Unverified,
        update: None,
        tags: tags.iter().map(|s| s.to_string()).collect(),
    }
}

fn lecture(id: &str, items: Vec<Item>) -> Lecture {
    Lecture {
        schema: crate::content::SCHEMA.into(),
        lecture: id.into(),
        title: id.into(),
        author: None,
        book: crate::content::BookRef { chapter: 1, pages: [1, 99] },
        topics: vec![],
        items,
    }
}

const ABCD: &[&str] = &["Class A", "Class B", "Class C", "Cannot be scored"];

fn library() -> Vec<Lecture> {
    let mut l01: Vec<Item> = (0..30)
        .map(|i| {
            let topic = if i % 3 == 0 { "shock" } else { "pericardium" };
            let tags: &[&str] = if i % 5 == 0 { &["high-yield"] } else { &[] };
            mcq(&format!("cvs.L04.{i:03}"), topic, tags, ABCD, 1)
        })
        .collect();
    l01.push(Item {
        body: Body::Card { front: "f".into(), back: "b".into() },
        ..mcq("cvs.L04.900", "pericardium", &[], ABCD, 0)
    });
    l01.push(Item { status: Status::Rejected, ..mcq("cvs.L04.901", "pericardium", &[], ABCD, 0) });
    let l09 = (0..10).map(|i| mcq(&format!("cvs.L09.{i:03}"), "ie", &[], ABCD, 2)).collect();
    vec![lecture("cvs.L04", l01), lecture("cvs.L09", l09)]
}

#[test]
fn pool_skips_other_kinds_and_rejected_items() {
    let lib = library();
    let pool = mcqs(&lib);
    assert_eq!(pool.len(), 40);
    assert!(pool.iter().all(|q| q.id != "cvs.L04.900" && q.id != "cvs.L04.901"));
}

#[test]
fn filters_combine() {
    let lib = library();
    let pool = mcqs(&lib);
    let history = History::default();
    let mut f = Filter::default();
    assert_eq!(f.select(&pool, &history).len(), 40);
    f.lectures.insert("cvs.L09".into());
    assert_eq!(f.select(&pool, &history).len(), 10);
    f.lectures.clear();
    f.topics.insert(("cvs.L04".into(), "shock".into()));
    assert_eq!(f.select(&pool, &history).len(), 10);
    f.tags.insert("high-yield".into());
    // i % 3 == 0 and i % 5 == 0: 0, 15.
    assert_eq!(f.select(&pool, &history).len(), 2);
}

#[test]
fn the_vq_bank_is_a_set_of_its_own() {
    let mut lib = library();
    lib[1].items.push(mcq("cvs.L09.vq0001", "ie", &["vq"], ABCD, 0));
    lib[1].items.push(mcq("cvs.L09.vq0002", "ie", &["vq", "high-yield"], ABCD, 0));
    let pool = mcqs(&lib);
    let history = History::default();
    let steps = Filter::default();
    assert_eq!(steps.select(&pool, &history).len(), 40, "Steps' own, without the VQ questions");
    let vq = Filter { set: Set::Vq, ..Filter::default() };
    let ids: Vec<&str> = vq.select(&pool, &history).iter().map(|q| q.id).collect();
    assert_eq!(ids, ["cvs.L09.vq0001", "cvs.L09.vq0002"]);
    // The other filters narrow inside the set.
    let f = Filter { tags: ["high-yield".to_string()].into(), ..vq.clone() };
    assert_eq!(f.select(&pool, &history).len(), 1);
    assert!(!vq.narrowed() && !steps.narrowed() && f.narrowed());
    // A paper of VQ questions alone is the VQ bank's; any other is Steps'.
    let paper = practice(&vq.select(&pool, &history), 2, 7);
    assert_eq!(score(&paper, &[], Mode::Tutor, 0, 0).set, Set::Vq);
    let mixed = practice(&pool, 42, 7);
    assert_eq!(score(&mixed, &[], Mode::Tutor, 0, 0).set, Set::Steps);
    // His own questions filed under MH join the MH bank; another category is its own.
    assert_eq!(Set::of_tags(&["mine".into(), "mine:mh".into()]), Set::Vq);
    assert_eq!(Set::of_tags(&["mine".into(), "mine:Pathoma".into()]), Set::Own("Pathoma".into()));
    // A filter saved before sets existed reads as Steps'.
    let old: Filter = serde_json::from_str(r#"{"lectures":[],"topics":[],"tags":[],"only":"all"}"#).unwrap();
    assert_eq!(old, Filter::default());
}

#[test]
fn wrong_or_unseen_drops_only_last_right() {
    let lib = library();
    let pool = mcqs(&lib);
    let mut history = History::default();
    history.last.insert("cvs.L09.000".into(), true);
    history.last.insert("cvs.L09.001".into(), false);
    let f =
        Filter { lectures: ["cvs.L09".to_string()].into(), only: Only::WrongOrUnseen, ..Filter::default() };
    let ids: Vec<&str> = f.select(&pool, &history).iter().map(|q| q.id).collect();
    assert_eq!(ids.len(), 9);
    assert!(!ids.contains(&"cvs.L09.000"));
    assert!(ids.contains(&"cvs.L09.001"));
}

#[test]
fn marked_keeps_only_marked_questions_right_or_wrong() {
    let lib = library();
    let pool = mcqs(&lib);
    let mut history = History::default();
    // Right last time, but marked: a mark is his, whatever the result.
    history.last.insert("cvs.L09.003".into(), true);
    assert!(history.mark("cvs.L09.003", true));
    assert!(history.mark("cvs.L04.007", true));
    assert!(!history.mark("cvs.L04.007", true), "marking twice changes nothing");
    let f = Filter { only: Only::Marked, ..Filter::default() };
    let ids: Vec<&str> = f.select(&pool, &history).iter().map(|q| q.id).collect();
    assert_eq!(ids, ["cvs.L04.007", "cvs.L09.003"]);
    // The other filters still narrow it.
    let f = Filter { lectures: ["cvs.L09".to_string()].into(), ..f };
    assert_eq!(f.select(&pool, &history).len(), 1);
    // Unmarked: gone from the list.
    assert!(history.mark("cvs.L09.003", false));
    assert!(f.select(&pool, &history).is_empty());
    // A saved setup names it as the bank's other filter does.
    assert_eq!(serde_json::to_string(&Only::Marked).unwrap(), r#""marked""#);
}

#[test]
fn a_new_paper_shows_the_marks_already_made() {
    let mut history = History::default();
    history.mark("2", true);
    let qs = [q("1", "cvs.L04", "cp", 1), q("2", "cvs.L04", "cp", 1)];
    let mut answers = vec![Answer::default(); 2];
    history.marks_on(&qs, &mut answers);
    assert_eq!(answers.iter().map(|a| a.flagged).collect::<Vec<_>>(), [false, true]);
}

#[test]
fn practice_is_seeded_and_capped() {
    let lib = library();
    let pool = mcqs(&lib);
    let a = practice(&pool, 12, 7);
    assert_eq!(a.len(), 12);
    assert_eq!(a, practice(&pool, 12, 7));
    assert_ne!(a, practice(&pool, 12, 8));
    let ids: BTreeSet<&str> = a.iter().map(|q| q.id.as_str()).collect();
    assert_eq!(ids.len(), 12);
    assert_eq!(practice(&pool, 500, 1).len(), 40);
}

#[test]
fn mock_spreads_by_lecture_and_topic() {
    let lib = library();
    let pool = mcqs(&lib);
    let paper = mock(&pool, 20, 42);
    assert_eq!(paper.len(), 20);
    let l01 = paper.iter().filter(|q| q.lecture == "cvs.L04").count();
    // 30 of 40 MCQs are L01, so 15 of 20.
    assert_eq!(l01, 15);
    let cp = paper.iter().filter(|q| q.topic.as_deref() == Some("shock")).count();
    assert!((7..=8).contains(&cp), "shock got {cp} of 15");
    let ids: BTreeSet<&str> = paper.iter().map(|q| q.id.as_str()).collect();
    assert_eq!(ids.len(), 20);
    assert_eq!(mock(&pool, 99, 1).len(), 40);
    assert!(mock(&[], 40, 1).is_empty());
}

#[test]
fn largest_remainder_sums_and_respects_sizes() {
    assert_eq!(largest_remainder(&[30, 10], 20), vec![15, 5]);
    assert_eq!(largest_remainder(&[1, 1, 1], 2).iter().sum::<usize>(), 2);
    assert_eq!(largest_remainder(&[2, 50], 40), vec![2, 38]);
    assert_eq!(largest_remainder(&[], 5), Vec::<usize>::new());
}

#[test]
fn shuffled_options_keep_the_answer() {
    let lib = library();
    let pool = mcqs(&lib);
    for q in practice(&pool, 40, 3) {
        let mut sorted = q.order.clone();
        sorted.sort();
        assert_eq!(sorted, vec![0, 1, 2, 3]);
        let src = pool.iter().find(|p| p.id == q.id).unwrap();
        assert_eq!(src.options[q.answer], src.options[src.answer]);
    }
}

#[test]
fn options_that_name_others_stay_in_order() {
    let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    assert!(shufflable(&s(&["Metoprolol", "Carvedilol", "Ivabradine", "Digoxin"])));
    assert!(!shufflable(&s(&["a", "b", "c", "All of the above"])));
    assert!(!shufflable(&s(&["a", "b", "Both a and b", "d"])));
    assert!(!shufflable(&s(&["x", "y", "z", "A and C"])));
    assert!(!shufflable(&s(&["x", "y", "z", "All of these"])));
    assert!(!shufflable(&s(&["HCM", "DCM", "Both", "Neither"])));
    assert!(!shufflable(&s(&["x", "y", "None"])));
    assert!(shufflable(&s(&["None while compensated", "x", "y"])));
    assert!(shufflable(&s(&["Vitamin A and D deficiency", "x", "y", "z"])));
}

#[test]
fn numeric_options_go_smallest_first() {
    let options = ["500/mm³", "100/mm³", "≥ 250/mm³", "1,000/mm³"].map(str::to_owned);
    let mut rng = Rng::new(1);
    assert_eq!(option_order(&options, &mut rng), [1, 2, 0, 3]);
    assert_eq!(rng.next_u64(), Rng::new(1).next_u64());
}

#[test]
fn timing() {
    assert_eq!(time_limit_ms(40), 60 * 60_000);
    assert_eq!(remaining_ms(1, 1_000, 1_000), 90_000);
    // A full block is Step 1's 30 minutes.
    assert_eq!(time_limit_ms(MOCK_SIZE), 1_800_000);
    assert_eq!(remaining_ms(1, 1_000, 61_000), 30_000);
    assert_eq!(remaining_ms(1, 1_000, 999_999), 0);
}

fn q(id: &str, lecture: &str, topic: &str, answer: usize) -> Question {
    Question {
        same_as: None,
        id: id.into(),
        lecture: lecture.into(),
        topic: Some(topic.into()),
        answer,
        order: vec![0, 1, 2, 3],
    }
}

fn a(chosen: Option<usize>) -> Answer {
    Answer { chosen, took_ms: 5_000, ..Answer::default() }
}

#[test]
fn scoring_counts_blanks_as_wrong() {
    let qs = [q("1", "cvs.L04", "cp", 1), q("2", "cvs.L04", "mgmt", 0), q("3", "cvs.L09", "ie", 2)];
    let ans = [a(Some(1)), a(None), a(Some(0))];
    let o = score(&qs, &ans, Mode::Mock, 0, 60_000);
    assert_eq!(o.total, Score { right: 1, total: 3 });
    assert_eq!(o.unanswered, 1);
    assert_eq!(o.by_lecture["cvs.L04"], Score { right: 1, total: 2 });
    assert_eq!(o.by_topic["cvs.L09/ie"], Score { right: 0, total: 1 });
    assert_eq!(o.total.percent(), 33);
    assert_eq!(Score { right: 1, total: 2 }.percent(), 50);
    assert_eq!(Score::default().percent(), 0);
    let weak = weak_topics(&o, 60, 1);
    assert_eq!(weak.iter().map(|w| w.0).collect::<Vec<_>>(), ["cvs.L04/mgmt", "cvs.L09/ie"]);
}

#[test]
fn a_thin_mock_still_names_topics_to_revise() {
    // One question per topic, mostly wrong: no topic has two answers.
    let qs = [q("1", "cvs.L04", "cp", 1), q("2", "cvs.L09", "ie", 0), q("3", "cvs.L13", "rf", 2)];
    let o = score(&qs, &[a(Some(0)), a(Some(0)), a(None)], Mode::Mock, 0, 60_000);
    assert!(weak_topics(&o, 60, 2).is_empty());
    let focus: Vec<_> = focus_topics(&o, 60).into_iter().map(|w| w.0).collect();
    assert_eq!(focus, ["cvs.L04/cp", "cvs.L13/rf"]);
    // With two answers in a topic, the stricter list wins.
    let qs = [q("1", "cvs.L04", "cp", 1), q("2", "cvs.L04", "cp", 0), q("3", "cvs.L09", "ie", 2)];
    let o = score(&qs, &[a(Some(0)), a(None), a(Some(0))], Mode::Mock, 0, 60_000);
    assert_eq!(focus_topics(&o, 60).into_iter().map(|w| w.0).collect::<Vec<_>>(), ["cvs.L04/cp"]);
}

#[test]
fn wrong_is_again_right_is_good_blank_sends_nothing() {
    let question = q("cvs.L04.003", "cvs.L04", "cp", 1);
    let right = review_event(&question, &a(Some(1)), Mode::Tutor, 9).unwrap();
    assert_eq!((right.grade, right.origin), (Grade::Good, Origin::Bank));
    let wrong = review_event(&question, &a(Some(0)), Mode::Mock, 9).unwrap();
    assert_eq!((wrong.grade, wrong.origin), (Grade::Again, Origin::Mock));
    assert!(review_event(&question, &a(None), Mode::Timed, 9).is_none());
}

#[test]
fn confidence_and_reason_go_with_the_answer() {
    let question = q("hb.L01.003", "hb.L01", "cp", 1);
    let tagged = |chosen| Answer {
        confidence: Some(Confidence::Sure),
        reason: Some(ErrorReason::Misread),
        ..a(Some(chosen))
    };
    let wrong = review_event(&question, &tagged(0), Mode::Tutor, 9).unwrap();
    assert_eq!((wrong.confidence, wrong.reason), (Some(Confidence::Sure), Some(ErrorReason::Misread)));
    assert!(wrong.sure_miss());
    // A right answer keeps its confidence but never a reason.
    let right = review_event(&question, &tagged(1), Mode::Tutor, 9).unwrap();
    assert_eq!((right.confidence, right.reason), (Some(Confidence::Sure), None));
    assert!(!right.sure_miss());
}

#[test]
fn answers_saved_before_confidence_still_load() {
    let old: Answer = serde_json::from_str(r#"{"chosen":1,"took_ms":5,"flagged":false}"#).unwrap();
    assert_eq!((old.confidence, old.reason), (None, None));
    assert!(old.struck.is_empty() && old.highlights.is_empty());
    let json = serde_json::to_string(&old).unwrap();
    assert!(!json.contains("confidence") && !json.contains("reason"));
    assert!(!json.contains("struck") && !json.contains("highlights"));
}

#[test]
fn strikes_and_highlights_go_with_the_answer() {
    let mut a = Answer::default();
    a.toggle_strike(3);
    a.toggle_strike(0);
    assert_eq!(a.struck.iter().copied().collect::<Vec<_>>(), [0, 3]);
    a.toggle_strike(3);
    assert_eq!(a.struck.iter().copied().collect::<Vec<_>>(), [0]);
    // A struck option can still be the answer.
    a.chosen = Some(0);
    assert!(a.correct(&q("1", "cvs.L04", "cp", 0)));
    a.toggle_highlight(10, 20);
    a.toggle_highlight(15, 18);
    assert_eq!(a.highlights, [Span(10, 15), Span(18, 20)]);
    // Kept in the saved paper and read back.
    let json = serde_json::to_string(&a).unwrap();
    assert!(json.contains(r#""struck":[0]"#) && json.contains(r#""highlights":[[10,15],[18,20]]"#), "{json}");
    assert_eq!(serde_json::from_str::<Answer>(&json).unwrap(), a);
}

#[test]
fn each_question_is_graded_right_wrong_or_blank() {
    let question = q("1", "cvs.L04", "cp", 1);
    assert_eq!(a(Some(1)).graded(&question), Graded::Right);
    assert_eq!(a(Some(2)).graded(&question), Graded::Wrong);
    assert_eq!(a(None).graded(&question), Graded::Blank);
}

#[test]
fn the_summary_counts_times_and_courses() {
    let qs = [
        q("cvs.L04.001", "cvs.L04", "cp", 1),
        q("cvs.L09.002", "cvs.L09", "ie", 0),
        q("renal.L02.003", "renal.L02", "aki", 2),
        q("renal.L02.004", "renal.L02", "aki", 2),
    ];
    let took = |chosen, ms, flagged| Answer { chosen, took_ms: ms, flagged, ..Answer::default() };
    // Right, wrong and marked, blank, right and marked.
    let answers = [
        took(Some(1), 40_000, false),
        took(Some(3), 80_000, true),
        took(None, 0, false),
        took(Some(2), 20_000, true),
    ];
    let s = summary(&qs, &answers, Mode::Mock, 200_000);
    assert_eq!(s.total, Score { right: 2, total: 4 });
    assert_eq!((s.wrong, s.blank, s.marked), (1, 1, 2));
    assert_eq!(s.allowed_ms, Some(4 * MS_PER_QUESTION));
    assert_eq!(s.used_ms, 200_000);
    // The mean of the answered questions' own times: (40 + 80 + 20) / 3.
    assert_eq!(s.per_question_ms, Some(46_666));
    assert_eq!(s.by_course["cvs"], Score { right: 1, total: 2 });
    assert_eq!(s.by_course["renal"], Score { right: 1, total: 2 });
    assert_eq!(s.by_course.len(), 2);
    // A paper handed in after its time (left, then resumed late) used all of it.
    assert_eq!(summary(&qs, &answers, Mode::Timed, 9_000_000).used_ms, 4 * MS_PER_QUESTION);
    // A tutor paper has no clock: its time is its own.
    let tutor = summary(&qs, &answers, Mode::Tutor, 9_000_000);
    assert_eq!((tutor.allowed_ms, tutor.used_ms), (None, 9_000_000));
    // Nothing to average in an empty paper.
    assert_eq!(summary(&[], &[], Mode::Tutor, 0).per_question_ms, None);
}

#[test]
fn the_average_time_is_over_answered_questions_only() {
    let qs: Vec<Question> = (1..=10).map(|i| q(&i.to_string(), "cvs.L04", "cp", 1)).collect();
    let took = |chosen, ms| Answer { chosen, took_ms: ms, ..Answer::default() };
    // Four answered, two opened and skipped, four never opened.
    let mut answers = vec![took(None, 0); 10];
    answers[0] = took(Some(1), 30_000);
    answers[1] = took(Some(0), 10_000);
    answers[2] = took(Some(1), 20_000);
    answers[3] = took(Some(2), 40_000);
    answers[4] = took(None, 50_000);
    answers[5] = took(None, 20_000);
    let s = summary(&qs, &answers, Mode::Tutor, 170_000);
    // Not the paper's time over its ten questions (17 s), nor every row's
    // time over the six opened: the four answers' own times.
    assert_eq!(s.per_question_ms, Some(25_000));
    // Opened but nothing answered: no average to give.
    let skipped = [took(None, 9_000), took(None, 0)];
    assert_eq!(summary(&qs[..2], &skipped, Mode::Timed, 9_000).per_question_ms, None);
}

#[test]
fn a_retake_takes_the_wrong_blank_and_marked_ones_in_order() {
    let qs = [
        q("1", "cvs.L04", "cp", 1),
        q("2", "cvs.L04", "cp", 1),
        q("3", "cvs.L04", "cp", 1),
        q("4", "cvs.L04", "cp", 1),
    ];
    let marked = Answer { flagged: true, ..a(Some(1)) };
    let answers = [a(Some(1)), a(Some(0)), marked, a(None)];
    assert_eq!(retake(&qs, &answers), ["2", "3", "4"]);
    assert!(retake(&qs[..1], &answers[..1]).is_empty());
}

#[test]
fn history_keeps_the_last_result() {
    let qs = [q("1", "cvs.L04", "cp", 1), q("2", "cvs.L04", "cp", 1)];
    let mut h = History::default();
    h.record(&qs, &[a(Some(0)), a(None)]);
    h.record(&qs[..1], &[a(Some(1))]);
    assert_eq!(h.last.get("1"), Some(&true));
    assert_eq!(h.last.get("2"), None);
}

/// `same_as` twins share one last result and never both go on a paper.
#[test]
fn same_as_twins_share_a_result_and_a_place_on_the_paper() {
    let mut twin = mcq("cvs.L05.001", "shock", &[], ABCD, 1);
    twin.same_as = Some("cvs.L04.000".into());
    let mut lib = library();
    lib.push(lecture("cvs.L05", vec![twin]));
    let pool = mcqs(&lib);
    assert_eq!(pool.iter().find(|q| q.id == "cvs.L05.001").unwrap().key, "cvs.L04.000");
    let h = History::default();
    let all = Filter::default().select(&pool, &h);
    assert!(!all.iter().any(|q| q.id == "cvs.L05.001"), "the first member stands for the group");
    let only = Filter { lectures: ["cvs.L05".to_string()].into(), ..Filter::default() };
    assert_eq!(only.select(&pool, &h).len(), 1, "its own lecture still asks it");
    let mut h = History::default();
    let paper = practice(&only.select(&pool, &h), 1, 7);
    assert_eq!(paper[0].same_as.as_deref(), Some("cvs.L04.000"));
    h.record(&paper, &[Answer { chosen: Some(paper[0].answer), ..Answer::default() }]);
    let unseen = Filter { only: Only::WrongOrUnseen, ..Filter::default() };
    assert!(
        !unseen.select(&pool, &h).iter().any(|q| q.key == "cvs.L04.000"),
        "right on the twin settles both"
    );
    assert_eq!(
        mock(&pool, 100, 3).iter().filter(|q| q.id == "cvs.L04.000" || q.id == "cvs.L05.001").count(),
        1
    );
}
