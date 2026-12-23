//! The counter screen's hints: one dialog, its content picked by which
//! section's `?` was pressed. `TextHint` draws every hint, here and in
//! Settings, that is only words and keys.

use dioxus::prelude::*;
use orangui::{HintBullet, HintBullets, HintDialog, HintKey, HintLine};

/// Keeps an open hint its own layer. Escape closes the hint and is marked
/// taken, so the drawer under it stays; the next Escape is the drawer's. A tap
/// on another `?`, which lands on the hint's catcher, closes the hint and then
/// presses that `?`, so its hint opens in the same tap.
pub(crate) const HINT_LAYER_JS: &str = r#"
if (!window.__cairnHintLayer) {
    window.__cairnHintLayer = true;
    const open = () => document.querySelector('.hint-popover[data-state="open"]');
    window.addEventListener('keydown', (e) => {
        if (e.key === 'Escape' && open()) e.preventDefault();
    }, true);
    document.addEventListener('click', (e) => {
        if (!e.target.matches || !e.target.matches('.hint-catcher') || !open()) return;
        const under = document.elementsFromPoint(e.clientX, e.clientY).find((el) => el !== e.target);
        const next = under && under.closest('.info-button, .page-header-corner');
        if (!next || next.classList.contains('hint-lit')) return;
        const until = performance.now() + 1000;
        const press = () => {
            if (!open()) next.click();
            else if (performance.now() < until) requestAnimationFrame(press);
        };
        requestAnimationFrame(press);
    }, true);
}
"#;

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
    Trends,
    Bests,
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
            rsx! { TextHint { open, title: "This year", lines: &["The bar is this year so far, running to the goal when there is one", "The mark is where the goal says you should be today. The dashed part is where this pace lands by December"] } }
        }
        CounterHint::Trends => rsx! {
            HintDialog { open, title: "Trends",
                HintLine { "The buttons pick what the line counts" }
                HintBullets {
                    HintBullet { HintKey { "Total" } " and " HintKey { "Per day" } " on Weeks and Months, both this year: the period's sum, or its average active day" }
                    HintBullet { "This week draws last week faint behind it. 60 days draws each day and its 7-day average" }
                    HintBullet { "Weekday is the average active day, all time. Hour is the average per hour" }
                    HintBullet { HintKey { "Active days" } " and " HintKey { "All days" } " on Hour: average over days with taps, or over every day since the first tap" }
                    HintBullet { "The dashed line is the direction over the whole series" }
                    HintBullet { "The band is one standard deviation either side of the average, so a narrow band is a steady habit" }
                    HintBullet { "Weekday and Hour have no direction, only a shape" }
                }
            }
        },
        CounterHint::Bests => {
            rsx! { TextHint { open, title: "Bests", lines: &["Today, this week, this month and your streak, each against the best you have logged, all time", "Rest days set in Settings are stepped over, not counted against your streak"] } }
        }
        CounterHint::ByYear => rsx! {
            HintDialog { open, title: "By year",
                HintLine { "Every year since the first tap" }
                HintLine { "Each bar is a year's total, against your biggest year" }
            }
        },
    }
}
