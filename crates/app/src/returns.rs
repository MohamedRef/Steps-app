//! "Back to where I was" (Mohamed, 2026-11-29; adapted from batna-app main: crates/app/src/returns.rs): a link inside a lesson, a
//! review card, a question or a case («اشرحهولي», a book page, a lecture,
//! a calculator) leaves the spot he was on; the page it opens shows one bar
//! that goes straight back there, the lesson step or the card as he left it.
//!
//! The order of spots is `study_shell::ReturnTrail` and the bar is
//! `study_ui::ReturnBar`, shared with Batna and Kabar. This file says what a
//! spot is in Batna, how to read the current one and how to reopen it.
//!
//! Only spots with progress in them are kept: a lesson he is part-way
//! through, a review session, a question paper, an open case or a lecture
//! page. A jump from a list (Today, the lessons list) needs no way back
//! beyond the usual navigation.
//!
//! The bar stays out of the way while a timed block runs, and never
//! offers a review session or a paper that has ended.

use std::cell::Cell;

use dioxus::prelude::*;
use study_shell::ReturnTrail;

use crate::content::Library;
use crate::i18n::returns as tx;
use crate::{Screen, Ui};

/// A place a jump can come back to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Spot {
    /// A lesson open in the player at this step (0-based), and the screen
    /// its × goes back to, which reopening it must not change.
    Lesson { id: String, step: usize, from: Screen },
    /// Lecture pages (the last one on top) open over a screen.
    Page { stack: Vec<String>, on: Screen },
    /// A case open on the Cases screen.
    Case(String),
    /// A screen holding a session in progress (Study, Bank).
    Screen(Screen),
}

static TRAIL: GlobalSignal<ReturnTrail<Spot>> = Signal::global(ReturnTrail::new);

thread_local! {
    /// Set while a return reopens its spot, so reopening is not a new jump.
    static RETURNING: Cell<bool> = const { Cell::new(false) };
}

/// The spot he is on now, if it is one worth coming back to.
pub fn here(ui: Ui) -> Option<Spot> {
    let screen = *ui.screen.peek();
    if let Some((stack, on)) = crate::lecture::spot(screen) {
        return Some(Spot::Page { stack, on });
    }
    match screen {
        Screen::Learn => {
            crate::learn::spot().map(|(id, step)| Spot::Lesson { id, step, from: crate::learn::from() })
        }
        // A summary is a finished session: nothing to come back to.
        Screen::Study if crate::study::running() => Some(Spot::Screen(Screen::Study)),
        Screen::Bank if crate::bank::in_paper() => Some(Spot::Screen(Screen::Bank)),
        Screen::Cases => crate::case::spot().map(Spot::Case),
        _ => None,
    }
}

/// Call before a jump moves away: remembers where he is, when that is a
/// spot worth coming back to. Reopening a spot from the bar is not a jump.
pub fn leave(ui: Ui) {
    if RETURNING.get() {
        return;
    }
    let Some(spot) = here(ui) else { return };
    TRAIL.write().leave(spot);
}

/// Goes back to the latest spot; the one before it is offered next.
pub fn go_back(ui: Ui) {
    let Some(spot) = TRAIL.write().take() else { return };
    RETURNING.set(true);
    reopen(ui, spot);
    RETURNING.set(false);
}

fn reopen(mut ui: Ui, spot: Spot) {
    crate::gopage::close();
    match spot {
        Spot::Lesson { id, step, from } => {
            crate::lecture::close_all();
            crate::learn::open_at(ui, &id, step);
            // Opening from the screen he jumped to would make × go there.
            crate::learn::set_from(from);
        }
        Spot::Page { stack, on } => {
            ui.screen.set(on);
            crate::lecture::reopen(stack, on);
        }
        Spot::Case(case) => {
            crate::lecture::close_all();
            crate::case::reopen(ui, case);
        }
        Spot::Screen(screen) => {
            crate::lecture::close_all();
            ui.screen.set(screen);
        }
    }
}

/// What the bar calls the spot.
fn place(spot: &Spot) -> String {
    let lib = Library::get();
    match spot {
        Spot::Lesson { id, step, .. } => match lib.lesson(id) {
            Some((_, l)) => format!("{} · {}", l.title, crate::i18n::learn::step_of(step + 1, l.steps.len())),
            None => id.clone(),
        },
        Spot::Page { stack, .. } => match stack.last().map(String::as_str) {
            Some(crate::lecture::REFERENCES) => tx::REFERENCES.to_string(),
            // A tool's page (notes, exam night, the dictionary) by its name,
            // never its id.
            Some(id) => match crate::more::TOOLS.iter().find(|t| t.page == Some(id)) {
                Some(tool) => tool.label.to_string(),
                None => lib.title(id).to_string(),
            },
            None => String::new(),
        },
        Spot::Case(case) => crate::case::spot_title(case)
            .map_or_else(|| tx::CASE.to_string(), |t| format!("{} · {t}", tx::CASE)),
        Spot::Screen(Screen::Bank) => tx::BANK.to_string(),
        Spot::Screen(Screen::Study) => tx::STUDY.to_string(),
        Spot::Screen(screen) => screen.label().to_string(),
    }
}

/// Whether the spot can still be reopened as it was: a review session
/// that ended or a paper that was closed is gone.
fn live(spot: &Spot) -> bool {
    match spot {
        Spot::Screen(Screen::Study) => crate::study::running(),
        Spot::Screen(Screen::Bank) => crate::bank::in_paper(),
        _ => true,
    }
}

/// A timed block on show: the bar would only push its question down.
fn busy(now: Option<&Spot>) -> bool {
    matches!(now, Some(Spot::Screen(Screen::Bank))) && crate::bank::running()
}

/// The bar, first in the scrolling content. It shows while a spot waits,
/// and goes once he is back on it however he got there.
#[component]
pub fn ReturnBar() -> Element {
    let ui = use_context::<Ui>();
    // Re-read on every move: the screen, an open lesson's step, a page.
    let screen = *ui.screen.read();
    let _ = crate::learn::spot_rev();
    let _ = crate::lecture::shown(screen);
    let now = here(ui);
    let top = TRAIL.read().top().cloned();
    let arrived = matches!((&top, &now), (Some(t), Some(n)) if t == n);
    let stale = top.as_ref().is_some_and(|t| !live(t));
    use_effect(use_reactive!(|arrived, stale| {
        if stale {
            let mut trail = TRAIL.write();
            while trail.top().is_some_and(|t| !live(t)) {
                trail.take();
            }
        }
        if arrived {
            let now = here(ui);
            if let Some(now) = now {
                TRAIL.write().arrived(&now);
            }
        }
    }));
    let Some(spot) = top.filter(|_| !arrived && !stale && !busy(now.as_ref())) else {
        return rsx! {};
    };
    rsx! {
        style { {study_ui::RETURN_BAR_CSS} }
        study_ui::ReturnBar {
            label: tx::BACK,
            place: place(&spot),
            dismiss: tx::DISMISS,
            on_return: move |_| go_back(ui),
            on_dismiss: move |_| TRAIL.write().clear(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_spot_is_named_the_way_he_knows_it() {
        let lib = Library::get();
        let (lecture, lesson) = lib.all_lessons().next().expect("a lesson");
        let named = place(&Spot::Lesson { id: lesson.id.clone(), step: 0, from: Screen::Today });
        assert!(named.starts_with(lesson.title.as_str()), "{named}");
        assert!(named.ends_with(&crate::i18n::learn::step_of(1, lesson.steps.len())), "{named}");
        let page = Spot::Page { stack: vec![lecture.to_string()], on: Screen::Bank };
        assert_eq!(place(&page), lib.title(lecture));
        let refs = Spot::Page { stack: vec![crate::lecture::REFERENCES.into()], on: Screen::Today };
        assert_eq!(place(&refs), tx::REFERENCES);
        // Tool pages go by the name the rail gives them, never their id.
        for (page, name) in [
            (crate::notes::PAGE, crate::i18n::notes::LIST_TITLE),
            (crate::examnight::PAGE, crate::i18n::examnight::TITLE),
            (crate::abbrdict::PAGE, crate::i18n::abbr::DICT_TITLE),
        ] {
            let spot = Spot::Page { stack: vec![page.into()], on: Screen::Today };
            assert_eq!(place(&spot), name);
        }
        assert_eq!(place(&Spot::Screen(Screen::Study)), tx::STUDY);
        assert_eq!(place(&Spot::Screen(Screen::Bank)), tx::BANK);
        assert_eq!(place(&Spot::Screen(Screen::Oral)), Screen::Oral.label());
        assert_eq!(place(&Spot::Case("nope.L1.x".into())), tx::CASE);
        assert_eq!(
            place(&Spot::Lesson { id: "nope.L1.x".into(), step: 0, from: Screen::Today }),
            "nope.L1.x"
        );
    }
}
