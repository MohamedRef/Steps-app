use super::*;

#[test]
fn screenshot_preview_does_not_publish_the_step_or_leave_a_pending_jump() {
    fn app() -> Element {
        use_hook(|| {
            let (_, lesson) = crate::content::Library::get()
                .all_lessons()
                .find(|(_, lesson)| lesson.steps.len() > 2)
                .unwrap();
            let id = lesson.id.as_str();
            use crate::learn::{AT, last};
            last::put(id, 0, false);
            let original = last::get().unwrap();
            *AT.write() = Some(1);
            assert_eq!(opening_attempt(lesson, Some(3)).at, 2);
            assert_eq!(last::get(), Some(original));
            assert!(AT.peek().is_none());
            last::set_for_test(None);
        });
        rsx! {}
    }
    VirtualDom::new(app).rebuild_in_place();
}
