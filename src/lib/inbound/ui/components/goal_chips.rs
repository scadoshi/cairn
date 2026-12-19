//! A goal's read-only chips: its rate per period ("10k/year", "27.4/day"),
//! then whatever the caller adds after them, such as Home's "40 to go".

use dioxus::prelude::*;

use crate::domain::counter::Goal;

/// The chips for `goal` over a year of `days`, then `children`.
#[component]
pub fn GoalChips(goal: Goal, days: u32, children: Element) -> Element {
    rsx! {
        div { class: "chips",
            for part in goal.parts(days) {
                span { class: "stat-chip stat-chip-fact", "{part}" }
            }
            {children}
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
