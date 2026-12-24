// Date and activity labels for the study calendar.
pub const TITLE: &str = "تقويم المذاكرة";
pub const PREVIOUS: &str = "الشهر اللي فات";
pub const NEXT: &str = "الشهر الجاي";
pub const TODAY: &str = "النهارده";
pub const PLANNED: &str = "مخطط";
pub const COMPLETED: &str = "اتعمل";
pub const EXAM: &str = "الامتحان";
pub const EXAM_DAY: &str = " · يوم الامتحان";
pub const ASSIGNED: &str = "الدروس المقررة";
pub const FINISHED: &str = "الدروس اللي خلصت";

use super::count::{ANSWER, LESSON, MINUTE, REVIEW, count};

pub fn cell(date: &str, phase: &str, assigned: usize, done: usize, reviewed: u32) -> String {
    let focus = if phase.is_empty() { String::new() } else { format!(" · {phase}") };
    let (assigned, done, reviewed) =
        (count(assigned, &LESSON), count(done, &LESSON), count(reviewed, &ANSWER));
    format!("{date}{focus} · مقرر {assigned} · خلص {done} · {reviewed}")
}

pub fn practice(minutes: u32, reviews: u32) -> String {
    format!("{} للمراجعة وحل الأسئلة · متوقع {}", super::time::short(minutes), count(reviews, &REVIEW))
}

pub fn actual(done: usize, answers: u32) -> String {
    format!("خلص {} · اتسجّل {}", count(done, &LESSON), count(answers, &ANSWER))
}

pub fn over_budget(minutes: u32) -> String {
    format!("الخطة محتاجة {} زيادة للدروس قبل أيام المراجعة.", count(minutes, &MINUTE))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calendar_labels_read_as_sentences() {
        // Counts agree with their noun (Batna issue #1541).
        assert_eq!(cell("2027-01-20", "", 2, 1, 30), "2027-01-20 · مقرر درسين · خلص درس واحد · 30 إجابة");
        assert_eq!(cell("2027-01-20", "", 5, 11, 3), "2027-01-20 · مقرر 5 دروس · خلص 11 درس · 3 إجابات");
        assert!(cell("2027-01-20", "مراجعة", 0, 0, 0).starts_with("2027-01-20 · مراجعة · "));
        assert_eq!(practice(40, 12), "40 د للمراجعة وحل الأسئلة · متوقع 12 مراجعة");
        assert_eq!(actual(3, 25), "خلص 3 دروس · اتسجّل 25 إجابة");
        assert!(over_budget(90).contains("90 دقيقة"));
        assert!(over_budget(5).contains("5 دقايق"));
    }
}
