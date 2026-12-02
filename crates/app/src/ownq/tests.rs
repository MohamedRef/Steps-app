//! Reading files of his questions, and them in the library and on screen.

use std::io::Write as _;

use super::file::{self, FileProblem, Shape};
use super::import::{TEMPLATE, TEMPLATE_NAME, check};
use crate::content::Library;
use crate::render_tests::App;
use crate::{Screen, i18n};

/// A PNG header is all a figure needs here.
const PNG: &[u8] = b"\x89PNG\r\n\x1a\n0000";

fn zip_of(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = std::io::Cursor::new(Vec::new());
    {
        let mut z = zip::ZipWriter::new(&mut out);
        let opts = zip::write::SimpleFileOptions::default();
        for (name, bytes) in files {
            z.start_file(*name, opts).unwrap();
            z.write_all(bytes).unwrap();
        }
        z.finish().unwrap();
    }
    out.into_inner()
}

const JSON: &str = r#"{"questions": [
  {"id": "U-1", "category": "UWorld notes", "lecture": "cvs.L03", "stem": "Which murmur is holosystolic at the apex?",
   "options": ["Aortic stenosis", "Mitral regurgitation"], "answer": "B",
   "why": ["Right upper sternal border.", "Right. Apex, to the axilla."],
   "video": {"youtube": "Ab3_xYz-012", "title": "Murmurs"}, "tags": ["murmurs"]},
  {"id": "U-2", "category": "UWorld notes", "page": 295, "stem": "Second?", "options": ["One", "Two"], "answer": "C"}
]}"#;

#[test]
fn the_template_with_its_figure_reads_with_no_problem() {
    let read = file::read(TEMPLATE_NAME, TEMPLATE);
    assert_eq!(read.shape, Some(Shape::Sheet));
    assert_eq!(read.rows.len(), 2);
    assert_eq!(read.rows[0].line, 2, "rows count as the sheet shows them");
    // Alone, the second example's figure is missing; in a zip with it, both stand.
    let alone = check(TEMPLATE_NAME, TEMPLATE);
    assert_eq!(alone.questions.len(), 1);
    assert_eq!(
        alone.problems,
        [format!(
            "الصف 3: {}",
            i18n::ownq::problem(&steps_core::ownq::Problem::NoImage("P-0002.png".into()))
        )]
    );
    let zipped =
        zip_of(&[("my questions/steps-questions-template.xlsx", TEMPLATE), ("my questions/P-0002.png", PNG)]);
    let both = check("questions.zip", &zipped);
    assert!(both.problems.is_empty(), "{:?}", both.problems);
    assert_eq!(both.questions.len(), 2);
    assert_eq!(both.plan.new.len(), 2);
    let q = &both.questions[0];
    assert_eq!((q.lecture.as_str(), q.topic.as_deref(), q.answer), ("cvs.L03", Some("heart-murmurs"), 1));
    assert_eq!(q.why.len(), 5);
    assert_eq!(both.questions[1].image.as_ref().map(|i| i.kind.as_str()), Some("image/png"));
    assert_eq!(both.questions[1].video.as_ref().map(|v| v.title.as_str()), Some("Iron studies"));
}

#[test]
fn json_and_yaml_take_lists_and_count_by_question() {
    let c = check("notes.json", JSON.as_bytes());
    assert_eq!(c.questions.len(), 1);
    assert_eq!(
        c.problems,
        [format!("السؤال 2: {}", i18n::ownq::problem(&steps_core::ownq::Problem::BadAnswer("C".into())))]
    );
    let q = &c.questions[0];
    assert_eq!(q.why, ["Right upper sternal border.", "Right. Apex, to the axilla."]);
    assert_eq!(q.video.as_ref().map(|v| v.youtube.as_str()), Some("Ab3_xYz-012"));
    assert_eq!(q.tags, ["murmurs"]);
    let yaml =
        "- id: Y-1\n  category: Mine\n  page: 295\n  stem: A stem?\n  options: [One, Two]\n  answer: a\n";
    let y = check("mine.yaml", yaml.as_bytes());
    assert!(y.problems.is_empty(), "{:?}", y.problems);
    assert_eq!(y.questions[0].answer, 0);
}

#[test]
fn mh_zip_packages_take_json_or_yaml_and_link_the_named_figure() {
    let json = br#"[{"id":"MH-1","category":"MH","lecture":"cvs.L03","stem":"Stem?",
        "options":["One","Two"],"answer":"B","image":"MH-1.png"}]"#;
    let yaml = b"- id: MH-1\n  category: MH\n  lecture: cvs.L03\n  stem: Stem?\n  options: [One, Two]\n  answer: B\n  image: MH-1.png\n";
    for (name, rows) in [("questions.json", json.as_slice()), ("questions.yaml", yaml.as_slice())] {
        let zip = zip_of(&[(name, rows), ("figures/mh-1.PNG", PNG)]);
        let checked = check("mh.zip", &zip);
        assert!(checked.problems.is_empty(), "{:?}", checked.problems);
        let [question] = checked.questions.as_slice() else {
            panic!("expected one question from {name}");
        };
        assert_eq!(steps_core::exam::Set::of_tags(&question.item().tags), steps_core::exam::Set::Vq);
        assert_eq!(question.image.as_ref().map(|image| image.kind.as_str()), Some("image/png"));
    }
}

#[test]
fn questions_filed_under_mh_join_the_mh_bank_itself() {
    let json = r#"[{"id": "VQ-1315", "category": "mh", "lecture": "imm.L04", "topic": "Immunosuppressants",
        "stem": "Which drug binds cyclophilin?", "options": ["Cyclosporine", "Sirolimus"], "answer": "A"}]"#;
    let mut app = App::open(Screen::Today);
    let c = check("mh.json", json.as_bytes());
    assert!(c.problems.is_empty(), "{:?}", c.problems);
    let item = c.questions[0].item();
    assert_eq!(steps_core::exam::Set::of_tags(&item.tags), steps_core::exam::Set::Vq);
    crate::store::shared().put_own_questions(&c.questions, &[]).unwrap();
    Library::reload();
    app.run(|| *crate::content::REV.write() += 1);
    // The side menu's MH entry shows without the sealed bank's key, and the
    // bank has one MH set, not a second of the same name.
    assert!((crate::more::MH.shows)());
    app.tap_tab(Screen::Bank);
    app.tap(i18n::vq::SET);
    app.assert_has(i18n::vq::BANK_TITLE);
    let lectures: Vec<_> = Library::get().lectures.values().cloned().collect();
    let sets = steps_core::exam::Set::present(&steps_core::exam::mcqs(&lectures));
    assert_eq!(sets, [steps_core::exam::Set::Steps, steps_core::exam::Set::Vq], "no second MH set");
    app.assert_has(&i18n::bank::questions(1));
    // Without the key here, the sealed MH questions are said to wait, with
    // the way to the key, never just a smaller count (Mohamed, 2026-12-02).
    let bank = &Library::get().vq;
    assert!(bank.sealed > 0 && bank.opened() == 0, "the fixture's sealed questions stay locked");
    app.assert_has(&i18n::vq::locked_here(bank.sealed));
    app.tap(i18n::vq::TO_KEY);
    app.assert_has(i18n::vq::TITLE);
    // A lecture that isn't one says which the course has.
    let wrong = check("w.json", json.replace("imm.L04", "imm.L08").as_bytes());
    assert_eq!(wrong.problems.len(), 1);
    assert!(
        wrong.problems[0].contains("imm.L01") && wrong.problems[0].contains("imm.L04"),
        "{:?}",
        wrong.problems
    );
}

#[test]
fn a_file_that_isnt_one_says_what_is_wrong() {
    assert_eq!(file::read("notes.pdf", b"%PDF").problems, [FileProblem::Kind("notes.pdf".into())]);
    assert_eq!(file::read("q.zip", &zip_of(&[("a.txt", b"x")])).problems, [FileProblem::NoQuestions]);
    assert!(matches!(file::read("q.zip", b"not a zip").problems[..], [FileProblem::Unreadable(_)]));
    assert!(matches!(file::read("q.json", b"{nope").problems[..], [FileProblem::Unreadable(_)]));
    let big = vec![0x89u8; steps_core::ownq::MAX_IMAGE_BYTES + 1];
    let read =
        file::read("q.zip", &zip_of(&[("q.json", JSON.as_bytes()), ("big.png", &big), ("doc.gif", b"text")]));
    assert!(read.problems.contains(&FileProblem::ImageTooBig("big.png".into())), "{:?}", read.problems);
    assert!(read.problems.contains(&FileProblem::NotAnImage("doc.gif".into())), "{:?}", read.problems);
}

/// Adds the template's two questions, through the card's own `apply`.
fn add_template() {
    let review = dioxus::prelude::consume_context::<crate::store::Review>();
    let checked = check("t.zip", &zip_of(&[("t.xlsx", TEMPLATE), ("P-0002.png", PNG)]));
    assert_eq!(super::import::apply(&checked, &review), Ok((2, 0)));
}

#[test]
fn added_questions_join_their_lecture_as_a_bank_of_their_own() {
    let mut app = App::with(Screen::Today, add_template);
    let checked = check("t.zip", &zip_of(&[("t.xlsx", TEMPLATE), ("P-0002.png", PNG)]));
    assert!(
        checked.plan.new.is_empty() && checked.plan.changed.is_empty(),
        "the same file again changes nothing"
    );
    let lib = Library::get();
    let q = &checked.questions[0];
    let item = lib.lectures["cvs.L03"].items.iter().find(|i| i.id == q.item_id()).expect("in its lecture");
    assert_eq!(item.status, steps_core::content::Status::Approved);
    assert_eq!(super::name(&item.id).as_deref(), Some("Pathoma · P-0001"));
    let figure = super::image_url(&checked.questions[1].item_id()).unwrap();
    assert!(figure.starts_with("data:image/png;base64,"), "{figure}");

    // The bank: its own set, and Steps' questions without it.
    app.tap_tab(Screen::Bank);
    let set = i18n::ownq::set("Pathoma");
    app.tap(&set);
    app.assert_has(&i18n::ownq::bank_title("Pathoma"));
    app.assert_has(&i18n::bank::questions(2));

    // Quick search finds it by its id; answered, its explanation, objective,
    // video and chip show.
    app.run(|| crate::shortcuts::open_palette(true));
    app.type_into(i18n::keys::QS_TITLE, "p-0001");
    app.assert_has(i18n::ownq::KIND);
    app.tap("Pathoma · P-0001");
    app.assert_has(&q.stem);
    app.answer("Mitral regurgitation").tap(i18n::bank::CHECK);
    app.assert_has(i18n::ownq::EXPLANATION);
    app.assert_has("An apical holosystolic murmur radiating to the axilla is mitral regurgitation.");
    app.assert_has(q.objective.as_deref().unwrap());
    app.assert_has("Pathoma · P-0001");
    app.tap(i18n::bank::LEAVE);

    // Settings: the category with its count, and deleting it everywhere.
    app.tap(Screen::Settings.label());
    app.tap(i18n::settings::DATA);
    app.assert_has(i18n::ownq::TITLE);
    app.assert_has(&set);
    app.tap(i18n::ownq::DELETE);
    app.assert_has(i18n::ownq::DELETE_SURE);
    app.tap(i18n::ownq::DELETE_YES);
    app.assert_has(&i18n::ownq::deleted(2));
    assert!(Library::get().mine.get(&q.item_id()).is_none());
    assert!(crate::store::shared().own_questions().is_empty());
}

/// The JSON file again: U-1's answer moved to A, U-2 still wrong, and a new
/// U-3 on a page.
const AGAIN: &str = r#"{"questions": [
  {"id": "U-1", "category": "UWorld notes", "lecture": "cvs.L03", "stem": "Which murmur is holosystolic at the apex?",
   "options": ["Aortic stenosis", "Mitral regurgitation"], "answer": "A",
   "why": ["Right upper sternal border.", "Right. Apex, to the axilla."],
   "video": {"youtube": "Ab3_xYz-012", "title": "Murmurs"}, "tags": ["murmurs"]},
  {"id": "U-2", "category": "UWorld notes", "page": 295, "stem": "Second?", "options": ["One", "Two"], "answer": "C"},
  {"id": "U-3", "category": "UWorld notes", "page": 295, "stem": "Third,   on\n two lines?", "options": ["One", "Two"], "answer": "B"}
]}"#;

/// Adds the JSON file's good question (U-1), through the card's own `apply`.
fn add_json() {
    let review = dioxus::prelude::consume_context::<crate::store::Review>();
    let checked = check("q.json", JSON.as_bytes());
    super::import::apply(&checked, &review).unwrap();
}

fn ids(lines: &[super::report::Line]) -> Vec<&str> {
    lines.iter().map(|l| l.id.as_str()).collect()
}

#[test]
fn a_report_names_each_question_and_what_a_file_again_changes() {
    use super::report::Group;
    use steps_core::ownq::Field;

    let _app = App::with(Screen::Today, add_json);
    let lib = Library::get();
    let r = check("q.json", AGAIN.as_bytes()).report;
    assert_eq!(ids(&r.new), ["U-3"]);
    assert_eq!(ids(&r.changed), ["U-1"]);
    assert!(r.same.is_empty());
    assert_eq!(r.categories, ["UWorld notes"]);

    let u1 = &r.changed[0];
    assert_eq!((u1.answer, u1.was), ('A', Some('B')));
    assert_eq!(u1.changes, [Field::Answer]);
    assert_eq!(i18n::ownq::changed(&u1.changes, u1.was, u1.answer), "اتغيّر: الإجابة بقت A (كانت B)");
    assert!(u1.video && !u1.figure);
    assert_eq!(u1.place, lib.crumb("cvs.L03"));
    assert_eq!(u1.page, None);

    let u3 = &r.new[0];
    assert_eq!(u3.stem, "Third, on two lines?");
    assert_eq!(u3.page, Some(295));
    assert_eq!(u3.place, lib.crumb("cvs.L03"), "page 295 is in cvs.L03");
    assert_eq!((u3.answer, u3.was), ('B', None));
    assert!(u3.changes.is_empty());

    assert_eq!(r.skipped.len(), 1);
    assert!(r.skipped[0].contains("«C»"), "{:?}", r.skipped);
    // Before the import the rows to fix come first; after it, what it did.
    assert_eq!(r.first(false), Some(Group::Skipped));
    assert_eq!(r.first(true), Some(Group::New));
    // The file as it was changes nothing.
    let same = check("q.json", JSON.as_bytes()).report;
    assert_eq!(ids(&same.same), ["U-1"]);
    assert!(same.new.is_empty() && same.changed.is_empty() && same.categories.is_empty());

    let long = "word ".repeat(60);
    let cut = super::report::stem_start(&long);
    assert!(cut.ends_with('…') && cut.chars().count() <= 161, "{cut}");
}

#[test]
fn an_mh_import_previews_the_full_question_and_lists_its_batch_after_saving() {
    use super::report::Group;
    use i18n::ownq as tx;

    let mut app = App::open(Screen::Today);
    let old = JSON.replace("U-1", "MH-OLD").replace("UWorld notes", "MH");
    let old = check("old.json", old.as_bytes());
    crate::store::shared().put_own_questions(&old.questions, &[]).unwrap();

    app.tap(Screen::Settings.label());
    app.tap(i18n::settings::DATA);
    let mut batch: serde_json::Value = serde_json::from_str(JSON).unwrap();
    let imported = &mut batch["questions"][0];
    imported["category"] = "MH".into();
    imported["id"] = "MH-NEW".into();
    imported["image"] = "MH-NEW.png".into();
    imported["stem"] = format!("Which murmur? {} End of the full question.", "word ".repeat(40)).into();
    let zip = zip_of(&[("questions.json", batch.to_string().as_bytes()), ("images/MH-NEW.png", PNG)]);
    app.run(|| {
        *crate::inbox::QUESTIONS.write() =
            Some(crate::inbox::Arrived { name: "mh.zip".into(), bytes: Some(zip) })
    });
    app.wait(50);

    app.assert_has(tx::group_title(Group::Skipped, false));
    app.assert_has("«C»");
    app.tap(tx::group(Group::New, false));
    app.assert_has("MH-NEW");
    app.assert_lacks("End of the full question.");
    app.tap("MH-NEW");
    app.assert_has(tx::PREVIEW);
    app.assert_has("End of the full question.");
    app.assert_has("Mitral regurgitation");
    app.assert_has("Right. Apex, to the axilla.");
    app.assert_has(&tx::answer('B'));
    assert!(app.html().contains("data:image/png;base64,"));
    assert_eq!(crate::store::shared().own_questions().len(), 1, "preview does not save");
    app.tap("ownq-preview-close");

    app.tap(tx::APPLY);
    let summary = tx::done(1, 0, &[crate::i18n::vq::SET.into()]);
    app.tap(tx::group(Group::Skipped, true));
    app.tap(&summary);
    app.assert_has(tx::group_title(Group::New, true));
    app.assert_has("MH-NEW");
    app.assert_lacks("MH-OLD");

    app.tap("MH-NEW");
    app.assert_has(tx::PREVIEW);
    app.assert_has("End of the full question.");
    app.tap(tx::OPEN_QUESTION);
    app.assert_lacks(tx::TITLE);
    app.assert_has("Mitral regurgitation");

    // The batch survives closing Settings, and a new import clears it.
    app.tap(Screen::Settings.label());
    app.tap(i18n::settings::DATA);
    app.assert_has(tx::group_title(Group::New, true));
    app.tap(tx::AGAIN);
    app.assert_lacks(tx::group_title(Group::New, true));
    app.assert_has(tx::PICK);
}

#[test]
fn a_bank_two_categories_go_to_is_named_once() {
    let _app = App::open(Screen::Today);
    let json = r#"{"questions": [
      {"id": "A-1", "category": "MH", "lecture": "cvs.L03", "stem": "One?", "options": ["One", "Two"], "answer": "A"},
      {"id": "A-2", "category": "mh", "lecture": "cvs.L03", "stem": "Two?", "options": ["One", "Two"], "answer": "B"},
      {"id": "A-3", "category": "Pathoma", "lecture": "cvs.L03", "stem": "Three?", "options": ["One", "Two"], "answer": "B"}
    ]}"#;
    let r = check("q.json", json.as_bytes()).report;
    assert_eq!(r.categories, ["MH", "Pathoma", "mh"]);
    let mh = i18n::vq::SET.to_string();
    let pathoma = i18n::ownq::set("Pathoma");
    assert_eq!(r.sets(), [(mh.clone(), "MH".to_string()), (pathoma.clone(), "Pathoma".to_string())]);
    assert_eq!(i18n::ownq::will(3, 0, &[mh, pathoma]), "هيتضاف 3 أسئلة في «أسئلة MH» و«أسئلة Pathoma».");
}
