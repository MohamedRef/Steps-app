use super::*;
use crate::content::Lecture;

fn lec(yaml: &str) -> Lecture {
    serde_yaml_ng::from_str(yaml).unwrap()
}

const HEAD: &str =
    "schema: steps.content/v1\nlecture: cvs.L04\ntitle: Pathology\nbook: { chapter: 1, pages: [300, 320] }\n";

#[test]
fn the_sample_fixture_is_clean() {
    let raw = include_str!("../../../../fixtures/content/sample.yaml");
    let l: Lecture = serde_yaml_ng::from_str(raw).unwrap();
    let problems = lecture(&l, &Context::default());
    assert!(problems.is_empty(), "{problems:#?}");
    let kinds: BTreeSet<_> = l.items.iter().map(|i| i.body.kind()).collect();
    assert_eq!(kinds.len(), 8, "the fixture should show every kind");
}

#[test]
fn catches_the_common_mistakes() {
    let l = lec(&format!(
            "{HEAD}items:
  - {{ id: cvs.L04.001, kind: card, front: a, back: b, src: {{ page: 30 }}, status: unverified }}
  - {{ id: cvs.L04.001, kind: mcq, stem: s, options: [a, b, c], answer: 3, why: [x], src: {{ page: 302 }}, status: approved }}
  - {{ id: cvs.L1.2, kind: cloze, text: 'no blank', src: {{ page: 302 }}, status: unverified }}
"
        ));
    let msgs: Vec<String> = lecture(&l, &Context::default()).iter().map(|p| p.to_string()).collect();
    let has = |s: &str| msgs.iter().any(|m| m.contains(s));
    assert!(has("outside the lecture"), "{msgs:#?}");

    assert!(has("used twice"));
    assert!(has("4 or 5 options"));
    assert!(has("out of range"));
    assert!(has("one `why` line"));
    assert!(has("only Mohamed approves"));
    assert!(has("three digits"));
    assert!(has("no {{cN"));
}

#[test]
fn enumerate_hooks_read_and_must_say_something() {
    let l = lec(&format!(
            "{HEAD}items:
  - {{ id: cvs.L04.001, kind: enumerate, prompt: p, points: [a, b], pass: 2, hook: 'حكاية', src: {{ page: 303 }}, status: unverified }}
  - {{ id: cvs.L04.002, kind: enumerate, prompt: p, points: [a, b], pass: 2, hook: ' ', src: {{ page: 303 }}, status: unverified }}
"
        ));
    assert!(matches!(&l.items[0].body, Body::Enumerate { hook: Some(h), .. } if h == "حكاية"));
    let msgs: Vec<String> = lecture(&l, &Context::default()).iter().map(|p| p.to_string()).collect();
    assert_eq!(msgs.len(), 1, "{msgs:#?}");
    assert!(msgs[0].contains("hook is empty"));
}

#[test]
fn approved_is_fine_when_mohamed_approved_it() {
    let l = lec(&format!(
        "{HEAD}items:\n  - {{ id: cvs.L04.001, kind: card, front: a, back: b, src: {{ page: 303 }}, status: approved }}\n"
    ));
    let ok: BTreeSet<String> = ["cvs.L04.001".to_string()].into();
    let cx = Context { approved: Some(&ok), ..Context::default() };
    assert!(lecture(&l, &cx).is_empty());
}

#[test]
fn unknown_keys_are_flagged_and_long_quotes_are_not() {
    let l = lec(&format!(
        "{HEAD}items:\n  - {{ id: cvs.L04.001, kind: card, front: a, back: b, src: {{ page: 303, quote: '{}' }}, status: unverified }}\n",
        "word ".repeat(120)
    ));
    let cx = Context {
        raw_keys: [("cvs.L04.001".to_string(), vec!["front".into(), "back".into(), "answer".into()])].into(),
        ..Context::default()
    };
    let msgs: Vec<String> = lecture(&l, &cx).iter().map(|p| p.to_string()).collect();
    assert!(msgs.iter().any(|m| m.contains("unknown key `answer`")), "{msgs:#?}");
    // No length cap on quotes (Mohamed, 2026-10-29): a whole table is fine.
    assert!(!msgs.iter().any(|m| m.contains("quote")), "{msgs:#?}");
}

#[test]
fn lecture_ids() {
    assert!(is_lecture_id("cvs.L04"));
    assert!(is_lecture_id("gi.L11"));
    assert!(!is_lecture_id("cvs.L1"));
    assert!(!is_lecture_id("CVS.L01"));
    assert!(!is_lecture_id("cvsL01"));
}

#[test]
fn glossary_rules() {
    let g: crate::glossary::Glossary = serde_yaml_ng::from_str(
        "schema: steps.glossary/v1
entries:
  - { term: MI, kind: abbr, text: Myocardial infarction, status: unverified }
  - { term: mi, kind: drug, text: Duplicate spelling, status: unverified }
  - { term: two words, kind: drug, text: x, status: approved }",
    )
    .unwrap();
    let msgs: Vec<String> = glossary(&g, None).iter().map(|p| p.to_string()).collect();
    assert!(msgs.iter().any(|m| m.contains("listed twice")), "{msgs:#?}");
    assert!(msgs.iter().any(|m| m.contains("must be one word")));
    assert!(msgs.iter().any(|m| m.contains("only Mohamed approves")));
    let ok: BTreeSet<String> = ["glossary.two words".to_string()].into();
    assert_eq!(glossary(&g, Some(&ok)).len(), 2);
}

#[test]
fn file_level_mistakes() {
    let l = lec("schema: steps.content/v0
lecture: CVS.4
title: Pathology
book: { chapter: 1, pages: [320, 300] }
topics:
  - { id: shock, title: Shock }
  - { id: shock, title: Shock again }
items:
  - { id: CVS.4.001, kind: card, topic: murmurs, front: ' ', back: b, src: { page: 310 }, status: unverified, update: { text: ' ', ref: AHA 2025 } }
  - { id: CVS.4.002, kind: card, front: a, back: b, src: { page: 310 }, status: unverified }
");
    let msgs: Vec<String> = lecture(&l, &Context::default()).iter().map(|p| p.to_string()).collect();
    for want in [
        "CVS.4: schema is \"steps.content/v0\", expected \"steps.content/v1\"",
        "CVS.4: lecture id must look like cvs.L04",
        "CVS.4: book pages 320-300 are not a range",
        "CVS.4: topic ids repeat",
        "CVS.4.001: topic `murmurs` is not in the lecture's topics",
        "CVS.4.002: topic is missing",
        "CVS.4.001: update needs both text and ref",
        "CVS.4.001: card needs front and back",
    ] {
        assert!(msgs.iter().any(|m| m == want), "{want}: {msgs:#?}");
    }
}

#[test]
fn every_kind_has_its_own_shape_rules() {
    let l = lec(&format!(
            "{HEAD}items:
  - {{ id: cvs.L04.001, kind: cloze, text: 'Beck triad: {{{{c1::hypotension', src: {{ page: 317 }}, status: unverified }}
  - {{ id: cvs.L04.002, kind: cloze, text: '{{{{c1::a}}}} {{{{c2::b}}}} {{{{c3::c}}}} {{{{c4::d}}}}', src: {{ page: 317 }}, status: unverified }}
  - {{ id: cvs.L04.003, kind: mcq, stem: ' ', options: [Tamponade, Tamponade, MI, PE], answer: 0, why: [a, b, c, d], src: {{ page: 317 }}, status: unverified }}
  - {{ id: cvs.L04.004, kind: enumerate, prompt: J♥NES, points: [Carditis], pass: 3, src: {{ page: 319 }}, status: unverified }}
  - {{ id: cvs.L04.005, kind: essay, prompt: Aortic dissection, outline: [], src: {{ page: 305 }}, status: unverified }}
  - id: cvs.L04.006
    kind: case
    stem: A 62-year-old man with tearing chest pain.
    steps:
      - {{ question: Diagnosis?, answer: 0, why: Dissection }}
      - {{ question: Next?, options: [CT, Echo], why: CT angiography }}
      - {{ question: Treatment?, options: [Surgery], answer: 4, why: ' ' }}
    src: {{ page: 305 }}
    status: unverified
  - {{ id: cvs.L04.007, kind: table, title: Shock, columns: [Type], rows: [[Cardiogenic, ↑]], blanks: [], src: {{ page: 317 }}, status: unverified }}
  - {{ id: cvs.L04.008, kind: table, title: Shock, columns: [Type, PCWP], rows: [[Cardiogenic, ↑]], blanks: [[0, 0]], src: {{ page: 317 }}, status: unverified }}
  - {{ id: cvs.L04.009, kind: order, prompt: Pulsus paradoxus, steps: [Inspiration, Less LV output], src: {{ page: 317 }}, status: unverified }}
"
        ));
    let msgs: Vec<String> = lecture(&l, &Context::default()).iter().map(|p| p.to_string()).collect();
    for want in [
        "cvs.L04.001: cloze braces are malformed",
        "cvs.L04.002: cloze has more than 3 blanks",
        "cvs.L04.003: mcq stem is empty",
        "cvs.L04.003: mcq options repeat",
        "cvs.L04.004: enumerate needs a prompt and at least 2 points",
        "cvs.L04.004: enumerate pass 3 must be 1..=1",
        "cvs.L04.005: essay needs a prompt and an outline",
        "cvs.L04.006: case step 1 has an answer but no options",
        "cvs.L04.006: case step 2 has options but no answer",
        "cvs.L04.006: case step 3 answer is out of range",
        "cvs.L04.006: case step 3 needs `why`",
        "cvs.L04.007: table needs at least 2 columns and 1 row",
        "cvs.L04.007: table row 1 has 2 cells, expected 1",
        "cvs.L04.007: table has no blanks",
        "cvs.L04.008: table blank [0, 0] is outside the grid",
        "cvs.L04.009: order needs at least 3 steps",
    ] {
        assert!(msgs.iter().any(|m| m.starts_with(want)), "{want}: {msgs:#?}");
    }
    let l = lec(&format!(
        "{HEAD}items:\n  - {{ id: cvs.L04.001, kind: case, stem: ' ', steps: [], src: {{ page: 305 }}, status: unverified }}\n"
    ));
    let msgs: Vec<String> = lecture(&l, &Context::default()).iter().map(|p| p.to_string()).collect();
    assert_eq!(msgs, ["cvs.L04.001: case needs a stem and at least one step"]);
}

#[test]
fn glossary_schema_text_and_plain_words() {
    let long = "word ".repeat(26);
    let g: crate::glossary::Glossary = serde_yaml_ng::from_str(&format!(
        "schema: steps.glossary/v0
entries:
  - {{ term: PDA, kind: abbr, text: '', status: unverified }}
  - {{ term: HOCM, kind: abbr, text: '{long}', status: unverified }}
plain: [PDA, NOT, NOT]"
    ))
    .unwrap();
    let msgs: Vec<String> = glossary(&g, None).iter().map(|p| p.to_string()).collect();
    for want in [
        "glossary: schema is \"steps.glossary/v0\", expected \"steps.glossary/v1\"",
        "glossary.PDA: text is empty",
        "glossary.HOCM: text is 26 words; keep it to 25 or fewer",
        "glossary.plain: `PDA` has an entry, so it isn't plain",
        "glossary.plain: `NOT` is listed twice",
    ] {
        assert!(msgs.iter().any(|m| m == want), "{want}: {msgs:#?}");
    }
}

#[test]
fn an_enumerate_prompt_count_matches_its_points() {
    assert_eq!(stated_count("List the 11 criteria for substance use disorder."), Some(11));
    assert_eq!(stated_count("Name 4 causes of SIADH"), Some(4));
    assert_eq!(stated_count("List the causes of SIADH"), None);
    assert_eq!(stated_count("Which 3 drugs?"), None);
    assert_eq!(stated_count("Enumerate the 3 D's of pellagra."), Some(3));
    assert_eq!(stated_count("Name three causes"), Some(3));
    assert_eq!(stated_count("Enumerate the features of pellagra"), None);
}

#[test]
fn a_quote_cut_mid_sentence_is_refused() {
    let l = lec(&format!(
        "{HEAD}items:
  - {{ id: cvs.L04.001, kind: card, front: a, back: b, src: {{ page: 318, quote: 'caused by a period of' }}, status: unverified }}
  - {{ id: cvs.L04.002, kind: card, front: a, back: b, src: {{ page: 318, quote: 'caused by a period of ↓ cerebral blood flow.' }}, status: unverified }}
"
    ));
    let msgs: Vec<String> = lecture(&l, &Context::default()).iter().map(|p| p.to_string()).collect();
    assert!(msgs.iter().any(|m| m.contains("cvs.L04.001") && m.contains("ends mid-sentence")), "{msgs:#?}");
    assert!(!msgs.iter().any(|m| m.contains("cvs.L04.002")), "{msgs:#?}");
}

// Mohamed, 2026-11-18: a question bank's MCQs keep their own options (2 to
// 26), while First Aid MCQs keep 4 or 5.
#[test]
fn a_question_bank_mcq_keeps_its_own_options() {
    let mcq = |id: &str, book: &str, n: usize| {
        let options: Vec<String> = (0..n).map(|i| format!("o{i}")).collect();
        format!(
            "  - {{ id: {id}, kind: mcq, stem: s, options: [{}], answer: 0, why: [{}], src: {{ {book}page: 302 }}, status: unverified }}\n",
            options.join(", "),
            options.join(", ")
        )
    };
    let l = lec(&format!(
        "{HEAD}items:\n{}{}{}{}",
        mcq("cvs.L04.001", "book: vq, ", 2),
        mcq("cvs.L04.002", "book: vq, ", 26),
        mcq("cvs.L04.003", "book: vq, ", 27),
        mcq("cvs.L04.004", "", 6),
    ));
    let qbank: BTreeSet<String> = ["vq".to_string()].into();
    let cx = Context { qbank: Some(&qbank), ..Context::default() };
    let msgs: Vec<String> = lecture(&l, &cx).iter().map(|p| p.to_string()).collect();
    assert_eq!(
        msgs,
        [
            "cvs.L04.003: a question bank's mcq needs 2 to 26 options, has 27",
            "cvs.L04.004: mcq needs 4 or 5 options, has 6",
        ],
        "{msgs:#?}"
    );
    // A source nobody named a question bank keeps the First Aid rule.
    let msgs: Vec<String> = lecture(&l, &Context::default()).iter().map(|p| p.to_string()).collect();
    assert_eq!(msgs.iter().filter(|m| m.contains("4 or 5 options")).count(), 4, "{msgs:#?}");
}

#[test]
fn an_objective_says_something_and_why_options_cover_every_option() {
    let l = lec(&format!(
        "{HEAD}items:
  - {{ id: cvs.L04.001, kind: mcq, stem: s, options: [Tamponade, MI, PE, Dissection], answer: 0, why: [a, b, c, d], objective: 'Beck triad means tamponade.', src: {{ page: 317 }}, status: unverified }}
  - {{ id: cvs.L04.002, kind: mcq, stem: s, options: [Tamponade, MI, PE, Dissection], answer: 0, why: [a, b, c, d], objective: ' ', src: {{ page: 317 }}, status: unverified }}
  - id: cvs.L04.003
    kind: case
    stem: A 62-year-old man with tearing chest pain.
    steps:
      - {{ question: Diagnosis?, options: [Dissection, MI], answer: 0, why: Tearing pain to the back, why_options: [Tearing pain, No ST change] }}
      - {{ question: Next?, options: [CT, Echo], answer: 0, why: CT angiography, why_options: [Only one] }}
    src: {{ page: 305 }}
    status: unverified
"
    ));
    assert!(matches!(&l.items[0].body, Body::Mcq { objective: Some(o), .. } if o.starts_with("Beck")));
    let msgs: Vec<String> = lecture(&l, &Context::default()).iter().map(|p| p.to_string()).collect();
    assert_eq!(
        msgs,
        [
            "cvs.L04.002: mcq objective is empty; write it or leave it out",
            "cvs.L04.003: case step 2 needs one `why_options` line per option",
        ],
        "{msgs:#?}"
    );
}

#[test]
fn same_as_links_need_a_known_unlinked_item_of_the_same_kind() {
    let one = lec(&format!(
        "{HEAD}items:
  - {{ id: cvs.L04.001, kind: card, front: F, back: B, src: {{ page: 300 }}, status: unverified }}
  - {{ id: cvs.L04.002, kind: card, front: F, back: B, src: {{ page: 300 }}, status: unverified, same_as: cvs.L04.001 }}
  - {{ id: cvs.L04.003, kind: card, front: F, back: B, src: {{ page: 300 }}, status: unverified, same_as: cvs.L04.003 }}
  - {{ id: cvs.L04.004, kind: card, front: F, back: B, src: {{ page: 300 }}, status: unverified, same_as: cvs.L04.002 }}
  - {{ id: cvs.L04.005, kind: card, front: F, back: B, src: {{ page: 300 }}, status: unverified, same_as: cvs.L09.001 }}
  - {{ id: cvs.L04.006, kind: cloze, text: \"{{{{c1::x}}}}\", src: {{ page: 300 }}, status: unverified, same_as: cvs.L04.001 }}
"
    ));
    let found: Vec<String> = same_as([&one]).iter().map(ToString::to_string).collect();
    assert_eq!(found.len(), 4, "{found:?}");
    assert!(found[0].starts_with("cvs.L04.003: same_as names the item itself"), "{found:?}");
    assert!(found[1].starts_with("cvs.L04.004: same_as cvs.L04.002, which is itself same_as cvs.L04.001"));
    assert!(found[2].starts_with("cvs.L04.005: same_as cvs.L09.001 is not an item"));
    assert!(found[3].contains("only items of one kind"));
}

/// Adapted from batna-app main: crates/core/src/validate.rs.
#[test]
fn an_mcq_explanation_holds_paragraphs_and_even_tables() {
    let l = lec(&format!(
        "{HEAD}items:
  - id: cvs.L04.001
    kind: mcq
    stem: s
    options: [a, b, c, d, e]
    answer: 0
    why: [v, w, x, y, z]
    explanation:
      - Pulsus paradoxus is **tamponade** (p317).
      - table: {{ columns: [Sign, Cause], rows: [[JVD, Impaired filling]] }}
    objective: o
    src: {{ page: 317 }}
    status: unverified
  - id: cvs.L04.002
    kind: mcq
    stem: s
    options: [a, b, c, d, e]
    answer: 0
    why: [v, w, x, y, z]
    explanation:
      - 'An **unclosed mark'
      - ''
      - table: {{ columns: [One], rows: [] }}
      - table: {{ columns: [A, B], rows: [[only one]] }}
    src: {{ page: 317 }}
    status: unverified
"
    ));
    let Body::Mcq { explanation, .. } = &l.items[0].body else { panic!() };
    assert!(matches!(&explanation[0], content::Explain::Para(p) if p.contains("**tamponade**")));
    assert!(
        matches!(&explanation[1], content::Explain::Table { table } if table.rows == [["JVD", "Impaired filling"]])
    );
    assert_eq!(explanation[1].text(), "Sign Cause JVD Impaired filling");
    let msgs: Vec<String> = lecture(&l, &Context::default()).iter().map(|p| p.to_string()).collect();
    assert!(!msgs.iter().any(|m| m.starts_with("cvs.L04.001")), "{msgs:#?}");
    for want in ["unclosed ** bold", "empty paragraph", "2+ columns and a row", "row width differs"] {
        assert!(msgs.iter().any(|m| m.starts_with("cvs.L04.002") && m.contains(want)), "{want}: {msgs:#?}");
    }
    let back: Lecture = serde_yaml_ng::from_str(&serde_yaml_ng::to_string(&l).unwrap()).unwrap();
    assert_eq!(back, l);
}
