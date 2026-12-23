//! The play button for a goal animation, on a Settings row and on the counter
//! drawer's label.

use dioxus::prelude::*;
use dioxus_primitives::toast::{ToastOptions, consume_toast};
use orangui::{IconButton, icons};

use crate::domain::preferences::Celebration;
use crate::inbound::ui::TOAST_LIFE;
use crate::inbound::ui::components::celebration::{self, CelebrationHost};

/// Plays `picked` as a goal would, saying and all, so a pick can be seen
/// before a goal is met. Random steps through its rotation on each tap.
#[component]
pub(crate) fn TestButton(picked: Celebration) -> Element {
    rsx! {
        span { class: "btn-test",
            IconButton {
                label: "Test",
                path: icons::PLAY,
                disabled: picked == Celebration::Off,
                onclick: move |_| {
                    let host = consume_context::<CelebrationHost>();
                    if let Some(line) = celebration::celebrate(host, picked) {
                        consume_toast().success(line, ToastOptions::default().duration(TOAST_LIFE));
                    }
                },
            }
        }
    }
}
