//! The play button for a goal animation, on a Settings row and on the counter
//! drawer's label.

use dioxus::prelude::*;
use dioxus_primitives::toast::consume_toast;
use orangui::{IconButton, icons};

use crate::domain::preferences::Celebration;
use crate::inbound::ui;
use crate::inbound::ui::components::celebration::{self, CelebrationHost};
use crate::screens::toast::Toast;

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
                        ui::celebrate(consume_toast(), &Toast::success(line));
                    }
                },
            }
        }
    }
}
