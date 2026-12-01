use super::count::{LESSON, MINUTE, count};

pub const MORE: &str = "باقي الدروس";
pub const DONE: &str = "خلصته";
pub const PART: &str = "جزء من الدرس";
/// The short unit after a lesson card's minutes badge («40 د»).
pub const MINUTE_UNIT: &str = "د";
/// A plan day with no new lessons in it (self-assessment, catch-up, rest).
pub const NONE_TODAY: &str = "مفيش دروس جديدة في اليوم ده";

pub fn remaining(lessons: u32, minutes: u32) -> String {
    if lessons == 0 {
        return "خلّصت الدروس".to_owned();
    }
    format!("باقي {} · {}", count(lessons, &LESSON), count(minutes, &MINUTE))
}

pub fn reference(slides: bool, start: u32, end: u32) -> String {
    let unit = if slides { "سلايد" } else { "ص" };
    if start == end { format!("{unit} {start}") } else { format!("{unit} \u{2066}{start}–{end}\u{2069}") }
}
