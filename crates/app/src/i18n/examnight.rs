//! The exam-night sheet (`crate::examnight`). Adapted from batna-app main:
//! crates/app/src/i18n/examnight.rs.
use super::count::{Noun, count};

pub const TITLE: &str = "ملخص ليلة الامتحان";
pub const LEAD: &str = "كل اللي محتاج تبص عليه قبل الامتحان في صفحة واحدة: اللي غلطت فيه، ملاحظاتك والهايلايت بتاعك، والتحشيشات والمعلومات المهمة والجداول.";
pub const COURSES: &str = "المقررات";
pub const PARTS: &str = "تعرض إيه";
pub const LECTURE: &str = "المحاضرة";
pub const ALL_LECTURES: &str = "كل المحاضرات";
pub const PRINT: &str = "اطبع أو احفظ PDF";
pub const PRINT_HINT: &str = "هتفتح شاشة الطباعة، ومنها تختار «Save as PDF» لو عايزه ملف.";
pub const PRINT_FAILED: &str = "شاشة الطباعة ما فتحتش هنا. جرّب تاني بعد شوية.";
pub const EMPTY: &str = "مفيش حاجة في الأجزاء اللي اخترتها للمقرر ده لسه.";
pub const UNVERIFIED: &str = "المحتوى لسه unverified لحد ما تراجعه، والكتاب هو الإجابة.";

pub const PART_WEAK: &str = "اللي غلطت فيه";
pub const PART_NOTES: &str = "ملاحظاتك";
pub const PART_HIGHLIGHTS: &str = "الهايلايت بتاعك";
pub const PART_HOOKS: &str = "التحشيشات والـ mnemonics";
pub const PART_KEY: &str = "المعلومات المهمة (\u{2066}high-\u{2060}yield\u{2069})";
pub const PART_TABLES: &str = "الجداول";

/// Where a highlight sits: "درس · <title>".
pub fn in_lesson(title: &str) -> String {
    format!("درس · {title}")
}

const ENTRY: Noun =
    Noun { one: "حاجة واحدة", two: "حاجتين", few: "حاجات", many: "حاجة" };

/// "120 حاجة".
pub fn entries(n: usize) -> String {
    count(n, &ENTRY)
}
