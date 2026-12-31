//! The screen header: the screen's title with its `?` and its more options
//! dots after it, and the menu square at the right, which opens the
//! [main menu](super::menu) drawer. It is the kit's `PageHeader` on every screen,
//! with a back square in front on each one below Home.
//! The kit's `HEADER_HIDE_JS` slides the bar away as the content scrolls down
//! and back on a scroll up.

use dioxus::prelude::*;
use orangui::icons::CHEVRON_LEFT;
use orangui::{IconButton, InfoButton, MoreMenu, MoreMenuItem, PageHeader};

use super::menu::{Menu, MenuOpen};
use crate::inbound::ui::components::icons::MENU;
use crate::inbound::ui::router::Route;

/// The header bar titled `title`.
///
/// `hint` is the screen's hint opener, from the `ScreenHint` slot; `None`
/// leaves the `?` out. `more` is the screen's own more options, from the
/// `ScreenMenu` slot, drawn as the kit's dots menu; empty leaves the dots
/// out. `back` is the screen's own Back, on a screen below Home; without it
/// the bar opens on the title.
#[component]
pub fn ScreenHeader(
    title: String,
    hint: Option<Callback<()>>,
    more: Vec<MoreMenuItem>,
    back: Option<Callback<()>>,
) -> Element {
    let route: Route = use_route();
    let mut open = use_context::<MenuOpen>().0;

    // A new route closes the menu, which slides away over the new screen.
    use_effect(use_reactive!(|route| {
        let _ = route;
        open.set(false);
    }));

    let buttons = rsx! {
        if let Some(hint) = hint {
            InfoButton { onclick: move |_| hint.call(()) }
        }
        if !more.is_empty() {
            MoreMenu { id: "screen-more", items: more }
        }
        IconButton { label: "Menu", path: MENU, onclick: move |_| open.set(true) }
    };

    rsx! {
        // The kit's HEADER_HIDE_JS hides a `.header-hides` child of the
        // screen, and PageHeader takes no class, so a bar holds it.
        div { class: "bar header-hides",
            PageHeader {
                title,
                leading: rsx! {
                    if let Some(back) = back {
                        IconButton { label: "Back", path: CHEVRON_LEFT, onclick: move |_| back.call(()) }
                    }
                },
                trailing: buttons,
            }
        }
        Menu { open, route }
    }
}
