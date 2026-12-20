//! The small `?` after a Settings row's label, which opens what that row
//! does. It is the kit's `?` (its `info-button` look and size) named for its
//! row, "About Theme", where the kit's `InfoButton` reads "What is this?" on
//! every row alike.

use dioxus::prelude::*;

/// The `?` for `about` (read as "About {about}"), calling `onclick`.
#[component]
pub fn Help(about: String, onclick: EventHandler<()>) -> Element {
    rsx! {
        button {
            class: "info-button",
            r#type: "button",
            aria_label: "About {about}",
            onclick: move |_| onclick.call(()),
            "?"
        }
    }
}
