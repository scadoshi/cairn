//! The counter screen's sections: the lifetime figure with the rings and the
//! steps, every day, the year and, from the second year on, the years. The
//! screen wires them to its model; each draws what it is handed.

use dioxus::prelude::*;
use orangui::InfoButton;

use crate::domain::counter::stats::{Summary, YearSummary};
use crate::domain::counter::{Counter, DayCount, format};
use crate::inbound::ui::components::counter_hints::{CounterHint, SectionHints};
use crate::inbound::ui::components::goal_chips::StandingChips;
use crate::inbound::ui::components::heatmap::Heatmap;
use crate::inbound::ui::components::meter::{self, Meter};
use crate::inbound::ui::components::reveal::Reveal;
use crate::inbound::ui::components::ring_stats::RingStats;
use crate::inbound::ui::components::stat_rows::{self, NothingLogged, Num};
use crate::inbound::ui::components::steps::Steps;
use crate::inbound::ui::{self, use_date_format, use_prefs};

/// The top of the screen: the lifetime figure, the goal's chips, the rings
/// with today, this month and this year, then the step buttons, which call
/// `on_tap` with their delta.
#[component]
pub fn TopSection(
    counter: Counter,
    entries: Vec<DayCount>,
    summary: Summary,
    on_tap: EventHandler<i64>,
) -> Element {
    let date_format = use_date_format();
    let prefs = use_prefs()();
    let now = ui::shown_day();
    let odometer = if summary.lifetime >= 10_000_000 {
        "odometer xl"
    } else if summary.lifetime >= 100_000 {
        "odometer l"
    } else {
        "odometer"
    };
    let name = counter.name.to_string();
    let step = i64::from(counter.step.get());
    let big = counter.big_step.map(|b| i64::from(b.get()));
    rsx! {
        Reveal { class: "item",
            div { class: odometer,
                b { Num { text: format::thousands(summary.lifetime) } }
                // A counter made today could only count since today.
                if counter.created_on == now {
                    span { class: "small muted", "lifetime" }
                } else {
                    span { class: "small muted", "since {date_format().date(counter.created_on)}" }
                }
            }
            if let Some(goal) = counter.goal {
                StandingChips { goal, summary: summary.clone() }
            }
            if summary.has_logged() || counter.goal.is_some() {
                RingStats { counter, entries, summary, lifetime: false }
            }
            Steps { name, step, big, confirm_minus: prefs.confirm_minus, on_tap }
        }
    }
}

/// A section of the feed: its heading with the `?` for `hint` after it, then
/// what it shows.
#[component]
pub(crate) fn FeedSection(title: String, hint: CounterHint, children: Element) -> Element {
    let slot = use_context::<SectionHints>();
    rsx! {
        Reveal { class: "item",
            div { class: "h",
                h2 { "{title}" }
                InfoButton {
                    onclick: move |_| {
                        let mut hints = slot;
                        hints.which.set(Some(hint));
                        hints.open.set(true);
                    },
                }
            }
            {children}
        }
    }
}

/// How regular the habit is, in the line under the heatmap: the days logged
/// this year, and how long ago the last one was when today has nothing.
fn habit_caption(summary: &Summary) -> String {
    let year = &summary.this_year;
    let days = format!(
        "{} of {} days this year",
        year.active_days, year.days_counted
    );
    match summary.days_since_last {
        None | Some(0) => days,
        Some(1) => format!("{days}, last logged yesterday"),
        Some(n) => format!("{days}, last logged {n} days ago"),
    }
}

/// Every day of the last year as a grid; one muted line until anything is
/// logged.
#[component]
pub fn DaysSection(entries: Vec<DayCount>, summary: Summary) -> Element {
    rsx! {
        FeedSection { title: "Every day", hint: CounterHint::Days,
            if summary.has_logged() {
                Heatmap { entries, caption: habit_caption(&summary) }
            } else {
                NothingLogged {}
            }
        }
    }
}

/// The year as one bar.
#[derive(Debug, Clone, PartialEq)]
struct YearBar {
    /// The year's total, as a share of the bar.
    fill: f64,
    /// Where this pace lands by December, as a share of the bar.
    ghost: f64,
    /// Where the goal's line says today should be, with a goal.
    mark: Option<f64>,
    /// The fill's color class.
    class: &'static str,
    /// The words at the mark and their ink.
    standing: Option<(String, &'static str)>,
    /// The line under the bar.
    caption: String,
}

/// The bar for `year`, which ends `projected` at this pace. With a goal the
/// bar ends at it; with none, at the projection.
fn year_bar(year: &YearSummary, projected: u32) -> YearBar {
    let end = year
        .pace
        .as_ref()
        .map_or_else(|| projected.max(year.total), |p| p.goal);
    let share = |n: u32| f64::from(n) / f64::from(end.max(1));
    let mut caption = format!("{}/day so far", stat_rows::rate(year.per_day));
    let Some(pace) = year.pace.as_ref() else {
        return YearBar {
            fill: share(year.total),
            ghost: share(projected),
            mark: None,
            class: "meter-progress",
            standing: None,
            caption,
        };
    };
    let off = format::thousands_i64(pace.delta.saturating_abs());
    let (class, standing) = match pace.delta.cmp(&0) {
        std::cmp::Ordering::Greater => ("ring-met", (format!("{off} ahead"), "ink-success")),
        std::cmp::Ordering::Less => ("meter-behind", (format!("{off} behind"), "ink-warning")),
        std::cmp::Ordering::Equal => ("ring-met", ("on pace".to_owned(), "ink-success")),
    };
    if pace.past() > 0 {
        caption = format!(
            "{caption}, {} past the goal",
            format::thousands(pace.past())
        );
    } else if pace.delta < 0 && !pace.is_met() {
        caption = format!(
            "{caption}, needs {}/day",
            stat_rows::rate(pace.needed_per_day)
        );
    }
    YearBar {
        fill: share(year.total),
        ghost: share(projected),
        mark: Some(share(pace.target_today)),
        class,
        standing: Some(standing),
        caption,
    }
}

/// This year against its goal; one muted line until anything is logged.
#[component]
pub fn YearSection(summary: Summary) -> Element {
    let bar = year_bar(&summary.this_year, summary.projected_year_end);
    let at = bar.mark.map_or(0.0, meter::percent);
    rsx! {
        FeedSection { title: "{summary.this_year.year}", hint: CounterHint::Year,
            if !summary.has_logged() {
                NothingLogged {}
            } else {
                Meter { fill: bar.fill, ghost: bar.ghost, mark: bar.mark, class: bar.class }
                if let Some((words, ink)) = bar.standing {
                    // Slid back by its own share of the bar, so it stays on
                    // the screen at either end.
                    div { class: "meter-label",
                        span { class: "small {ink}", style: "left: {at}%; transform: translateX(-{at}%)", "{words}" }
                    }
                }
                p { class: "small muted meter-caption", "{bar.caption}" }
            }
        }
    }
}

/// Every year so far as a bar against the biggest, with its total and per day.
/// One year is the year's own bar, so this shows from the second.
#[component]
pub fn ByYearSection(summary: Summary) -> Element {
    if summary.years.len() < 2 {
        return rsx! {};
    }
    let biggest = summary.years.iter().map(|y| y.total).max().unwrap_or(0);
    rsx! {
        FeedSection { title: "By year", hint: CounterHint::ByYear,
            div { class: "meter-rows",
                for y in summary.years.iter() {
                    span { class: "muted", "{y.year}" }
                    Meter { fill: f64::from(y.total) / f64::from(biggest.max(1)), class: "meter-progress" }
                    span { class: "meter-figure",
                        b { Num { text: format::thousands(y.total) } }
                    }
                    span { class: "small muted meter-under", "{stat_rows::rate(y.per_day)}/day" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::*;
    use crate::domain::counter::{Goal, stats};
    use crate::domain::preferences::Preferences;

    fn day(m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, m, d).unwrap()
    }

    fn summary(total: u32, goal: Option<Goal>) -> Summary {
        let entries = [DayCount {
            day: day(5, 30),
            count: total,
        }];
        stats::summarize_since(
            &entries,
            goal,
            day(1, 1),
            day(6, 1),
            &Preferences::default(),
        )
    }

    fn bar(total: u32) -> YearBar {
        let s = summary(total, Goal::per_year(1000).ok());
        year_bar(&s.this_year, s.projected_year_end)
    }

    #[test]
    fn the_year_bar_says_which_side_of_the_line_and_how_far() {
        let behind = bar(100);
        assert_eq!(behind.class, "meter-behind");
        assert!(behind.standing.unwrap().0.ends_with(" behind"));
        assert!(behind.caption.contains(", needs "), "{}", behind.caption);
        let ahead = bar(900);
        assert_eq!(ahead.class, "ring-met");
        assert!(ahead.standing.unwrap().0.ends_with(" ahead"));
        assert!(!ahead.caption.contains("needs"), "{}", ahead.caption);
    }

    #[test]
    fn past_the_goal_the_year_caption_counts_how_far_past_exactly() {
        let caption = bar(100_999).caption;
        assert!(caption.ends_with(", 99,999 past the goal"), "{caption}");
    }

    #[test]
    fn with_no_goal_the_year_bar_ends_at_the_projection_with_no_mark() {
        let s = summary(100, None);
        let bar = year_bar(&s.this_year, s.projected_year_end);
        assert_eq!((bar.mark, bar.standing), (None, None));
        assert!((bar.ghost - 1.0).abs() < f64::EPSILON);
    }

    #[test]
    fn the_heatmap_caption_dates_the_last_log_when_today_is_empty() {
        let caption = habit_caption(&summary(5, None));
        assert!(
            caption.ends_with(" days this year, last logged 2 days ago"),
            "{caption}"
        );
    }
}
