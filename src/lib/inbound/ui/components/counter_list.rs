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

use crate::domain::counter::rings::{self, Period};
use crate::domain::counter::{self, CounterId, format};
use crate::inbound::ui::components::goal_chips::GoalChips;
use crate::inbound::ui::components::progress_rings::ProgressRings;
use crate::inbound::ui::components::reveal::Reveal;
use crate::inbound::ui::components::stat_rows::{NothingLogged, Num, OverTotal};
use crate::inbound::ui::components::steps::Steps;
use crate::inbound::ui::{self, use_prefs};
use crate::screens::home::Row;

/// The periods each counter shows, innermost ring and first figure first.
const SHOWN: [Period; 3] = [Period::Day, Period::Month, Period::Year];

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
    let year_target = |g: counter::Goal| {
        summary
            .this_year
            .pace
            .as_ref()
            .map_or_else(|| g.yearly(days), |p| p.goal)
    };
    let ring_list = counter
        .goal
        .map(|g| rings::rings(row.entries(), g, year_target(g), shown, &prefs, &SHOWN));
    // Each figure reads against its ring's full fill, "4/10"; with no goal,
    // and so no ring, it is the plain count.
    let figures = SHOWN.iter().map(|&p| {
        let count = rings::period_count(row.entries(), p, shown, &prefs);
        let ring = ring_list
            .as_ref()
            .and_then(|l| l.iter().find(|r| r.period == p));
        let key = match ring {
            Some(r) if r.is_met() => format!("ring-key ring-{} ring-met", p.key()),
            Some(_) => format!("ring-key ring-{}", p.key()),
            None => String::new(),
        };
        let total = ring.map(|r| format!("/{}", format::thousands(r.target)));
        (p, format::thousands(count), total, key)
    });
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
            if !summary.has_logged() && ring_list.is_none() {
                NothingLogged {}
            } else {
                div { class: "ring-stats",
                    if let Some(list) = ring_list.as_ref() {
                        ProgressRings { rings: list.clone() }
                    }
                    if !summary.has_logged() {
                        NothingLogged {}
                    } else {
                    div { class: if ring_list.is_some() { "ring-figures ring-grid" } else { "ring-figures" },
                        for (period, text, total, key) in figures {
                            div { class: "ring-figure",
                                span { class: "small muted",
                                    if !key.is_empty() {
                                        svg { class: "{key}", view_box: "0 0 2 2", "aria-hidden": "true",
                                            circle { cx: "1", cy: "1", r: "1" }
                                        }
                                    }
                                    "{period.label()}"
                                }
                                if let Some(total) = total {
                                    OverTotal { count: text, total, tone: None }
                                } else {
                                    b { Num { text } }
                                }
                            }
                        }
                        div { class: "ring-figure",
                            span { class: "small muted", "lifetime" }
                            b { Num { text: format::thousands(summary.lifetime) } }
                        }
                    }
                    }
                }
            }
            Steps { name: counter.name.to_string(), step, big, confirm_minus, on_tap: bump }
        }
    }
}
