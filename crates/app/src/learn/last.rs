//! The place he was at last, on any of his devices: the lesson and step on
//! show, or the lesson he just finished. Kept in the synced setting
//! [`KEY`] (last writer wins) and pushed at once, so Today's lesson button
//! on another device opens the same spot (`study_lesson_scheduler::LastPlace`).
//! Adapted from batna-app main: crates/app/src/learn/last.rs.

use steps_core::assignments::LastPlace;

use crate::content::Library;

/// The synced setting holding [`LastPlace::encode`].
#[cfg_attr(test, allow(dead_code))]
pub const KEY: &str = "study.last";

/// Bumped when the place changes here or a sync lands, so Today re-reads it.
static REV: dioxus::prelude::GlobalSignal<u64> = dioxus::prelude::Signal::global(|| 0);

/// Re-reads the place (after a sync or a restore).
pub fn reload() {
    *REV.write() += 1;
}

/// The last place, from any device.
pub fn get() -> Option<LastPlace> {
    let _ = REV();
    let text = read()?;
    LastPlace::decode(&text)
}

/// Records that he is at `step` of lesson `id` (or finished it). Repeating
/// the place he is already at writes nothing.
pub fn put(id: &str, step: usize, finished: bool) {
    let old = get();
    if old.as_ref().is_some_and(|o| o.lesson == id && o.step == step && o.finished == finished) {
        return;
    }
    let place = LastPlace { lesson: id.to_owned(), step, finished, at_ms: crate::store::now_ms() };
    match write(&place.encode()) {
        Ok(()) => {
            reload();
            crate::cloud::push_now();
        }
        Err(e) => crate::diag::report!("saving the last place {id} failed: {e}"),
    }
}

#[cfg(not(test))]
fn read() -> Option<String> {
    crate::store::shared().setting(KEY)
}

#[cfg(not(test))]
fn write(text: &str) -> crate::store::Result<()> {
    crate::store::shared().put_setting(KEY, &text)
}

// Tests share one store across threads; each test thread keeps its own
// place, so a lesson one test leaves open never steers another's Today.
#[cfg(test)]
thread_local! {
    static PLACE: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
fn read() -> Option<String> {
    PLACE.with_borrow(Clone::clone)
}

#[cfg(test)]
fn write(text: &str) -> crate::store::Result<()> {
    PLACE.set(Some(text.to_owned()));
    Ok(())
}

#[cfg(test)]
pub fn set_for_test(text: Option<&str>) {
    PLACE.set(text.map(str::to_owned));
}

/// Whether `id` still stands part-way: a lesson in this build he hasn't
/// finished (on any device) since.
pub fn unfinished(id: &str) -> bool {
    Library::get().lesson(id).is_some() && super::mark(id).is_none()
}

/// The lesson he left part-way, if any: Today's button reopens it at its
/// saved step.
pub fn left_part_way() -> Option<&'static steps_core::lesson::Lesson> {
    let place = get().filter(|p| !p.finished && unfinished(&p.lesson))?;
    Library::get().lesson(&place.lesson).map(|(_, l)| l)
}

#[cfg(test)]
mod tests {
    use super::*;
    use dioxus::prelude::*;

    fn run(f: fn()) {
        fn app() -> Element {
            let f = use_context::<fn()>();
            use_hook(f);
            rsx! {}
        }
        let mut dom = VirtualDom::new(app).with_root_context(f);
        dom.rebuild_in_place();
    }

    #[test]
    fn a_place_is_kept_once_and_read_back() {
        run(|| {
            let (_, lesson) = Library::get().all_lessons().next().unwrap();
            let id = lesson.id.as_str();
            set_for_test(None);
            assert_eq!(left_part_way(), None);
            put(id, 2, false);
            let first = get().unwrap();
            assert_eq!((first.lesson.as_str(), first.step, first.finished), (id, 2, false));
            assert_eq!(left_part_way().map(|l| l.id.as_str()), Some(id));
            put(id, 2, false);
            assert_eq!(get().unwrap().at_ms, first.at_ms, "the same place isn't written again");
            put(id, 3, true);
            assert!(get().unwrap().finished);
            assert_eq!(left_part_way(), None, "a finished lesson isn't reopened");
            // A lesson this build doesn't have, or text it can't read: nothing.
            set_for_test(Some("1|1|0|0|zz.L99.lesson1"));
            assert_eq!(left_part_way(), None);
            set_for_test(Some("9|x"));
            assert_eq!(get(), None);
            set_for_test(None);
        });
    }
}
