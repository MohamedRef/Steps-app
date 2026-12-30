//! Final review on Today (Mohamed, 2026-12-26): from 21 days before the
//! exam, no new lessons, only review of what matters most. And the three
//! weakest topics card. Adapted from batna-app main: crates/app/src/i18n/final_review.rs.

use super::count::{DAY, MISTAKE, Noun, count};

const WEAK_SPOT: Noun = Noun {
    one: "نقطة ضعف واحدة", two: "نقطتين ضعف", few: "نقط ضعف", many: "نقطة ضعف"
};

pub const TITLE: &str = "المراجعة النهائية";
pub const BODY: &str = "مفيش دروس جديدة للمواد دي لحد الامتحان. النهارده لغلطاتك والحاجات الضعيفة والـ \u{2066}high-\u{2060}yield\u{2069}، والمادة اللي امتحانها أقرب الأول.";
pub const START: &str = "ابدأ المراجعة النهائية";
pub const EMPTY: &str = "لسه مفيش غلطات ولا حاجات ضعيفة ولا \u{2066}high-\u{2060}yield\u{2069} تتراجع في المواد دي. المستحق العادي كفاية النهارده.";
pub const HINT: &str =
    "جلسة على غلطاتك والحاجات الضعيفة والـ \u{2066}high-\u{2060}yield\u{2069}، المادة الأقرب الأول";
/// Everything the session would bring was answered today.
pub const DONE_TODAY: &str = "خلّصت المراجعة النهائية بتاعة النهارده، برافو! اللي راجعته هيرجعلك بكرة.";

/// The exam line: "الامتحان بعد 9 أيام".
pub fn course_line(days_left: i32) -> String {
    match days_left {
        0 => "الامتحان النهارده. بالتوفيق!".to_string(),
        1 => "الامتحان بكرة".to_string(),
        n => format!("الامتحان بعد {}", count(n, &DAY)),
    }
}

/// What the session holds: "غلطتين · 5 نقط ضعف · 12 high-yield". «high-yield» is
/// one left-to-right run that never breaks at its hyphen (adapted from
/// batna-app main: crates/app/src/i18n/plan.rs, #1385).
pub fn mix(mistakes: usize, weak: usize, high_yield: usize) -> Vec<String> {
    let mut out = Vec::new();
    if mistakes > 0 {
        out.push(count(mistakes, &MISTAKE));
    }
    if weak > 0 {
        out.push(count(weak, &WEAK_SPOT));
    }
    if high_yield > 0 {
        out.push(format!("{high_yield} \u{2066}high-\u{2060}yield\u{2069}"));
    }
    out
}

// The weakest topics card.
/// "أضعف 3 مواضيع عندك", or fewer while there are fewer to tell.
pub fn weak_head(n: usize) -> String {
    match n {
        1 => "أضعف موضوع عندك".to_owned(),
        n => format!("أضعف {} عندك", count(n, &super::count::TOPIC)),
    }
}
pub const WEAK_HINT: &str = "كل موضوع بيفتح جلسة عليه هو بس";
