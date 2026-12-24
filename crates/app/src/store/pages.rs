//! First Aid pages Mohamed marked read, and whether new items wait for
//! them (feature list A2). Synced settings, last-writer-wins:
//!
//! - `pages.<lecture>`: that lecture's read pages as ranges (`[[290, 294]]`),
//!   one key per lecture, so two devices marking pages offline lose each
//!   other's marks only within one lecture. Before 2026-12-24 the key was
//!   per course (`pages.<course>`); such a key is still read, and the first
//!   mark in that course moves it to lecture keys and deletes it. The limit
//!   left: two devices marking pages of the same lecture offline, or an
//!   older build still writing its course key, keep only the later write;
//! - `study.page_gate`: `true`/`false` once he sets the switch. Until he
//!   does, the gate is on as soon as any page is marked read, so a fresh
//!   install still starts new cards from page one.

use std::collections::BTreeMap;

use steps_core::pages::PagesRead;

use super::Store;
use crate::content::Library;

pub const KEY: &str = "pages.";
pub const GATE_KEY: &str = "study.page_gate";

/// The stored pages of one lecture or one course, by its setting key's
/// suffix (`cvs.L04`, or a course id from before lecture keys).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Pages {
    by_key: BTreeMap<String, PagesRead>,
    all: PagesRead,
    gate: Option<bool>,
}

impl Pages {
    pub fn load(store: &Store) -> Self {
        let by_key: BTreeMap<String, PagesRead> = store
            .settings_with_prefix::<PagesRead>(KEY)
            .into_iter()
            .filter_map(|(k, v)| Some((k.strip_prefix(KEY)?.to_string(), v)))
            .collect();
        Self::new(by_key, store.setting(GATE_KEY))
    }

    fn new(by_key: BTreeMap<String, PagesRead>, gate: Option<bool>) -> Self {
        let mut all = PagesRead::default();
        for p in by_key.values() {
            all.extend(p);
        }
        Self { by_key, all, gate }
    }

    /// Every page read, all courses.
    pub fn all(&self) -> &PagesRead {
        &self.all
    }

    /// The switch in Settings: his choice, else on once a page is read.
    pub fn gate_on(&self) -> bool {
        self.gate.unwrap_or(!self.all.is_empty())
    }

    /// What the composer gets: the pages when the gate is on.
    pub fn gate(&self) -> Option<&PagesRead> {
        self.gate_on().then_some(&self.all)
    }

    pub fn with_gate(&self, on: bool) -> Self {
        Self { gate: Some(on), ..self.clone() }
    }

    /// Marks `first..=last` read or unread. Each lecture the range touches
    /// takes its own pages into its own key; pages outside every lecture are
    /// ignored. A course key from before lecture keys is split into its
    /// lectures and dropped. Returns the keys to write (suffix after
    /// [`KEY`]), `None` for one to delete.
    pub fn set(&self, lib: &Library, first: u32, last: u32, read: bool) -> Vec<(String, Option<PagesRead>)> {
        let (first, last) = (first.min(last), first.max(last));
        let mut changed: BTreeMap<String, Option<PagesRead>> = BTreeMap::new();
        let lecture_pages =
            |e: &steps_core::content::IndexEntry| PagesRead::from(self.all.within(e.pages[0], e.pages[1]));
        for e in &lib.index.lectures {
            let (lo, hi) = (first.max(e.pages[0]), last.min(e.pages[1]));
            if lo > hi {
                continue;
            }
            let course = steps_core::program::course_of(&e.id);
            if self.by_key.contains_key(course) && !changed.contains_key(course) {
                changed.insert(course.to_string(), None);
                for other in
                    lib.index.lectures.iter().filter(|o| steps_core::program::course_of(&o.id) == course)
                {
                    changed.entry(other.id.clone()).or_insert_with(|| Some(lecture_pages(other)));
                }
            }
            let pages = changed.entry(e.id.clone()).or_insert_with(|| Some(lecture_pages(e)));
            let pages = pages.get_or_insert_with(PagesRead::default);
            if read {
                pages.mark(lo, hi);
            } else {
                pages.unmark(lo, hi);
            }
        }
        changed.retain(|k, p| match (self.by_key.get(k), p) {
            (old, Some(p)) => old.map_or(!p.is_empty(), |old| old != p),
            (old, None) => old.is_some(),
        });
        // Deletes last: a course key goes only once its lectures are written.
        let mut out: Vec<_> = changed.into_iter().collect();
        out.sort_by_key(|(_, p)| p.is_none());
        out
    }

    /// These pages with one key written (`Some`) or deleted (`None`).
    pub fn with_key(&self, key: &str, pages: Option<PagesRead>) -> Self {
        let mut by_key = self.by_key.clone();
        match pages {
            Some(p) => by_key.insert(key.to_string(), p),
            None => by_key.remove(key),
        };
        Self::new(by_key, self.gate)
    }

    #[cfg(test)]
    pub fn with_course(&self, course: &str, pages: PagesRead) -> Self {
        self.with_key(course, Some(pages))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gate_follows_the_switch_else_any_page_read() {
        let none = Pages::default();
        assert!(!none.gate_on() && none.gate().is_none());
        let read = none.with_course("cvs", PagesRead::from(vec![[290, 291]]));
        assert!(read.gate_on());
        assert_eq!(read.gate().unwrap().ranges(), &[[290, 291]]);
        assert!(read.with_gate(false).gate().is_none());
        assert!(none.with_gate(true).gate().is_some_and(PagesRead::is_empty));
    }

    #[test]
    fn courses_union_into_all() {
        let p = Pages::default()
            .with_course("cvs", PagesRead::from(vec![[290, 291]]))
            .with_course("bio", PagesRead::from(vec![[33, 34]]));
        assert_eq!(p.all().ranges(), &[[33, 34], [290, 291]]);
    }

    #[test]
    fn a_range_splits_into_its_lectures() {
        let lib = Library::get();
        let mut lectures = lib.index.lectures.iter();
        let a = lectures.next().unwrap();
        let next_course = lectures
            .find(|e| steps_core::program::course_of(&e.id) != steps_core::program::course_of(&a.id))
            .unwrap();
        let p = Pages::default();
        let changed = p.set(lib, a.pages[0], a.pages[0], true);
        assert_eq!(changed.len(), 1);
        assert_eq!(changed[0].0, a.id);
        assert!(changed[0].1.as_ref().unwrap().contains(a.pages[0]));
        // Unmarking a page never read changes nothing.
        assert!(p.set(lib, a.pages[0], a.pages[0], false).is_empty());
        // A range across two courses writes both.
        let both = p.set(lib, a.pages[1], next_course.pages[0], true);
        assert!(both.len() >= 2, "{both:?}");
        // Unmarking takes the page back out.
        let p = p.with_key(&changed[0].0, changed[0].1.clone());
        let back = p.set(lib, a.pages[0], a.pages[0], false);
        assert_eq!(back.len(), 1);
        assert!(back[0].1.as_ref().unwrap().is_empty());
    }

    /// Two lectures of one course, each with pages of its own.
    fn two_lectures(lib: &Library) -> (&steps_core::content::IndexEntry, &steps_core::content::IndexEntry) {
        let l = &lib.index.lectures;
        l.iter()
            .zip(l.iter().skip(1))
            .find(|(a, b)| {
                steps_core::program::course_of(&a.id) == steps_core::program::course_of(&b.id)
                    && a.pages[1] < b.pages[0]
            })
            .expect("two lectures of one course")
    }

    #[test]
    fn two_devices_marking_two_lectures_offline_keep_both() {
        // Each lecture is its own key, so neither write replaces the other.
        let lib = Library::get();
        let (a, b) = two_lectures(lib);
        let phone = Pages::default().set(lib, a.pages[0], a.pages[0], true);
        let tablet = Pages::default().set(lib, b.pages[0], b.pages[0], true);
        assert_ne!(phone[0].0, tablet[0].0);
        let synced = Pages::default()
            .with_key(&phone[0].0, phone[0].1.clone())
            .with_key(&tablet[0].0, tablet[0].1.clone());
        assert!(synced.all().contains(a.pages[0]) && synced.all().contains(b.pages[0]));
    }

    #[test]
    fn a_course_key_from_before_moves_to_its_lectures() {
        let lib = Library::get();
        let (a, b) = two_lectures(lib);
        let course = steps_core::program::course_of(&a.id);
        let old = Pages::default().with_course(course, PagesRead::from(vec![[a.pages[0], a.pages[0]]]));
        assert!(old.all().contains(a.pages[0]), "still read");
        let writes = old.set(lib, b.pages[0], b.pages[0], true);
        assert_eq!(writes.last(), Some(&(course.to_string(), None)), "the course key goes, last");
        let mut now = old.clone();
        for (k, p) in writes {
            now = now.with_key(&k, p);
        }
        assert!(now.all().contains(a.pages[0]) && now.all().contains(b.pages[0]));
        // Unmarking now really takes the old page out.
        let back = now.set(lib, a.pages[0], a.pages[0], false);
        for (k, p) in back {
            now = now.with_key(&k, p);
        }
        assert!(!now.all().contains(a.pages[0]));
    }
}
