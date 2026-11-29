//! Reader integration adapted from batna-app main: crates/app/src/learn/player/context_progress.rs.

use dioxus::prelude::*;
use study_ui::LessonContext;

use crate::content::Library;
use crate::i18n::learn as tx;

#[component]
pub(super) fn ContextProgress(lesson_id: String) -> Element {
    let mut today = use_signal(|| false);
    let Some(file) = Library::get().lessons.get(super::super::lecture_of(&lesson_id)) else { return rsx! {} };
    let Some(index) = file.lessons.iter().position(|lesson| lesson.id == lesson_id) else { return rsx! {} };
    let total = file.lessons.len();
    let position = tx::reader_lesson_position(index + 1, total);
    let (scope, next, counts) = if today() {
        (tx::READER_TODAY, tx::READER_LECTURE, crate::plan::today_lesson_progress())
    } else {
        let done = file.lessons.iter().filter(|lesson| super::super::mark(&lesson.id).is_some()).count();
        (tx::READER_LECTURE, tx::READER_TODAY, Some((done, total)))
    };
    let detail = counts.map_or_else(
        || tx::READER_NO_ASSIGNMENTS.to_owned(),
        |(done, total)| tx::reader_lessons_left(total.saturating_sub(done)),
    );
    let label = tx::reader_progress_label(&position, scope, counts, &detail, next);
    rsx! {
        LessonContext {
            position,
            scope: scope.to_owned(),
            counts,
            detail,
            label,
            today: today(),
            on_switch: move |_| today.toggle(),
        }
    }
}
