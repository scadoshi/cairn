//! The counter screen's hints: one dialog, its content picked by which
//! section's `?` was pressed. `TextHint` draws every hint, here and in
//! Settings, that is only words and keys.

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

/// A hint of `lines`, then a bullet per `keys` pair: the key, then the words
/// after it.
#[component]
pub(crate) fn TextHint(
    open: Signal<bool>,
    title: &'static str,
    lines: &'static [&'static str],
    #[props(default)] keys: &'static [(&'static str, &'static str)],
) -> Element {
    rsx! {
        HintDialog { open, title,
            for line in lines {
                HintLine { "{line}" }
            }
            if !keys.is_empty() {
                HintBullets {
                    for (key, rest) in keys {
                        HintBullet { HintKey { "{key}" } " {rest}" }
                    }
                }
            }
        }
    }
}

/// One dialog for the screen, its content picked by `which`.
#[component]
pub(crate) fn CounterHintDialog(open: Signal<bool>, which: Option<CounterHint>) -> Element {
    let Some(which) = which else {
        return rsx! {};
    };
    match which {
        CounterHint::Days => {
            rsx! { TextHint { open, title: "Every day", lines: &["The last year, a column per week, each day shaded by how it ranks against your other logged days", "Tap a day for its count. The grid scrolls; it opens on the newest weeks"] } }
        }
        CounterHint::Year => {
            rsx! { TextHint { open, title: "This year", lines: &["Totals for the calendar year, and where the current pace lands by December"] } }
        }
        CounterHint::Goal => {
            rsx! { TextHint { open, title: "Goal", lines: &["Where you stand against the target"], keys: &[("day goal", "is what the goal asks of every day"), ("today to pace", "is what today asks given how far ahead or behind you are")] } }
        }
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
        CounterHint::Bests => {
            rsx! { TextHint { open, title: "Bests", lines: &["The biggest day, week and month you have logged, all time"] } }
        }
        CounterHint::Habit => {
            rsx! { TextHint { open, title: "Habit", lines: &["How often you show up rather than how much", "Rest days set in Settings are stepped over, not counted against you"] } }
        }
        CounterHint::ByYear => rsx! {
            HintDialog { open, title: "By year",
                HintLine { "Every year since the first tap" }
                HintLine { HintKey { "Active" } " is days logged out of days elapsed" }
            }
        },
    }
}
