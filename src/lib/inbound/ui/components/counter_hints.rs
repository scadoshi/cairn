//! The counter screen's hints: one dialog, its content picked by which
//! section's `?` was pressed.

use dioxus::prelude::*;
use orangui::{HintBullet, HintBullets, HintDialog, HintKey, HintLine};

/// Which section's hint is showing, and whether a hint is open at all.
///
/// Provided by the screen and read by the "?" in each section's heading, so a
/// section does not take two signals as props just to offer one.
#[derive(Clone, Copy)]
pub(crate) struct SectionHints {
    pub(crate) which: Signal<Option<CounterHint>>,
    pub(crate) open: Signal<bool>,
}

/// Which section's hint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CounterHint {
    Days,
    Year,
    Goal,
    Trends,
    Bests,
    Habit,
    ByYear,
}

/// One dialog for the screen, its content picked by `which`.
#[component]
pub(crate) fn CounterHintDialog(open: Signal<bool>, which: Option<CounterHint>) -> Element {
    let Some(which) = which else {
        return rsx! {};
    };
    match which {
        CounterHint::Days => rsx! {
            HintDialog { open, title: "Every day",
                HintLine { "The last year, a column per week, each day shaded by how it ranks against your other logged days" }
                HintLine { "Tap a day for its count. The grid scrolls; it opens on the newest weeks" }
            }
        },
        CounterHint::Year => rsx! {
            HintDialog { open, title: "This year",
                HintLine { "Totals for the calendar year, and where the current pace lands by December" }
            }
        },
        CounterHint::Goal => rsx! {
            HintDialog { open, title: "Goal",
                HintLine { "Where you stand against the target" }
                HintBullets {
                    HintBullet { HintKey { "day goal" } " is what the goal asks of every day" }
                    HintBullet { HintKey { "today to pace" } " is what today asks given how far ahead or behind you are" }
                }
            }
        },
        CounterHint::Trends => rsx! {
            HintDialog { open, title: "Trends",
                HintLine { "The buttons pick what the line counts" }
                HintBullets {
                    HintBullet { HintKey { "Total" } " and " HintKey { "Per day" } " on Weeks and Months: the period's sum, or its average active day" }
                    HintBullet { "The dashed line is the direction over the whole series" }
                    HintBullet { "The band is one standard deviation either side of the average, so a narrow band is a steady habit" }
                    HintBullet { "Weekday and Hour have no direction, only a shape" }
                }
            }
        },
        CounterHint::Bests => rsx! {
            HintDialog { open, title: "Bests",
                HintLine { "The biggest day, week and month you have logged, all time" }
            }
        },
        CounterHint::Habit => rsx! {
            HintDialog { open, title: "Habit",
                HintLine { "How often you show up rather than how much" }
                HintLine { "Rest days set in Settings are stepped over, not counted against you" }
            }
        },
        CounterHint::ByYear => rsx! {
            HintDialog { open, title: "By year",
                HintLine { "Every year since the first tap" }
                HintLine { HintKey { "Active" } " is days logged out of days elapsed" }
            }
        },
    }
}
