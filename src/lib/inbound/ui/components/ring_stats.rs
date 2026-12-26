//! A counter's ring block, on Home and the counter screen: its goal's rings
//! with the figures beside them, each read against its ring's full fill. With
//! no goal, the figures alone.

use chrono::Datelike;
use dioxus::prelude::*;

use crate::domain::counter::rings::{self, Period};
use crate::domain::counter::stats::{self, Summary};
use crate::domain::counter::{Counter, DayCount, format};
use crate::inbound::ui::components::progress_rings::{ProgressRings, RingKey};
use crate::inbound::ui::components::stat_rows::{NothingLogged, Num, OverTotal};
use crate::inbound::ui::{self, use_prefs};

/// The periods each counter shows, innermost ring and first figure first.
pub(crate) const SHOWN: [Period; 3] = [Period::Day, Period::Month, Period::Year];

/// The rings and figures of `counter`, then the lifetime figure when
/// `lifetime`. Until anything is logged, one muted line stands in for the
/// figures.
#[component]
pub fn RingStats(
    counter: Counter,
    entries: Vec<DayCount>,
    summary: Summary,
    lifetime: bool,
) -> Element {
    let prefs = use_prefs()();
    let shown = ui::shown_day();
    let days = stats::days_in_year(shown.year());
    let ring_list = counter.goal.map(|g| {
        let year_target = summary
            .this_year
            .pace
            .as_ref()
            .map_or_else(|| g.yearly(days), |p| p.goal);
        rings::rings(&entries, g, year_target, shown, &prefs, &SHOWN)
    });
    // Each figure reads against its ring's full fill, "4/10"; with no goal,
    // and so no ring, or with nothing left to ask, it is the plain count.
    let figures = SHOWN.iter().map(|&p| {
        let count = rings::period_count(&entries, p, shown, &prefs);
        let ring = ring_list
            .as_ref()
            .and_then(|l| l.iter().find(|r| r.period == p));
        let key = match ring {
            Some(r) if r.is_met() => format!("ring-key ring-{} ring-met", p.key()),
            Some(_) => format!("ring-key ring-{}", p.key()),
            None => String::new(),
        };
        let total = ring
            .filter(|r| r.target > 0)
            .map(|r| format!("/{}", format::thousands(r.target)));
        (p, format::thousands(count), total, key)
    });

    rsx! {
        div { class: "ring-stats",
            if let Some(list) = ring_list.as_ref() {
                ProgressRings { rings: list.clone(), shape: prefs.ring_shape }
            }
            if !summary.has_logged() {
                NothingLogged {}
            } else {
                div { class: if ring_list.is_some() { "ring-figures ring-grid" } else { "ring-figures" },
                    for (period, text, total, key) in figures {
                        div { class: "ring-figure",
                            span { class: "small muted",
                                if !key.is_empty() {
                                    RingKey { class: key, shape: prefs.ring_shape }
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
                    if lifetime {
                        div { class: "ring-figure",
                            span { class: "small muted", "lifetime" }
                            b { Num { text: format::thousands(summary.lifetime) } }
                        }
                    }
                }
            }
        }
    }
}
