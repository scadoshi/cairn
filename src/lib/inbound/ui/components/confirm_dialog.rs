//! Confirmation for destructive actions: orangui's `AlertDialog` with a
//! Cancel and a danger confirm, drawn by the app-root dialog host so the dim
//! covers the whole screen.

use std::time::Duration;

use dioxus::core::Task;
use dioxus::prelude::*;
use orangui::{ActionButton, AlertDialog, DialogAction};

/// A yes/no dialog. `open` is host-owned so the caller keeps the state that
/// drives it. With `wait_secs` above zero the confirm stays disabled for that
/// many seconds after each open, counting them down on its label, while
/// Cancel works throughout.
#[component]
pub fn ConfirmDialog(
    open: Signal<bool>,
    /// Dialog heading.
    title: String,
    /// What the action will do, in plain words, where the title leaves it unsaid.
    body: Option<String>,
    /// Label for the destructive button.
    confirm_label: String,
    on_confirm: EventHandler<()>,
    /// Seconds the confirm waits before it can be pressed.
    #[props(default)]
    wait_secs: u8,
) -> Element {
    let mut left = use_signal(|| 0u8);
    let mut ticker: Signal<Option<Task>> = use_signal(|| None);
    use_effect(move || {
        let shown = open();
        if let Some(task) = ticker.take() {
            task.cancel();
        }
        if !shown || wait_secs == 0 {
            left.set(0);
            return;
        }
        left.set(wait_secs);
        ticker.set(Some(spawn(async move {
            while *left.peek() > 0 {
                tokio::time::sleep(Duration::from_secs(1)).await;
                let next = left.peek().saturating_sub(1);
                left.set(next);
            }
        })));
    });

    let label = {
        let confirm_label = confirm_label.clone();
        use_memo(move || countdown_label(&confirm_label, left()))
    };
    let waiting = use_memo(move || left() > 0);
    let confirm = ActionButton::new(confirm_label)
        .danger()
        .live_label(label)
        .disabled(waiting)
        .on_click(move || on_confirm.call(()));

    rsx! {
        AlertDialog {
            open,
            title,
            actions: vec![DialogAction::Dismiss("Cancel".into()), confirm.into()],
            if let Some(body) = body {
                p { "{body}" }
            }
        }
    }
}

/// The confirm's label: `label` alone once it can be pressed, with the
/// seconds still to wait after it until then.
fn countdown_label(label: &str, left: u8) -> String {
    match left {
        0 => label.to_owned(),
        n => format!("{label} ({n})"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_label_counts_down_then_reads_plain() {
        assert_eq!(countdown_label("Delete", 3), "Delete (3)");
        assert_eq!(countdown_label("Delete", 1), "Delete (1)");
        assert_eq!(countdown_label("Delete", 0), "Delete");
    }
}
