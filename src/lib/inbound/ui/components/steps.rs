//! A counter's step buttons: separate squircles 8px apart sharing the row,
//! big steps on the outside, so distance from the center matches magnitude
//! and the row reads without labels. With Confirm minus on, a minus asks
//! first. Home's sections and the counter screen share it.

use dioxus::prelude::*;

use crate::inbound::ui::components::alert_dialog::ConfirmDialog;

/// The row for a counter named `name`, stepping by `step` and, when it has
/// one, `big`. `on_tap` gets the signed change.
#[component]
pub fn Steps(
    name: String,
    step: i64,
    big: Option<i64>,
    confirm_minus: bool,
    on_tap: EventHandler<i64>,
) -> Element {
    let mut open = use_signal(|| false);
    // The minus waiting on the dialog.
    let mut asking = use_signal(|| step.saturating_neg());
    let deltas = [
        big.map(i64::saturating_neg),
        Some(step.saturating_neg()),
        Some(step),
        big,
    ]
    .into_iter()
    .flatten();
    let take = asking().saturating_neg();

    rsx! {
        div { class: "steps",
            for delta in deltas {
                button {
                    key: "{delta}",
                    class: "fill sq",
                    r#type: "button",
                    onclick: move |_| {
                        if delta >= 0 || !confirm_minus {
                            on_tap.call(delta);
                        } else {
                            asking.set(delta);
                            open.set(true);
                        }
                    },
                    if delta > 0 { "+{delta}" } else { "{delta}" }
                }
            }
        }
        ConfirmDialog {
            open,
            title: format!("Take {take} off {name}?"),
            body: "This subtracts from today's count.".to_string(),
            confirm_label: format!("Take {take}"),
            on_confirm: move |()| on_tap.call(asking()),
        }
    }
}
