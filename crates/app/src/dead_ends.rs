//! No dead ends (Mohamed, 2026-10-28): a card, tile, row, chip or link that
//! shows a thing opens it. These tests read the screens' source and fail
//! when a class that looks tappable sits on an element that can't be
//! pressed, when a card with one button only reacts to that button, and
//! when CSS draws something as a link (pointer, underline) that isn't one.
//! The shared scanner lives in study-testkit.
//!
//! The rule for new UI: put such a class on a `button` (with `.tap`, see
//! main.css) or a `summary`. A card that only holds a form or text keeps
//! plain `card`; add a class here when a new tappable look appears.

#![cfg(test)]

use std::path::Path;
use study_testkit::ui_audit::{
    PRESSABLE, UiAuditPolicy, elements, has_onclick, link_problems, linkish_classes, one_button_cards,
    single_action_problems, sources, tappable_problems,
};

/// Classes that look like they open something.
const TAPPABLE: &[&str] = &[
    "tile",
    "progress-row",
    "lecture",
    "big",
    "recap-line",
    "recap-week",
    "lec-way",
    "ls-card-btn",
    "case-row",
    "review-item",
    "plan-day",
    "score-row",
    "tap",
    "tap-row",
    // A book page's "ص N" chip (pagesheet/mod.rs).
    "page",
    "tap-chip",
    // The bank's scope title opens its filters; a case's stepper jumps to
    // a step; an oral answer point ticks itself.
    "bank-scope-tap",
    "case-stepper-step",
    "oral-point",
    // References rows (redesign 2026-10-29).
    "refs-row",
    // Redesign stat tiles (assets/parts.css): each opens what it counts.
    "stat-tile",
    // The 2026-10-29 redesign: Today's session-length chips and plan pill,
    // and its lesson card.
    "td-chip",
    "td-pill",
    "ls-now",
    // List screens' items in every layout (parts.css .coll): cards, rows
    // and compact lines are the same button.
    "coll-btn",
    "view-menu-item",
];

/// Elements that can be pressed (or, for `div.plan-day`, the plain line of
/// a rest day that refers to nothing).
const ALLOWED: &[(&str, &str)] = &[("div", "plan-day")];

#[test]
fn tappable_looks_are_pressable() {
    let dead = tappable_problems(Path::new(env!("CARGO_MANIFEST_DIR")), &POLICY);
    assert!(
        dead.is_empty(),
        "dead cards or rows (make them buttons that open what they show):\n{}",
        dead.join("\n")
    );
}

#[test]
fn the_scanner_sees_elements() {
    let src =
        "li { key: \"{id}\", class: \"lecture\",\nbutton {\n    key: \"{i}\",\n    class: \"tile tap\",\n";
    let found = elements(src);
    assert_eq!((found[0].element.as_str(), found[0].classes.clone()), ("li", vec!["lecture".to_string()]));
    assert_eq!(found[1].element, "button");
    assert_eq!(found[1].classes, ["tile", "tap"]);
    assert_eq!(found[1].line, 4);
}

/// Buttons that leave a card rather than open what it shows.
const EXITS: &[&str] = &[];

/// One-button cards whose button is a side action, not what the card
/// shows: redoing the welcome questions (a stray tap must not restart it),
/// stopping a running catch-up plan (a stray tap must not end it).
const SIDE_ACTION_CARDS: &[&str] = &["onboard-reopen", "catchup"];

const POLICY: UiAuditPolicy<'static> = UiAuditPolicy {
    tappable: TAPPABLE,
    allowed: ALLOWED,
    exit_text: EXITS,
    side_action_cards: SIDE_ACTION_CARDS,
    skip_grouped: false,
};

#[test]
fn single_action_cards_open_anywhere() {
    let dead = single_action_problems(Path::new(env!("CARGO_MANIFEST_DIR")), &POLICY);
    assert!(dead.is_empty(), "single-action cards that only react to their button:\n{}", dead.join("\n"));
}

#[test]
fn the_card_check_sees_a_one_button_card() {
    // A daily card where only its button reacted, as one did upstream once.
    let before = "div { class: \"card plan-card reveal\",\n    h2 { \"Today's plan\" }\n    p { class: \"muted\", \"x\" }\n    button { class: \"primary\", onclick: move |_| go(), \"Start\" }\n}\n";
    assert_eq!(one_button_cards(before, &POLICY), vec![1]);
    let after = "div { class: \"card card-action plan-card\",\n    onclick: move |_| go(),\n    h2 { \"Today's plan\" }\n    button { class: \"primary\", \"Start\" }\n}\n";
    assert!(one_button_cards(after, &POLICY).is_empty());
    // Two choices (do it now / later) stay a card with two buttons.
    let choice = "div { class: \"card\",\n    button { onclick: move |_| a(), \"Now\" }\n    button { onclick: move |_| b(), \"Later\" }\n}\n";
    assert!(one_button_cards(choice, &POLICY).is_empty());
}

/// The cases #427's scanner missed (#433, ported from #437): a conditional class, a class
/// built in a variable, and one from `format!`.
#[test]
fn the_scanner_sees_built_classes() {
    let src = "    let kind = match x {\n        A => \"reward lit\",\n        _ => \"reward\",\n    };\n\
               div { class: if on { \"stat on\" } else { \"stat\" },\n\
               span { class: \"{kind} big\", \"x\" }\n\
               div { class: format!(\"lesson {extra}\"),\n\
               Picture { class: \"stat\" }\n";
    let found = elements(src);
    let classes = |i: usize| found[i].classes.join(" ");
    assert_eq!(found[0].element, "div");
    assert_eq!(classes(0), "stat on stat");
    assert_eq!(found[1].element, "span");
    assert_eq!(classes(1), "reward lit reward big");
    assert_eq!(classes(2), "lesson");
    assert_eq!(found[3].element, "Picture");
}

#[test]
fn link_looks_are_pressable() {
    let dead = link_problems(Path::new(env!("CARGO_MANIFEST_DIR")), &POLICY);
    assert!(dead.is_empty(), "link-looking text that opens nothing:\n{}", dead.join("\n"));
}

#[test]
fn the_css_check_reads_link_looks() {
    let css = "/* .note { cursor: pointer } */\n.topic-link { text-decoration: underline dotted; }\nbutton.tap-chip { cursor: pointer; }\n.row:hover { cursor: pointer }\n.list .name { cursor: pointer }\nlabel.check { cursor: pointer }\nmark.hit { text-decoration: underline }\n.plain { color: red }";
    let want: Vec<(String, Vec<String>)> =
        vec![(String::new(), vec!["topic-link".into()]), (String::new(), vec!["row".into()])];
    let mut want = want;
    want.push(("mark".into(), vec!["hit".into()]));
    assert_eq!(linkish_classes(css), want);
}

/// The redesign's `.hero` card (assets/parts.css) is the one recommended
/// next step: it is a button, or a `card-action` with its own onclick.
#[test]
fn heroes_open_something() {
    let mut files = Vec::new();
    sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut files);
    let mut dead = Vec::new();
    for (path, src) in &files {
        if path.ends_with("dead_ends.rs") {
            continue;
        }
        let lines: Vec<&str> = src.lines().collect();
        for f in elements(src) {
            if f.classes.iter().any(|c| c == "hero")
                && !PRESSABLE.contains(&f.element.as_str())
                && !(f.classes.iter().any(|c| c == "card-action") && has_onclick(&lines, f.line))
            {
                dead.push(format!("{path}:{}: a `.hero` must open its next step", f.line));
            }
        }
    }
    assert!(dead.is_empty(), "heroes that open nothing:\n{}", dead.join("\n"));
}

/// List screens with a view switcher (parts::ViewBar, 2026-10-29): in every
/// layout an item is the same `button.coll-btn`, so a card, a row and a
/// compact line all open what they show. Each `.coll` list takes the
/// screen's layout, every item in it is a `coll-btn`, every file with
/// a switcher reads its choice, and parts.css draws all three layouts.
#[test]
fn every_view_of_a_list_opens_its_items() {
    let mut files = Vec::new();
    sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut files);
    let mut bad = Vec::new();
    let mut expected = std::collections::BTreeSet::from(["case-list", "ls-cards", "ls-rows", "refs-list"]);
    for (path, src) in &files {
        if path.ends_with("dead_ends.rs") {
            continue;
        }
        let lines: Vec<&str> = src.lines().collect();
        for f in elements(src) {
            if !f.classes.iter().any(|c| c == "coll") {
                continue;
            }
            for class in &f.classes {
                expected.remove(class.as_str());
            }
            let block = lines[f.line - 1..f.end].join("\n");
            if !lines[f.line - 1].contains("\"data-layout\"") {
                bad.push(format!("{path}:{}: a .coll list without the screen's data-layout", f.line));
            }
            // Items come from a component (LessonRow) or are written inline.
            let item_component = block.contains("Row {") || block.contains("Card {");
            if !item_component && !block.contains("coll-btn") {
                bad.push(format!("{path}:{}: a .coll list whose items aren't coll-btn buttons", f.line));
            }
        }
        for (i, line) in lines.iter().enumerate() {
            if let Some(at) = line.find("ViewBar { of: ") {
                let name = line[at + 14..].split([' ', '}']).next().unwrap_or_default();
                if !src.contains(".pick()") {
                    bad.push(format!("{path}:{}: ViewBar `{name}` whose choice the list never reads", i + 1));
                }
            }
        }
    }
    let parts =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/parts.css")).unwrap();
    for layout in crate::parts::Layout::ALL {
        if !parts.contains(&format!("[data-layout=\"{}\"]", layout.as_str())) {
            bad.push(format!("parts.css draws no `{}` layout", layout.as_str()));
        }
    }
    assert!(expected.is_empty(), "the scanner missed these view-switchable lists: {expected:?}");
    assert!(bad.is_empty(), "list views that can't open their items:\n{}", bad.join("\n"));
}

#[test]
fn shared_card_class_on_next_line_is_audited() {
    let source = "crate::ui::DivCard {\n    class: \"tap extra\",\n    button { \"Open\" }\n}";
    let cards = elements(source);
    assert_eq!(cards.len(), 1);
    assert_eq!(cards[0].element, "div");
    assert_eq!(cards[0].classes, ["card", "tap", "extra"]);
}

#[test]
fn shared_card_components_remain_visible_to_dead_end_checks() {
    let source = r#"
        crate::ui::Card {
            h2 { "Static card" }
        }
        crate::ui::DivCard { class: "flat extra",
            button { onclick: move |_| open(), "Open" }
        }
    "#;
    let cards = elements(source);
    assert_eq!(cards.len(), 2);
    assert_eq!(cards[0].element, "section");
    assert_eq!(cards[0].classes, ["card"]);
    assert_eq!(cards[1].element, "div");
    assert_eq!(cards[1].classes, ["card", "flat", "extra"]);
}

#[test]
fn shared_keyed_and_semantic_cards_are_still_audited() {
    let source = "crate::ui::Card { element: crate::ui::CardElement::Article,\n key: \"item\",\n class: \"st-item\",\n}\ncrate::ui::CardButton { class: \"tap\", onclick: move |_| open(), \"Open\" }";
    let found = elements(source);
    assert_eq!(found.len(), 2);
    assert_eq!(found[0].element, "article");
    assert!(found[0].shared && found[0].classes.iter().any(|c| c == "card"));
    assert_eq!(found[1].element, "button");
    assert!(found[1].shared);
}

#[test]
fn base_card_markup_is_owned_by_shared_components() {
    let mut files = Vec::new();
    sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut files);
    let mut duplicated = Vec::new();
    for (path, text) in files {
        if path.ends_with("/ui.rs") || path.ends_with("/ui/tests.rs") || path.ends_with("dead_ends.rs") {
            continue;
        }
        for found in elements(&text) {
            if !found.shared && found.classes.iter().any(|class| class == "card") {
                duplicated.push(format!("{path}:{}", found.line));
            }
        }
    }
    assert!(duplicated.is_empty(), "base cards must use Card/DivCard/CardButton: {}", duplicated.join(", "));
}
