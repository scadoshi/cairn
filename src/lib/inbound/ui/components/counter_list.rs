//! The counter list, the main body of the home screen: each counter is a
//! full-width section of the feed, its name with a pencil after it, its goal
//! chips, its figures as rows biggest first, and its step buttons. Tapping
//! the name, chips or figures opens the counter, so that handler sits on that
//! region and never competes with the buttons.
//!
//! A section draws the row it is handed and reads nothing from the store; its
//! taps go to Home's model (`screens::home`), which decides what they do.

use chrono::Datelike;
use dioxus::prelude::*;
use orangui::icons::EditIcon;

use crate::domain::counter::{self, CounterId, format};
use crate::inbound::ui::components::alert_dialog::ConfirmDialog;
use crate::inbound::ui::components::reveal::Reveal;
use crate::inbound::ui::components::stats::{self, Num, Stat, StatRows};
use crate::inbound::ui::{self, use_prefs};
use crate::screens::home::Row;

/// Every row as a card, in the order given.
#[component]
pub fn CounterList(
    rows: Vec<Row>,
    on_tap: EventHandler<(CounterId, i64)>,
    on_open: EventHandler<i64>,
    on_edit: EventHandler<CounterId>,
) -> Element {
    rsx! {
        for row in rows {
            CounterCard {
                key: "{row.counter().id.0}",
                on_tap: {
                    let id = row.counter().id;
                    move |delta: i64| on_tap.call((id, delta))
                },
                on_open: move |id: i64| on_open.call(id),
                on_edit: {
                    let id = row.counter().id;
                    move |()| on_edit.call(id)
                },
                row,
            }
        }
    }
}

/// One counter on the home list: name, pencil and goal chips up top, the
/// figures, and the step buttons that adjust today's count.
#[component]
fn CounterCard(
    row: Row,
    on_tap: EventHandler<i64>,
    on_open: EventHandler<i64>,
    on_edit: EventHandler<()>,
) -> Element {
    let counter = row.counter().clone();
    let prefs = use_prefs()();
    let shown = ui::shown_day();
    let summary = counter::stats::summarize_with(row.entries(), counter.goal, shown, &prefs);
    let id = counter.id;
    let step = i64::from(counter.step.get());
    let confirm_minus = prefs.confirm_minus;
    let days = counter::stats::days_in_year(shown.year());
    // `None` once the day is done, so the tag has two states and no zero.
    let left_today = counter
        .goal
        .map(|g| counter::stats::remaining_today(g, summary.today, days))
        .filter(|left| *left > 0);
    // The same question asked of the year rather than of an average day:
    // what today needs given how far ahead or behind the total is. Only
    // shown when it disagrees with the flat one, which is the only time it
    // says anything the tag beside it does not.
    let pace_today = summary
        .this_year
        .pace
        .as_ref()
        .map(|p| counter::stats::pace_remaining_today(p, summary.today))
        .filter(|left| *left > 0 && Some(*left) != left_today);
    let big = counter.big_step.map(|b| i64::from(b.get()));
    let mut confirm_open = use_signal(|| false);
    let mut confirm_big = use_signal(|| false);
    let bump = on_tap;

    // Big on the outside: distance from the center matching magnitude is
    // what makes the row readable without labels.
    let steps = [
        big.map(i64::saturating_neg),
        Some(step.saturating_neg()),
        Some(step),
        big,
    ]
    .into_iter()
    .flatten();

    rsx! {
        Reveal { class: "item counter",
            div { class: "card-tap", role: "button", onclick: move |_| on_open.call(id.0),
                div { class: "head",
                    h2 { "{counter.name}" }
                    button {
                        class: "btn-icon fill sq",
                        r#type: "button",
                        aria_label: "Edit",
                        onclick: move |evt| {
                            evt.stop_propagation();
                            on_edit.call(());
                        },
                        EditIcon {}
                    }
                }
                if let Some(g) = counter.goal {
                    div { class: "chips",
                        for part in g.parts(days) {
                            span { class: "stat-chip stat-chip-p4", "{part}" }
                        }
                        // Red until the day's share is logged, green after.
                        if let Some(left) = left_today {
                            span { class: "stat-chip stat-chip-error", Num { text: format::thousands(left) } " to go" }
                        } else {
                            span { class: "stat-chip stat-chip-success", "goal met" }
                        }
                        if let Some(left) = pace_today {
                            span { class: "stat-chip stat-chip-muted", Num { text: format::thousands(left) } " to pace" }
                        }
                    }
                }
                StatRows {
                    rows: vec![
                        Stat::new("lifetime", format::compact(summary.lifetime)),
                        Stat::new("this year", format::compact(summary.this_year.total))
                            .with(format!("{}/day", stats::rate(summary.this_year.per_day))),
                        Stat::new("today", format::compact(summary.today)),
                    ],
                }
            }
            div { class: "steps",
                for delta in steps {
                    button {
                        key: "{delta}",
                        class: "fill sq",
                        r#type: "button",
                        onclick: move |_| {
                            if delta >= 0 || !confirm_minus {
                                bump.call(delta);
                            } else if Some(delta.saturating_neg()) == big {
                                confirm_big.set(true);
                            } else {
                                confirm_open.set(true);
                            }
                        },
                        if delta > 0 { "+{delta}" } else { "{delta}" }
                    }
                }
            }
            if let Some(big) = big {
                ConfirmDialog {
                    open: confirm_big,
                    title: format!("Take {big} off {}?", counter.name),
                    body: "This subtracts from today's count.".to_string(),
                    confirm_label: format!("Take {big}"),
                    on_confirm: move |()| bump.call(-big),
                }
            }
            ConfirmDialog {
                open: confirm_open,
                title: format!("Take {step} off {}?", counter.name),
                body: "This subtracts from today's count.".to_string(),
                confirm_label: format!("Take {step}"),
                on_confirm: move |()| bump.call(-step),
            }
        }
    }
}
