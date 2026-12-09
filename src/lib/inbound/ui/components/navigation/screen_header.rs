//! The screen header: a back square on every screen but Home, the screen's
//! title with its `?` after it, and the menu square at the right, which
//! opens the [main menu](super::menu) drawer. `header_float.js` marks the
//! bar floating once the content scrolls under it.

use dioxus::prelude::*;
use orangui::icons::DockIcon;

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
        header { class: "bar",
            if let Some(back) = back {
                button {
                    class: "nav-sq fill sq",
                    r#type: "button",
                    aria_label: "Back",
                    onclick: move |_| back.call(()),
                    DockIcon { path: BACK }
                }
            }
            h1 { "{title}" }
            if let Some(hint) = hint {
                button {
                    class: "help fill sq",
                    r#type: "button",
                    aria_label: "About this screen",
                    onclick: move |_| hint.call(()),
                    "?"
                }
            }
            button {
                class: "nav-sq fill sq end",
                r#type: "button",
                aria_label: "Menu",
                onclick: move |_| open.set(true),
                DockIcon { path: MENU }
            }
        }
        Menu { open, route }
    }
}
