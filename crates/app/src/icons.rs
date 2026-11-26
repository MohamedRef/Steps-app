//! Small stroke icons, drawn inline so they follow `currentColor`.
// adapted from batna-app main: crates/app/src/icons.rs

use dioxus::prelude::*;

use crate::Screen;

/// The path for each screen's nav icon (24×24, stroked).
pub fn nav_path(screen: Screen) -> &'static str {
    match screen {
        // sun over a horizon
        Screen::Today => "M4 18h16M7 18a5 5 0 0 1 10 0M12 6V4M5.6 9.6 4.2 8.2M18.4 9.6l1.4-1.4",
        // a light bulb: understanding first
        Screen::Learn => {
            "M9 18h6M10 21h4M12 3a6 6 0 0 0-3.5 10.9c.6.5 1 1.2 1 2.1h5c0-.9.4-1.6 1-2.1A6 6 0 0 0 12 3z"
        }
        // two stacked review cards
        Screen::Study => {
            "M8 4h10a2 2 0 0 1 2 2v10M6 8h9a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2v-8a2 2 0 0 1 2-2z"
        }
        // a list of answer choices, the second one ticked
        Screen::Bank => "M4 6h.01M4 12l1.5 1.5L8 11M4 18h.01M10 6h10M11 12h9M10 18h10",
        // a calculator: the screen holds equation drills (#748)
        Screen::Cases => {
            "M7 3h10a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2zM9 7h6M9 12h.01M12 12h.01M15 12h.01M9 16h.01M12 16h.01M15 16h.01"
        }
        // microphone
        Screen::Oral => "M9 4a3 3 0 0 1 6 0v7a3 3 0 0 1-6 0zM5 11a7 7 0 0 0 14 0M12 18v3M9 21h6",
        // three bars on a baseline
        Screen::Stats => "M4 20h16M7 16v-5M12 16V6M17 16v-8",
        Screen::Settings => GEAR,
    }
}

/// Settings: a cog with eight teeth.
const GEAR: &str = "M12 9a3 3 0 1 0 0 6 3 3 0 1 0 0-6zM10.6 3h2.8l.5 2.3 1.7.9 2.2-.8 1.4 2.4-1.7 1.6v1.9l1.7 1.6-1.4 2.4-2.2-.8-1.7.9-.5 2.3h-2.8l-.5-2.3-1.7-.9-2.2.8-1.4-2.4 1.7-1.6v-1.9L4.8 7.8l1.4-2.4 2.2.8 1.7-.9z";

/// More: three dots in a row.
pub fn more() -> Element {
    stroke(
        "M4 12a1.5 1.5 0 1 0 3 0 1.5 1.5 0 1 0-3 0zM10.5 12a1.5 1.5 0 1 0 3 0 1.5 1.5 0 1 0-3 0zM17 12a1.5 1.5 0 1 0 3 0 1.5 1.5 0 1 0-3 0z",
    )
}

pub fn nav(screen: Screen) -> Element {
    stroke(nav_path(screen))
}

fn stroke(d: &'static str) -> Element {
    rsx! {
        svg {
            class: "icon",
            width: "22",
            height: "22",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.8",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            path { d }
        }
    }
}

/// An open book: the lesson view toggle (pages) and References.
const OPEN_BOOK: &str = "M3 6c3-1 6-1 9 1 3-2 6-2 9-1v12c-3-1-6-1-9 1-3-2-6-2-9-1zM12 7v12";

/// Lesson view toggle: an open book (pages).
pub fn book() -> Element {
    stroke(OPEN_BOOK)
}

/// References (More, the rail): the same open book.
pub fn references() -> Element {
    stroke(OPEN_BOOK)
}

/// Focus mode on: four corners pulled out (the screen widens).
pub fn focus_enter() -> Element {
    stroke("M4 9V4h5M15 4h5v5M20 15v5h-5M9 20H4v-5")
}

/// Focus mode off: four corners pulled in (back to the sidebar).
pub fn focus_leave() -> Element {
    stroke("M9 4v5H4M20 9h-5V4M15 20v-5h5M4 15h5v5")
}

/// Go to a page: a page with an arrow into it, so it doesn't look like
/// References' book beside it (UX #303).
pub fn go_page() -> Element {
    stroke("M6 3h8l4 4v14H6zM14 3v4h4M9 14h6M12.5 11.5 15 14l-2.5 2.5")
}

/// The abbreviations dictionary: "A" over "Z" with a line between.
pub fn abbreviations() -> Element {
    stroke("M4 11l3-7 3 7M5.3 8h3.4M14 4h6l-6 7h6M4 15h16M7 20h10")
}

/// The UWorld QID lookup: a hash sign.
pub fn uworld() -> Element {
    stroke("M9 3L7 21M17 3l-2 18M4 8.5h16M3 15.5h16")
}

/// The MH question bank (its videos): a play button in a frame.
pub fn mh() -> Element {
    stroke("M4 5h16v14H4zM10 9l5 3-5 3z")
}

/// The course map: a graduation cap.
pub fn courses() -> Element {
    stroke("M2 9l10-5 10 5-10 5zM6 11v5c0 1.5 2.7 3 6 3s6-1.5 6-3v-5M22 9v6")
}

/// Opens a list below: a chevron pointing down.
pub fn caret_down() -> Element {
    stroke("M6 9l6 6 6-6")
}

/// A new card: a card with a plus.
pub fn add_card() -> Element {
    stroke("M5 5h14a1 1 0 0 1 1 1v12a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1zM12 9v6M9 12h6")
}

/// His notes: a page with a pencil across its corner.
pub fn notes() -> Element {
    stroke("M5 3h10l4 4v5M5 3v18h7M8 8h6M8 12h5M14 21l1-3 5-5 2 2-5 5z")
}

/// Lesson view toggle: stacked cards (steps).
pub fn steps() -> Element {
    stroke("M5 8h14v11H5zM7 5h10M9 2.5h6")
}

/// A magnifier, for search fields.
pub fn search() -> Element {
    stroke("M10.5 4a6.5 6.5 0 1 0 0 13 6.5 6.5 0 0 0 0-13zM15.5 15.5 20 20")
}

/// A Settings section's icon, by its id (`settings::Section::id`).
pub fn section(id: &str) -> Element {
    stroke(match id {
        // A card stack: review.
        "study" => "M5 8h14v11H5zM7 5h10M9 2.5h6",
        "reminders" => "M6 16V11a6 6 0 0 1 12 0v5l1.5 2h-15zM10 20.5a2 2 0 0 0 4 0",
        "sync" => "M7 18a4.5 4.5 0 0 1-.5-8.97A6 6 0 0 1 18 9.5a4 4 0 0 1-1 8.5z",
        "look" => {
            "M12 3a9 9 0 1 0 0 18c1.2 0 1.8-.9 1.4-2l-.4-1a1.6 1.6 0 0 1 1.5-2.2H17a4 4 0 0 0 4-4C21 6.5 17 3 12 3zM7.5 11.5h.01M10 7.5h.01M15 7.5h.01"
        }
        "tablet" => "M6 3h12a1 1 0 0 1 1 1v16a1 1 0 0 1-1 1H6a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1zM11 18h2",
        "mac" => "M3 6h18v11H3zM6 9.5h1M9.5 9.5h1M13 9.5h1M16.5 9.5h1M7.5 13.5h9",
        "data" => {
            "M3 6.5a1.5 1.5 0 0 1 1.5-1.5H9l2 2h8.5A1.5 1.5 0 0 1 21 8.5v9a1.5 1.5 0 0 1-1.5 1.5h-15A1.5 1.5 0 0 1 3 17.5z"
        }
        "updates" => "M12 4v11M7.5 10.5 12 15l4.5-4.5M5 19.5h14",
        _ => "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 11v5M12 8h.01",
    })
}

/// A page-turn arrow. The app is right to left, so "next" points left.
pub fn chevron(next: bool) -> Element {
    stroke(if next { "M15 5l-7 7 7 7" } else { "M9 5l7 7-7 7" })
}

/// Steps' own mark for the welcome and Today: a stair climbing to the summit
/// dot, so the app never borrows Batna's pulse line.
pub fn summit() -> Element {
    stroke("M3 19h4v-4h4v-4h4V7h3M20.5 4.5h.01")
}

/// "Go" on a start button. The app is right to left, so it points left.
pub fn arrow_go() -> Element {
    stroke("M19 12H5M11 6l-6 6 6 6")
}

/// View switcher: cards in a grid.
pub fn layout_cards() -> Element {
    stroke("M4.5 4.5h6v6h-6zM13.5 4.5h6v6h-6zM4.5 13.5h6v6h-6zM13.5 13.5h6v6h-6z")
}

/// View switcher: rows with a second line.
pub fn layout_list() -> Element {
    stroke("M4.5 5h4v4h-4zM11.5 6h8M11.5 8.5h5M4.5 15h4v4h-4zM11.5 16h8M11.5 18.5h5")
}

/// View switcher: one line per item.
pub fn layout_compact() -> Element {
    stroke("M4.5 5h15M4.5 9.67h15M4.5 14.33h15M4.5 19h15")
}

/// The order of a list: an arrow down beside shorter and shorter lines.
pub fn sort() -> Element {
    stroke("M7 4.5v15M4 16.5l3 3 3-3M13 6.5h7M13 11.5h5M13 16.5h3")
}

/// A tick, for a finished lesson.
pub fn check() -> Element {
    stroke("M5 12.5l4.5 4.5L19 7.5")
}

/// A circular arrow: load again.
pub fn refresh() -> Element {
    stroke("M19.5 12a7.5 7.5 0 1 1-2.2-5.3M19.5 4.5v4h-4")
}

/// A mark on a question in a paper: a flag on its pole.
pub fn flag() -> Element {
    stroke("M5 21V4M5 4h11l-2 4 2 4H5")
}

/// A paper's clock: a stopwatch.
pub fn clock() -> Element {
    stroke("M12 5a8 8 0 1 0 0 16 8 8 0 1 0 0-16zM12 9v4l2 2M9 2h6")
}

/// A paper's questions at a glance (its navigator): four squares.
pub fn grid() -> Element {
    stroke("M4 4h6v6H4zM14 4h6v6h-6zM4 14h6v6H4zM14 14h6v6h-6z")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_screen_has_a_path_of_drawing_commands() {
        for s in [Screen::NAV.as_slice(), &[Screen::Settings]].concat() {
            let d = nav_path(s);
            assert!(d.starts_with('M'), "{s:?}");
            assert!(d.chars().all(|c| "MmLlHhVvCcSsQqTtAaZz0123456789.,- ".contains(c)), "{s:?}: {d}");
        }
    }
}
