//! The small `?` square after a title or heading, which opens what that
//! screen or section shows.

use dioxus::prelude::*;

/// The `?` for `about` (read as "About {about}"), calling `onclick`.
#[component]
pub fn Help(about: String, onclick: EventHandler<()>) -> Element {
    rsx! {
        button {
            class: "help fill sq",
            r#type: "button",
            aria_label: "About {about}",
            onclick: move |_| onclick.call(()),
            "?"
        }
    }
}
