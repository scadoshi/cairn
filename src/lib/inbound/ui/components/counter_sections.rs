//! The counter screen's sections, top to bottom: the lifetime figure with the
//! periods and the steps, then every day, this year, the goal, trends, bests,
//! the habit and the years. The screen wires them to its model; each draws
//! what it is handed.

use dioxus::prelude::*;
use orangui::InfoButton;

use crate::domain::counter::stats::{Pace, Summary};
use crate::domain::counter::{self, Counter, DayCount, Goal, format, series};
use crate::inbound::ui::components::counter_hints::{CounterHint, SectionHints};
use crate::inbound::ui::components::goal_chips::GoalChips;
use crate::inbound::ui::components::reveal::Reveal;
use crate::inbound::ui::components::stat_rows::{self, NothingLogged, Num, Stat, StatRows, Tone};
use crate::inbound::ui::components::steps::Steps;
use crate::inbound::ui::{self, use_date_format, use_prefs};

/// This week against last week, in words.
fn week_delta(this_week: u32, last_week: u32) -> String {
    match this_week.cmp(&last_week) {
        std::cmp::Ordering::Greater => format!(
            "up {} on last week",
            format::thousands(this_week.abs_diff(last_week))
        ),
        std::cmp::Ordering::Less => format!(
            "down {} on last week",
            format::thousands(last_week.abs_diff(this_week))
        ),
        std::cmp::Ordering::Equal => "level with last week".to_string(),
    }
}

/// The week's row: the exact count, and how it stands against last week.
fn week_row(this_week: u32, last_week: u32) -> Stat {
    Stat::new("this week", format::thousands(this_week))
        .with_extra(week_delta(this_week, last_week))
}

/// The top of the screen: the lifetime figure, this month, this week against
/// the last and today, then the step buttons, which call `on_tap` with their
/// delta. Until anything is logged, the figure's 0 and the buttons alone.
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
    let week_total: u32 = series::this_week(&entries, now, &prefs)
        .iter()
        .flatten()
        .sum();
    let last_week_total = series::window_total(
        &entries,
        {
            let start = series::week_start(now, &prefs);
            start.pred_opt().unwrap_or(start)
        },
        7,
    );
    let odometer = if summary.lifetime >= 10_000_000 {
        "odometer xl"
    } else if summary.lifetime >= 100_000 {
        "odometer l"
    } else {
        "odometer"
    };
    rsx! {
        Reveal { class: "item",
            div { class: odometer,
                b { Num { text: format::thousands(summary.lifetime) } }
                // A counter made today could only count since today.
                if counter.created_on == now {
                    span { class: "small muted", "lifetime" }
                } else {
                    span { class: "small muted", "lifetime since {date_format().date(counter.created_on)}" }
                }
            }
            if summary.has_logged() {
            StatRows {
                rows: vec![
                    Stat::new("this month", format::thousands(summary.this_month)),
                    {
                        let week = week_row(week_total, last_week_total);
                        if week_total > last_week_total { week.with_tone(Tone::Success) } else { week }
                    },
                    Stat::new("today", format::thousands(summary.today)),
                ],
            }
            }
            Steps {
                name: counter.name.to_string(),
                step: i64::from(counter.step.get()),
                big: counter.big_step.map(|b| i64::from(b.get())),
                confirm_minus: prefs.confirm_minus,
                on_tap,
            }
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

/// This year: total, per day, and where that lands by December; one muted
/// line until anything is logged.
#[component]
pub fn YearSection(summary: Summary) -> Element {
    let y = &summary.this_year;
    rsx! {
        FeedSection { title: "{y.year}, day {y.days_elapsed}", hint: CounterHint::Year,
            if !summary.has_logged() {
                NothingLogged {}
            } else {
            StatRows {
                rows: vec![
                    Stat::new("total", format::thousands(y.total)),
                    Stat::new("per day", stat_rows::rate(y.per_day)),
                    Stat::new("projected", format::thousands(summary.projected_year_end))
                        .with_extra("by year end at this pace".into()),
                ],
            }
            }
        }
    }
}

/// The remaining row's label and value: what is left of the goal, or how
/// far past it the year is.
fn remaining_row(pace: &Pace) -> (&'static str, String) {
    match pace.past() {
        0 => ("remaining", format::thousands(pace.left())),
        past => ("past goal", format!("+{}", format::thousands(past))),
    }
}

/// The pace row: how far ahead of or behind the goal's line the year is, in
/// plain numbers with the direction after them; on the line, "on pace".
fn pace_row(pace: &Pace) -> Stat {
    let (extra, tone) = match pace.delta.cmp(&0) {
        std::cmp::Ordering::Greater => ("ahead", Tone::Success),
        std::cmp::Ordering::Less => ("behind", Tone::Warning),
        std::cmp::Ordering::Equal => ("on pace", Tone::Success),
    };
    Stat::new("pace", format::thousands_i64(pace.delta.saturating_abs()))
        .with_extra(extra.into())
        .with_tone(tone)
}

/// The needed per day row's value and qualifier: the rate that lands on the
/// goal, or the goal met once the year has reached it, where a rate would
/// be negative and mean nothing.
fn needed_row(pace: &Pace) -> (String, Option<String>) {
    if pace.is_met() {
        ("goal met".to_owned(), None)
    } else {
        (
            stat_rows::rate(pace.needed_per_day),
            Some("to land on it".to_owned()),
        )
    }
}

/// Standing against the goal. Past it, the remaining row counts how far
/// past, and the needed per day row says the goal is met.
#[component]
pub fn GoalSection(summary: Summary, goal: Goal) -> Element {
    let Some(p) = summary.this_year.pace else {
        return rsx! {};
    };
    let year_len = summary.this_year.days_in_year;
    let (remaining_label, remaining_value) = remaining_row(&p);
    let (needed_value, needed_hint) = needed_row(&p);
    let mut needed = Stat::new("needed per day", needed_value);
    if let Some(h) = needed_hint {
        needed = needed.with_extra(h);
    } else {
        needed = needed.with_tone(Tone::Success);
    }
    rsx! {
        FeedSection { title: "Goal", hint: CounterHint::Goal,
            GoalChips { goal, days: year_len, target: Some(p.goal) }
            StatRows {
                rows: vec![
                    Stat::new(remaining_label, remaining_value),
                    Stat::new("day goal", format::thousands(goal.daily_target(year_len)))
                        .with_extra("every day".into()),
                    Stat::new(
                        "today to pace",
                        format::thousands(counter::stats::pace_remaining_today(&p, summary.today)),
                    )
                    .with_extra("given where you are".into()),
                    needed,
                    pace_row(&p),
                ],
            }
        }
    }
}

/// How regular the habit is; one muted line until anything is logged.
#[component]
pub fn HabitSection(summary: Summary) -> Element {
    let last = summary.days_since_last.map(|d| match d {
        0 => "today".to_string(),
        1 => "yesterday".to_string(),
        n => format!("{n} days ago"),
    });
    let mut rows = vec![
        Stat::new("streak", format::thousands(summary.streak))
            .with_extra(stat_rows::days_word(summary.streak).into()),
        Stat::new("longest streak", format::thousands(summary.longest_streak))
            .with_extra(stat_rows::days_word(summary.longest_streak).into()),
        Stat::new(
            "consistency",
            format!("{:.0}%", summary.consistency * 100.0),
        )
        .with_extra(format!(
            "{} of {} days this year",
            summary.this_year.active_days, summary.this_year.days_counted
        )),
    ];
    if let Some(l) = last {
        rows.push(Stat::new("last logged", l));
    }
    rsx! {
        FeedSection { title: "Habit", hint: CounterHint::Habit,
            if summary.has_logged() {
                StatRows { rows }
            } else {
                NothingLogged {}
            }
        }
    }
}

/// Every year so far: its total, per day and active days; one muted line
/// until anything is logged.
#[component]
pub fn ByYearSection(summary: Summary) -> Element {
    rsx! {
        FeedSection { title: "By year", hint: CounterHint::ByYear,
            if !summary.has_logged() {
                NothingLogged {}
            } else {
            table { class: "year-table",
                thead { tr { th { "Year" } th { "Total" } th { "Per day" } th { "Active" } } }
                tbody {
                    for y in summary.years.iter() {
                        tr {
                            td { "{y.year}" }
                            td { Num { text: format::thousands(y.total) } }
                            td { Num { text: stat_rows::rate(y.per_day) } }
                            td {
                                Num { text: y.active_days.to_string() }
                                span { class: "small muted", "/" Num { text: y.days_counted.to_string() } }
                            }
                        }
                    }
                }
            }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::*;

    #[test]
    fn a_count_one_short_of_100_000_reads_exactly() {
        assert_eq!(week_row(99_999, 0).value, "99,999");
        assert_eq!(remaining_row(&pace_at(100_999)).1, "+99,999");
    }

    #[test]
    fn the_week_reads_up_down_or_level_against_the_last() {
        assert_eq!(week_delta(140, 65), "up 75 on last week");
        assert_eq!(week_delta(65, 140), "down 75 on last week");
        assert_eq!(week_delta(3, 3), "level with last week");
    }

    fn pace_at(total: u32) -> Pace {
        let goal = Goal::per_year(1000).unwrap();
        counter::stats::pace(goal, total, NaiveDate::from_ymd_opt(2026, 6, 1).unwrap())
    }

    #[test]
    fn past_the_goal_the_remaining_row_counts_how_far_past() {
        assert_eq!(
            remaining_row(&pace_at(1494)),
            ("past goal", "+494".to_owned())
        );
        assert_eq!(remaining_row(&pace_at(1000)), ("remaining", "0".to_owned()));
        assert_eq!(
            remaining_row(&pace_at(400)),
            ("remaining", "600".to_owned())
        );
    }

    #[test]
    fn the_pace_row_says_which_side_of_the_line_and_how_far() {
        let row = |delta| {
            let mut p = pace_at(500);
            p.delta = delta;
            let r = pace_row(&p);
            (r.value, r.extra.unwrap_or_default())
        };
        assert_eq!(row(-3969), ("3,969".to_owned(), "behind".to_owned()));
        assert_eq!(row(120), ("120".to_owned(), "ahead".to_owned()));
        assert_eq!(row(0), ("0".to_owned(), "on pace".to_owned()));
    }

    #[test]
    fn once_the_goal_is_met_the_needed_row_says_so() {
        assert_eq!(needed_row(&pace_at(1494)), ("goal met".to_owned(), None));
        assert_eq!(needed_row(&pace_at(1000)), ("goal met".to_owned(), None));
        let short = pace_at(400);
        assert_eq!(
            needed_row(&short),
            (
                stat_rows::rate(short.needed_per_day),
                Some("to land on it".to_owned())
            )
        );
    }
}
