//! The counter screen's sections, top to bottom: the lifetime figure with the
//! periods and the steps, then every day, this year, the goal, trends, bests,
//! the habit, the years, and Delete in its Danger zone. The screen wires them
//! to its model; each draws what it is handed.

use chrono::Datelike;
use dioxus::prelude::*;

use crate::domain::counter::stats::{Pace, Summary};
use crate::domain::counter::{self, Counter, DayCount, Event, Goal, format, series};
use crate::inbound::ui::components::choice::Opt;
use crate::inbound::ui::components::counter_hints::{CounterHint, SectionHints};
use crate::inbound::ui::components::goal_chips::GoalChips;
use crate::inbound::ui::components::help::Help;
use crate::inbound::ui::components::line_chart::{LineChart, Point};
use crate::inbound::ui::components::reveal::Reveal;
use crate::inbound::ui::components::stat_rows::{self, Num, Stat, StatRows};
use crate::inbound::ui::components::steps::Steps;
use crate::inbound::ui::{self, use_date_format, use_prefs};
use crate::screens::counter::{Best, Trend};
use crate::screens::trend_series::{self, Series};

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

/// The top of the screen: the lifetime figure, this month, this week against
/// the last and today, then the step buttons, which call `on_tap` with their
/// delta.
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
            StatRows {
                rows: vec![
                    Stat::new("this month", format::compact(summary.this_month)),
                    Stat::new("this week", format::compact(week_total))
                        .with_extra(week_delta(week_total, last_week_total)),
                    Stat::new("today", format::compact(summary.today)),
                ],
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
                Help {
                    about: title,
                    onclick: move |()| {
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

/// The trend chart with buttons to pick the series.
#[component]
pub fn TrendsSection(
    entries: Vec<DayCount>,
    events: Vec<Event>,
    trend: Trend,
    on_pick: EventHandler<Trend>,
) -> Element {
    let now = ui::shown_day();
    let df = use_date_format()();
    let mut prefs = use_prefs();
    let p = prefs();

    let Series {
        points,
        overlay,
        note,
        over_time,
        label_every,
    } = trend_series::series(trend, &entries, &events, now, &p, df);
    let points: Vec<Point> = points
        .into_iter()
        .map(|(label, value)| Point { label, value })
        .collect();
    let values: Vec<Option<f64>> = points.iter().map(|p| p.value).collect();
    let shape = series::shape(&values);
    let legend = trend_series::legend(trend, shape.as_ref(), over_time);

    let views = [
        (Trend::ThisWeek, "This week"),
        (Trend::Daily, "60 days"),
        (Trend::Weekly, "Weeks"),
        (Trend::Monthly, "Months"),
        (Trend::Weekday, "Weekday"),
        (Trend::Hourly, "Hour"),
    ];

    rsx! {
        FeedSection { title: "Trends", hint: CounterHint::Trends,
            div { class: "opts",
                for (view, label) in views {
                    Opt { key: "{label}", label, on: trend == view, onclick: move |()| on_pick.call(view) }
                }
            }
            if trend == Trend::Hourly {
                div { class: "opts",
                    Opt { label: "Active days", on: !p.hourly_all_days, onclick: move |()| prefs.with_mut(|q| q.hourly_all_days = false) }
                    Opt { label: "All days", on: p.hourly_all_days, onclick: move |()| prefs.with_mut(|q| q.hourly_all_days = true) }
                }
            }
            // Weeks and Months are the two that hold a period's worth of
            // days, so they are the two where the total and the average say
            // different things.
            if matches!(trend, Trend::Weekly | Trend::Monthly) {
                div { class: "opts",
                    Opt { label: "Total", on: !p.trend_per_day, onclick: move |()| prefs.with_mut(|q| q.trend_per_day = false) }
                    Opt { label: "Per day", on: p.trend_per_day, onclick: move |()| prefs.with_mut(|q| q.trend_per_day = true) }
                }
            }
            p { class: "small muted chart-note", "{note}" }
            LineChart { points, overlay, unit: String::new(), shape, trend: over_time, label_every }
            if !legend.is_empty() {
                p { class: "small muted chart-legend", "{legend}" }
            }
        }
    }
}

/// This year: total, per day, and where that lands by December.
#[component]
pub fn YearSection(summary: Summary) -> Element {
    let y = &summary.this_year;
    rsx! {
        FeedSection { title: "{y.year}, day {y.days_elapsed}", hint: CounterHint::Year,
            StatRows {
                rows: vec![
                    Stat::new("total", format::compact(y.total)),
                    Stat::new("per day", stat_rows::rate(y.per_day)),
                    Stat::new("projected", format::compact(summary.projected_year_end))
                        .with_extra("by year end at this pace".into()),
                ],
            }
        }
    }
}

/// The remaining row's label and value: what is left of the goal, or how
/// far past it the year is.
fn remaining_row(pace: &Pace) -> (&'static str, String) {
    match pace.past() {
        0 => ("remaining", format::compact(pace.left())),
        past => ("past goal", format!("+{}", format::compact(past))),
    }
}

/// The needed per day row's value and qualifier: the rate that lands on the
/// goal, or the goal met once the year has reached it, where a rate would
/// be negative and mean nothing.
/// The pace row: how far ahead of or behind the goal's line the year is, in
/// plain numbers with the direction after them; on the line, "on pace".
fn pace_row(pace: &Pace) -> Stat {
    let extra = match pace.delta.cmp(&0) {
        std::cmp::Ordering::Greater => "ahead",
        std::cmp::Ordering::Less => "behind",
        std::cmp::Ordering::Equal => "on pace",
    };
    Stat::new("pace", format::compact_i64(pace.delta.saturating_abs())).with_extra(extra.into())
}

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
    }
    rsx! {
        FeedSection { title: "Goal", hint: CounterHint::Goal,
            GoalChips { goal, days: year_len }
            StatRows {
                rows: vec![
                    Stat::new(remaining_label, remaining_value),
                    Stat::new("day goal", format::compact(goal.daily_target(year_len)))
                        .with_extra("every day".into()),
                    Stat::new(
                        "today to pace",
                        format::compact(counter::stats::pace_remaining_today(&p, summary.today)),
                    )
                    .with_extra("given where you are".into()),
                    needed,
                    pace_row(&p),
                ],
            }
        }
    }
}

/// The best day, week, or month, picked by its buttons: how much, the rate, when.
#[component]
pub fn BestsSection(
    entries: Vec<DayCount>,
    summary: Summary,
    best: Best,
    on_pick: EventHandler<Best>,
) -> Element {
    let now = ui::shown_day();
    let df = use_date_format()();
    // Read before the match: a hook inside one arm runs only for that pick,
    // and a hook count that changes between renders is fatal.
    let prefs = use_prefs()();
    let months = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let figures = match best {
        Best::Day => summary
            .best_day
            .map(|b| (format::thousands(b.count), None, df.date(b.day))),
        Best::Week => series::weekly_totals(&entries, now.year(), &prefs)
            .into_iter()
            .max_by_key(|(_, t)| *t)
            .map(|(monday, total)| {
                (
                    format::thousands(total),
                    Some(stat_rows::rate(f64::from(total) / 7.0)),
                    format!("w/c {}", df.short(monday)),
                )
            }),
        Best::Month => series::monthly_totals(&entries, now.year())
            .iter()
            .enumerate()
            .filter_map(|(i, v)| v.map(|(t, n)| (i, t, n)))
            .max_by_key(|(_, t, _)| *t)
            .map(|(i, total, active)| {
                (
                    format::thousands(total),
                    Some(stat_rows::rate(f64::from(total) / f64::from(active))),
                    months.get(i).copied().unwrap_or("").to_string(),
                )
            }),
    };
    let periods = [
        (Best::Day, "Day"),
        (Best::Week, "Week"),
        (Best::Month, "Month"),
    ];
    rsx! {
        FeedSection { title: "Bests", hint: CounterHint::Bests,
            div { class: "opts",
                for (period, label) in periods {
                    Opt { key: "{label}", label, on: best == period, onclick: move |()| on_pick.call(period) }
                }
            }
            if let Some((total, per_day, when)) = figures {
                StatRows {
                    rows: [Some(Stat::new("total", total)), per_day.map(|r| Stat::new("per day", r)), Some(Stat::new("when", when))]
                        .into_iter()
                        .flatten()
                        .collect::<Vec<_>>(),
                }
            } else {
                p { class: "muted empty-line", "Nothing logged this year yet." }
            }
        }
    }
}

/// How regular the habit is.
#[component]
pub fn HabitSection(summary: Summary) -> Element {
    let last = summary.days_since_last.map(|d| match d {
        0 => "today".to_string(),
        1 => "yesterday".to_string(),
        n => format!("{n} days ago"),
    });
    let mut rows = vec![
        Stat::new("streak", format::compact(summary.streak)).with_extra("days".into()),
        Stat::new("longest streak", format::compact(summary.longest_streak))
            .with_extra("days".into()),
        Stat::new(
            "consistency",
            format!("{:.0}%", summary.consistency * 100.0),
        )
        .with_extra(format!(
            "{} of {} days this year",
            summary.this_year.active_days, summary.this_year.days_elapsed
        )),
    ];
    if let Some(l) = last {
        rows.push(Stat::new("last logged", l));
    }
    rsx! {
        FeedSection { title: "Habit", hint: CounterHint::Habit,
            StatRows { rows }
        }
    }
}

/// Every year so far: its total, per day and active days.
#[component]
pub fn ByYearSection(summary: Summary) -> Element {
    rsx! {
        FeedSection { title: "By year", hint: CounterHint::ByYear,
            table { class: "year-table",
                thead { tr { th { "Year" } th { "Total" } th { "Per day" } th { "Active" } } }
                tbody {
                    for y in summary.years.iter() {
                        tr {
                            td { "{y.year}" }
                            td { Num { text: format::thousands(y.total) } }
                            td { Num { text: stat_rows::rate(y.per_day) } }
                            td { Num { text: y.active_days.to_string() } " / " Num { text: y.days_elapsed.to_string() } }
                        }
                    }
                }
            }
        }
    }
}

/// Delete, with how many logged `days` go with the counter; `on_delete`
/// asks first.
#[component]
pub fn DangerZone(days: usize, on_delete: EventHandler<()>) -> Element {
    rsx! {
        Reveal { class: "item",
            h2 { "Danger zone" }
            div { class: "danger-row",
                p { class: "muted", "Delete this counter and all {days} of its logged days" }
                button {
                    class: "fill sq danger-btn",
                    r#type: "button",
                    onclick: move |_| on_delete.call(()),
                    "Delete"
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
