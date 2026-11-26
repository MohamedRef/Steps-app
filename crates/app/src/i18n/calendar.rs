// Date and activity labels for the study calendar.
pub const TITLE: &str = "تقويم المذاكرة";
pub const PREVIOUS: &str = "الشهر اللي فات";
pub const NEXT: &str = "الشهر الجاي";
pub const PREVIOUS_WEEK: &str = "الأسبوع اللي فات";
pub const NEXT_WEEK: &str = "الأسبوع الجاي";
pub const TODAY: &str = "النهارده";
pub const PLANNED: &str = "مخطط";
pub const COMPLETED: &str = "اتعمل";
pub const EXAM: &str = "الامتحان";
pub const EXAM_DAY: &str = " · يوم الامتحان";
pub const ASSIGNED: &str = "الدروس المقررة";
pub const FINISHED: &str = "الدروس اللي خلصت";

pub fn cell(date: &str, phase: &str, assigned: usize, done: usize, reviewed: u32) -> String {
    let focus = if phase.is_empty() { String::new() } else { format!(" · {phase}") };
    format!("{date}{focus} · {assigned} دروس مقررة · {done} دروس خلصت · {reviewed} إجابات")
}

pub fn practice(minutes: u32, reviews: u32) -> String {
    format!("{minutes} د للمراجعة وحل الأسئلة · {reviews} مراجعة متوقعة")
}

pub fn actual(done: usize, answers: u32) -> String {
    format!("{done} دروس خلصت · {answers} إجابات متسجّلة")
}

pub fn over_budget(minutes: u32) -> String {
    format!("الخطة محتاجة {minutes} دقيقة إضافية للدروس قبل أيام المراجعة.")
}
