//! The counter list, the main body of the home screen: each counter is a
//! full-width section of the feed, its name with a pencil after it, its goal
//! chips, its figures as rows biggest first, and its step buttons. The open
//! button at the right of the name line opens the counter; the rest of the
//! section is not a tap target.
//!
//! A section draws the row it is handed and reads nothing from the store; its
//! taps go to Home's model (`screens::home`), which decides what they do.

use chrono::Datelike;
use dioxus::prelude::*;
use orangui::{IconButton, icons};

use crate::domain::counter::{self, CounterId, format};
use crate::inbound::ui::components::goal_chips::GoalChips;
use crate::inbound::ui::components::reveal::Reveal;
use crate::inbound::ui::components::stat_rows::{self, NothingLogged, Num, Stat, StatRows};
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
/// in for the figures.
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
    let bump = on_tap;

    rsx! {
        Reveal { class: "item",
            div { class: "h",
                h2 { "{counter.name}" }
                IconButton { label: "Edit", path: icons::PENCIL, onclick: move |_| on_edit.call(()) }
                IconButton { label: "Open", path: icons::ARROW_RIGHT, onclick: move |_| on_open.call(id.0) }
            }
            if let Some(goal) = counter.goal {
                GoalChips { goal, days, target: summary.this_year.pace.as_ref().map(|p| p.goal),
                    // Progress until the day's share is logged, green after.
                    if let Some(left) = left_today {
                        span { class: "stat-chip stat-chip-progress", Num { text: format::thousands(left) } " to go" }
                    } else {
                        span { class: "stat-chip stat-chip-success", "goal met" }
                    }
                    if let Some(left) = pace_today {
                        span { class: "stat-chip stat-chip-warning", Num { text: format::thousands(left) } " to pace" }
                    }
                }
            }
            if !summary.has_logged() {
                NothingLogged {}
            } else {
                StatRows {
                    rows: vec![
                        Stat::new("lifetime", format::compact(summary.lifetime)),
                        Stat::new("this year", format::compact(summary.this_year.total))
                            .with_extra(format!("{}/day", stat_rows::rate(summary.this_year.per_day))),
                        Stat::new("today", format::compact(summary.today)),
                    ],
                }
            }
            Steps { name: counter.name.to_string(), step, big, confirm_minus, on_tap: bump }
        }
    }
}
