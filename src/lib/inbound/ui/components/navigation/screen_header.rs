//! The screen header: a back square on every screen but Home, the screen's
//! title with its `?` after it, and the menu square at the right, which
//! opens the [main menu](super::menu) drawer. The kit's `HEADER_HIDE_JS`
//! slides the bar away as the content scrolls down and back on a scroll up.

use dioxus::prelude::*;
use orangui::{IconButton, InfoButton};

use super::menu::{Menu, MenuOpen};
use crate::inbound::ui::components::icons::{BACK, MENU};
use crate::inbound::ui::router::Route;

/// The header bar titled `title`.
///
/// `hint` is the screen's hint opener, from the `ScreenHint` slot; `None`
/// leaves the `?` out. `back` is the screen's own Back, on a screen below
/// Home; without it the bar opens on the title.
#[component]
pub fn ScreenHeader(
    title: String,
    hint: Option<Callback<()>>,
    back: Option<Callback<()>>,
) -> Element {
    let route: Route = use_route();
    let mut open = use_context::<MenuOpen>().0;

    // A new route closes the menu, which slides away over the new screen.
    use_effect(use_reactive!(|route| {
        let _ = route;
        open.set(false);
    }));

    rsx! {
        header { class: "bar header-hides",
            if let Some(back) = back {
                IconButton { label: "Back", path: BACK, onclick: move |_| back.call(()) }
            }
            h1 { "{title}" }
            if let Some(hint) = hint {
                InfoButton { onclick: move |_| hint.call(()) }
            }
            IconButton { label: "Menu", path: MENU, onclick: move |_| open.set(true) }
        }
        Menu { open, route }
    }
}
