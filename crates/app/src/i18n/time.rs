//! The study time dashboard (`stats::time`, shared `study_ui::TimeDashboard`).
//! Warm and specific; a short week is never a reproach.

use study_ui::DashText;
use study_ui::time_stats::{Change, Insight, Span};

use super::count::{ANSWER, DAY, HOUR, MINUTE, count};
use super::plan::WEEKDAYS_SHORT;

pub const TAB: &str = "وقتي";
/// Time with no lesson behind it (his own cards, older builds).
pub const NO_LESSON: &str = "من غير درس محدد";

/// A study day as "حد 7/12".
pub fn date(day: i32) -> String {
    let d = steps_core::plan::Day(day);
    let (_, m, dd) = d.ymd();
    format!("{} {dd}/{m}", WEEKDAYS_SHORT[d.weekday()])
}

/// "45 دقيقة", "ساعة و20 دقيقة", "3 ساعات".
pub fn duration(minutes: u32) -> String {
    let (h, m) = (minutes / 60, minutes % 60);
    match (h, m) {
        (0, m) => count(m, &MINUTE),
        (h, 0) => count(h, &HOUR),
        (h, m) => format!("{} و{}", count(h, &HOUR), count(m, &MINUTE)),
    }
}

/// "45د", "1س 20د".
pub fn short(minutes: u32) -> String {
    let (h, m) = (minutes / 60, minutes % 60);
    match (h, m) {
        (0, m) => format!("{m}د"),
        (h, 0) => format!("{h}س"),
        (h, m) => format!("{h}س {m}د"),
    }
}

fn hour(h: u8) -> String {
    match h % 24 {
        0 => "12ص".into(),
        h @ 1..=11 => format!("{h}ص"),
        12 => "12م".into(),
        h => format!("{}م", h - 12),
    }
}

fn before(span: Span) -> &'static str {
    match span {
        Span::Day => "امبارح",
        Span::Week => "السبع أيام اللي قبلهم",
        Span::Month => "التلاتين يوم اللي قبلهم",
    }
}

fn change(c: Change, points: bool) -> String {
    let unit = if points { " نقطة" } else { "%" };
    match c {
        Change::Up(p) => format!("+{p}{unit}"),
        Change::Down(p) => format!("−{p}{unit}"),
        Change::Same => "زي ما هو".into(),
        Change::New => "جديد".into(),
    }
}

/// Every word on the dashboard; `title` names a (course, unit) pair.
pub fn words(d: DashText, title: &dyn Fn(&str, &str) -> String) -> String {
    match d {
        DashText::SpanName => "الفترة".into(),
        DashText::Span(Span::Day) => "النهارده".into(),
        // Rolling windows, not calendar weeks and months (UX-7).
        DashText::Span(Span::Week) => "7 أيام".into(),
        DashText::Span(Span::Month) => "30 يوم".into(),
        DashText::Minutes(m) => duration(m),
        DashText::MinutesShort(m) => short(m),
        DashText::TodayTile => "ذاكرت النهارده".into(),
        DashText::TodayGoal { met: true, .. } => "وصلت لهدف النهارده".into(),
        DashText::TodayGoal { goal: 0, .. } => "مفيش هدف يومي".into(),
        DashText::TodayGoal { goal, .. } => format!("من هدف {}", duration(goal)),
        DashText::StreakTile => "سلسلة الهدف".into(),
        DashText::StreakDays(0) => "ابدأ النهارده".into(),
        DashText::StreakDays(n) => count(n, &DAY),
        DashText::StreakSub { best, next } => {
            let best = format!("أطول سلسلة: {}", if best == 0 { "لسه".into() } else { count(best, &DAY) });
            match next {
                Some(n) => format!("{best} · الجاية عند {}", count(n, &DAY)),
                None => best,
            }
        }
        DashText::HitTile => "أيام الهدف".into(),
        DashText::HitSub { met, of } => format!("{met} من {}", count(of, &DAY)),
        DashText::TotalTile(Span::Day) => "وقت النهارده كله".into(),
        DashText::TotalTile(Span::Week) => "آخر 7 أيام".into(),
        DashText::TotalTile(Span::Month) => "آخر 30 يوم".into(),
        DashText::PerDay(m) => format!("متوسط {} في يوم المذاكرة", duration(m)),
        DashText::CompareHead(span) => format!("مقارنة مع {}", before(span)),
        DashText::CompareTime => "وقت المذاكرة".into(),
        DashText::CompareDays => "أيام ذاكرت فيها".into(),
        DashText::CompareGoalDays => "أيام وصلت فيها للهدف".into(),
        DashText::CompareAccuracy => "إجاباتك الصح".into(),
        DashText::Days(n) => {
            if n == 0 {
                "0".into()
            } else {
                count(n, &DAY)
            }
        }
        DashText::Was(v) => format!("كان {v}"),
        DashText::Change { change: c, points } => change(c, points),
        DashText::DaysHead(_) => "دقايقك كل يوم".into(),
        DashText::HoursToday => "النهارده ساعة بساعة".into(),
        DashText::Lessons => "صفحات الدروس".into(),
        DashText::Answers => "إجابات".into(),
        DashText::GoalLine => "الهدف".into(),
        DashText::AccuracyRow => "نسبة الصح كل يوم".into(),
        DashText::Accuracy(a) => format!("{a}% صح"),
        DashText::Date(day) => date(day),
        DashText::Weekday(i) => WEEKDAYS_SHORT[i % 7].into(),
        DashText::DayTip { day, minutes, answers, met } => {
            let mut s = format!("{}: {}", date(day), duration(minutes));
            if answers > 0 {
                s += &format!("، {}", count(answers, &ANSWER));
            }
            if met {
                s += "، وصلت للهدف";
            }
            s
        }
        DashText::CalendarHead => "أيام الهدف في آخر 18 أسبوع".into(),
        DashText::Less => "أقل".into(),
        DashText::More => "أكتر".into(),
        DashText::HoursHead => "إمتى بتذاكر؟".into(),
        DashText::Hour(h) => hour(h),
        DashText::WeekdaysHead => "متوسط كل يوم في الأسبوع".into(),
        DashText::CoursesHead => "وقتك راح فين؟".into(),
        DashText::Answered { answers, accuracy } => match accuracy {
            Some(a) => format!("{} · {a}% صح", count(answers, &ANSWER)),
            None => count(answers, &ANSWER),
        },
        DashText::InsightsHead => "ملاحظات عليك".into(),
        DashText::Insight(i) => insight(i, title),
        DashText::Close => "اقفل".into(),
        DashText::Empty => "لسه مفيش مذاكرة متسجلة في الفترة دي. أول درس تفتحه هيظهر هنا.".into(),
        DashText::OpenHint => "افتح".into(),
    }
}

fn insight(i: Insight, title: &dyn Fn(&str, &str) -> String) -> String {
    match i {
        Insight::GoalMet { minutes } => format!("وصلت لهدف النهارده ({}). شغل حلو!", duration(minutes)),
        Insight::GoalLeft { minutes } => format!("فاضل {} وتوصل لهدف النهارده.", duration(minutes)),
        Insight::Milestone { days } => format!("{} ورا بعض وانت واصل لهدفك. كمّل كده!", count(days, &DAY)),
        Insight::Record { minutes } => {
            format!("النهارده أطول يوم مذاكرة ليك لحد دلوقتي: {}.", duration(minutes))
        }
        Insight::Welcome => "منوّر تاني! كل دقيقة النهارده بتفرق.".into(),
        Insight::More { span, pct } => format!("ذاكرت أكتر بـ{pct}% من {}.", before(span)),
        Insight::Less { span, pct } => {
            format!("الوقت أقل بـ{pct}% من {}. جلسة قصيرة النهارده ترجّعك للإيقاع.", before(span))
        }
        Insight::HitRate { span, pct } => format!(
            "وصلت لهدفك في {pct}% من {}.",
            if span == Span::Month { "آخر 30 يوم" } else { "آخر 7 أيام" }
        ),
        Insight::BestHour { hour: h } => {
            format!("أكتر وقت بتذاكر فيه من {} لـ{}. خلّي فيه الحاجات التقيلة.", hour(h), hour((h + 2) % 24))
        }
        Insight::BestWeekday { weekday } => {
            format!("يوم الـ{} أكتر يوم بتذاكر فيه.", WEEKDAYS_SHORT[weekday % 7])
        }
        Insight::LongerDaysSharper { long, short } => {
            format!("في الأيام اللي وصلت فيها للهدف إجاباتك {long}% صح، وفي الأيام الأقصر {short}%.")
        }
        // The title is English: isolated, so «لـ» and the full stop stay put in RTL.
        Insight::Focus { course, unit, pct } => {
            format!("{pct}% من وقتك راح لـ\u{2068}{}\u{2069}.", title(&course, &unit))
        }
        Insight::RestUsed => "خدت يوم الراحة بتاع الأسبوع، وهدف النهارده يكمّل سلسلتك.".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durations_read_the_egyptian_way() {
        assert_eq!(duration(1), "دقيقة");
        assert_eq!(duration(45), "45 دقيقة");
        assert_eq!(duration(60), "ساعة");
        assert_eq!(duration(80), "ساعة و20 دقيقة");
        assert_eq!(duration(185), "3 ساعات و5 دقايق");
        assert_eq!(short(80), "1س 20د");
        assert_eq!(hour(0), "12ص");
        assert_eq!(hour(21), "9م");
    }

    #[test]
    fn focus_titles_are_isolated_and_windows_are_rolling() {
        let line = insight(Insight::Focus { course: "cvs".into(), unit: String::new(), pct: 40 }, &|_, _| {
            "Cardiovascular".into()
        });
        assert_eq!(line, "40% من وقتك راح لـ\u{2068}Cardiovascular\u{2069}.");
        let hit = insight(Insight::HitRate { span: Span::Week, pct: 40 }, &|_, _| String::new());
        assert!(hit.contains("آخر 7 أيام"), "{hit}");
        let sub = words(DashText::StreakSub { best: 4, next: Some(7) }, &|_, _| String::new());
        assert!(sub.ends_with("الجاية عند 7 أيام"), "{sub}");
    }
}
