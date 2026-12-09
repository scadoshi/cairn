//! A choice as separate squircle buttons, the current one lit: the trend and
//! best pickers on the counter screen and Settings' short pickers.

use dioxus::prelude::*;

/// One option: lit when `on`, calling `onclick` when pressed.
#[component]
pub fn Opt(label: String, on: bool, onclick: EventHandler<()>) -> Element {
    rsx! {
        button {
            class: if on { "opt fill sq on" } else { "opt fill sq" },
            r#type: "button",
            "aria-pressed": if on { "true" } else { "false" },
            onclick: move |_| onclick.call(()),
            "{label}"
        }
    }
}
