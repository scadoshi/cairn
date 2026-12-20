//! Home's own brand header, like zwipe's Home: the title at the left, then
//! its `?` and the screen's buttons after it. Every screen below Home draws
//! the kit's `PageHeader` instead.

use dioxus::prelude::*;

/// Home's header bar titled `title`, with `buttons` after the title.
#[component]
pub fn HomeHeader(title: String, buttons: Element) -> Element {
    rsx! {
        header { class: "bar header-hides",
            h1 { "{title}" }
            {buttons}
        }
    }
}
