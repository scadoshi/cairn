//! A counter's step buttons: separate squircles 8px apart sharing the row,
//! big steps on the outside, so distance from the center matches magnitude
//! and the row reads without labels. With Confirm minus on, a minus asks
//! first. Home's sections and the counter screen share it.

use dioxus::prelude::*;
use orangui::{Button, ButtonVariant};

use crate::inbound::ui::components::confirm_dialog::ConfirmDialog;

/// The row's changes, left to right: `-big, -step, +step, +big`. The domain
/// rejects a big step that is not larger than the step, so no two match.
fn deltas(step: i64, big: Option<i64>) -> Vec<i64> {
    [
        big.map(i64::saturating_neg),
        Some(step.saturating_neg()),
        Some(step),
        big,
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// What pressing a button does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Press {
    /// Applies the change at once.
    Tap(i64),
    /// Asks before taking this much off.
    Ask(i64),
}

/// What pressing `delta` does: a minus asks first when `confirm_minus` is on.
fn press(delta: i64, confirm_minus: bool) -> Press {
    if delta < 0 && confirm_minus {
        Press::Ask(delta)
    } else {
        Press::Tap(delta)
    }
}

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
    let take = asking().saturating_neg();

    rsx! {
        div { class: "steps",
            for delta in deltas(step, big) {
                Button {
                    key: "{delta}",
                    variant: ButtonVariant::Action,
                    onclick: move |_| match press(delta, confirm_minus) {
                        Press::Tap(d) => on_tap.call(d),
                        Press::Ask(d) => {
                            asking.set(d);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn big_steps_sit_on_the_outside() {
        assert_eq!(deltas(5, Some(25)), [-25, -5, 5, 25]);
        assert_eq!(deltas(1, None), [-1, 1]);
    }

    #[test]
    fn a_minus_asks_only_when_confirm_minus_is_on() {
        assert_eq!(press(-5, true), Press::Ask(-5));
        assert_eq!(press(-5, false), Press::Tap(-5));
        assert_eq!(press(5, true), Press::Tap(5), "a plus never asks");
    }

    #[test]
    fn the_row_draws_signed_labels_in_order() {
        fn app() -> Element {
            rsx! {
                Steps { name: "Pull-ups", step: 5, big: Some(25), confirm_minus: false, on_tap: |_| {} }
            }
        }
        let mut dom = VirtualDom::new(app);
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        let at = ["-25", "-5", "+5", "+25"].map(|label| html.find(&format!(">{label}<")));
        assert!(at.iter().all(Option::is_some), "{html}");
        assert!(at.windows(2).all(|w| w[0] < w[1]), "{html}");
    }
}
