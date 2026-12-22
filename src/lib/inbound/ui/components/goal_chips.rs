//! A goal's read-only chips: its rate per period ("10k/year", "27.4/day"),
//! then whatever the caller adds after them, such as Home's "40 to go".
//! For a counter made this year the year chip is its own target
//! ("1,840 this year"), the one its remaining counts down from.

use chrono::Datelike;
use dioxus::prelude::*;

use crate::domain::counter::stats::{self, Summary};
use crate::domain::counter::{Goal, format};
use crate::inbound::ui;
use crate::inbound::ui::components::stat_rows::Num;

/// The chips for `goal` over a year of `days`, then `children`. `target`
/// is this year's target from the counter's pace, when it has one.
#[component]
pub fn GoalChips(
    goal: Goal,
    days: u32,
    #[props(default)] target: Option<u32>,
    children: Element,
) -> Element {
    let parts = match target {
        Some(t) => goal.parts_toward(days, t),
        None => goal.parts(days),
    };
    rsx! {
        div { class: "chips",
            for part in parts {
                span { class: "stat-chip stat-chip-info", "{part}" }
            }
            {children}
        }
    }
}

/// The goal's chips with where the counter stands: what is left of today or
/// goal met, then how far the year is behind, when it is.
#[component]
pub fn StandingChips(goal: Goal, summary: Summary) -> Element {
    let days = stats::days_in_year(ui::shown_day().year());
    // `None` once the day is done, so the tag has two states and no zero.
    let left_today =
        Some(stats::remaining_today(goal, summary.today, days)).filter(|left| *left > 0);
    let pace = summary.this_year.pace.as_ref();
    // How far the year is behind the goal's line. `None` on the line or ahead
    // of it; a met day leaves it standing.
    let behind = pace
        .filter(|p| p.delta < 0)
        .map(|p| format::thousands_i64(p.delta.saturating_abs()));
    rsx! {
        GoalChips { goal, days, target: pace.map(|p| p.goal),
            // Progress until the day's share is logged, green after.
            if let Some(left) = left_today {
                span { class: "stat-chip stat-chip-progress", Num { text: format::thousands(left) } " to go" }
            } else {
                span { class: "stat-chip stat-chip-success", "goal met" }
            }
            if let Some(text) = behind {
                span { class: "stat-chip stat-chip-warning", Num { text } " behind" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rates_come_first_then_the_callers_chips() {
        fn app() -> Element {
            rsx! {
                GoalChips { goal: Goal::PerDay(50), days: 365,
                    span { class: "stat-chip", "50 to go" }
                }
            }
        }
        let mut dom = VirtualDom::new(app);
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        let (rate, to_go) = (html.find("50/day"), html.find("50 to go"));
        assert!(rate.is_some() && rate < to_go, "{html}");
    }
}

#[cfg(test)]
mod target_tests {
    use super::*;

    #[test]
    fn this_years_target_replaces_the_whole_year() {
        fn app() -> Element {
            rsx! {
                GoalChips { goal: Goal::PerDay(10), days: 365, target: Some(1840) }
            }
        }
        let mut dom = VirtualDom::new(app);
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains("1,840 this year"), "{html}");
        assert!(!html.contains("3,650/year"), "{html}");
    }
}
