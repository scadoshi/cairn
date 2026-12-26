//! The counter list, the main body of the home screen: each counter is a
//! full-width section of the feed, its name, its goal chips, its figures as
//! rows biggest first, and its step buttons. At the right of the name line
//! sit a pencil that edits the counter and the button that opens it; the rest
//! of the section is not a tap target.
//!
//! A section draws the row it is handed and reads nothing from the store; its
//! taps go to Home's model (`screens::home`), which decides what they do.

use dioxus::prelude::*;
use orangui::{IconButton, icons};

use crate::domain::counter::{self, CounterId};
use crate::inbound::ui::components::goal_chips::StandingChips;
use crate::inbound::ui::components::reveal::Reveal;
use crate::inbound::ui::components::ring_stats::RingStats;
use crate::inbound::ui::components::stat_rows::NothingLogged;
use crate::inbound::ui::components::steps::Steps;
use crate::inbound::ui::{self, use_prefs};
use crate::screens::home::Row;

/// Every row as a section, in the order given.
#[component]
pub fn CounterList(
    rows: Vec<Row>,
    on_tap: EventHandler<(CounterId, i64)>,
    on_open: EventHandler<i64>,
    on_edit: EventHandler<CounterId>,
) -> Element {
    rsx! {
        div { class: "counter-list",
            for row in rows {
                CounterSection {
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
}

/// One counter on the home list: name, pencil and goal chips up top, the
/// figures, and the step buttons that adjust today's count. A goal's chips
/// show from the first day; until anything is logged, one muted line stands
/// in for the figures, beside the goal's empty rings.
#[component]
fn CounterSection(
    row: Row,
    on_tap: EventHandler<i64>,
    on_open: EventHandler<i64>,
    on_edit: EventHandler<()>,
) -> Element {
    let counter = row.counter().clone();
    let prefs = use_prefs()();
    let shown = ui::shown_day();
    let summary = counter::stats::summarize_since(
        row.entries(),
        counter.goal,
        counter.created_on,
        shown,
        &prefs,
    );
    let id = counter.id;
    let step = i64::from(counter.step.get());
    let confirm_minus = prefs.confirm_minus;
    let big = counter.big_step.map(|b| i64::from(b.get()));
    let bump = on_tap;

    rsx! {
        Reveal { class: "item",
            div { class: "h",
                h2 { "{counter.name}" }
                IconButton { label: "Edit", path: icons::PENCIL, onclick: move |_| on_edit.call(()) }
                IconButton { label: "Open", path: icons::ARROW_RIGHT, onclick: move |_| on_open.call(id.0) }
            }
            if let Some(goal) = counter.goal {
                StandingChips { goal, summary: summary.clone() }
            }
            if !summary.has_logged() && counter.goal.is_none() {
                NothingLogged {}
            } else {
                RingStats { counter: counter.clone(), entries: row.entries().to_vec(), summary, lifetime: true }
            }
            Steps { name: counter.name.to_string(), step, big, confirm_minus, on_tap: bump }
        }
    }
}
