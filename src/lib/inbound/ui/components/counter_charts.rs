//! The counter screen's two chart sections, each a row of buttons over what
//! they pick: Trends draws the picked series as a line, Bests the biggest
//! day, week or month.

use chrono::Datelike;
use dioxus::prelude::*;
use orangui::Chip;

use crate::domain::counter::stats::Summary;
use crate::domain::counter::{DayCount, Event, format, series};
use crate::inbound::ui::components::counter_hints::CounterHint;
use crate::inbound::ui::components::counter_sections::FeedSection;
use crate::inbound::ui::components::line_chart::{LineChart, Point};
use crate::inbound::ui::components::stat_rows::{self, NothingLogged, Stat, StatRows};
use crate::inbound::ui::{self, use_date_format, use_prefs};
use crate::screens::counter::{Best, Trend};
use crate::screens::trend_series::{self, Series};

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
                    Chip { key: "{label}", selected: trend == view, toggle: true, onclick: move |_| on_pick.call(view), "{label}" }
                }
            }
            if trend == Trend::Hourly {
                div { class: "opts",
                    Chip { selected: !p.hourly_all_days, toggle: true, onclick: move |_| prefs.with_mut(|q| q.hourly_all_days = false), "Active days" }
                    Chip { selected: p.hourly_all_days, toggle: true, onclick: move |_| prefs.with_mut(|q| q.hourly_all_days = true), "All days" }
                }
            }
            // Weeks and Months are the two that hold a period's worth of
            // days, so they are the two where the total and the average say
            // different things.
            if matches!(trend, Trend::Weekly | Trend::Monthly) {
                div { class: "opts",
                    Chip { selected: !p.trend_per_day, toggle: true, onclick: move |_| prefs.with_mut(|q| q.trend_per_day = false), "Total" }
                    Chip { selected: p.trend_per_day, toggle: true, onclick: move |_| prefs.with_mut(|q| q.trend_per_day = true), "Per day" }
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

/// The best day, week, or month, picked by its buttons: how much, the rate,
/// when. Until anything is logged, one muted line and no buttons.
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
    if !summary.has_logged() {
        return rsx! {
            FeedSection { title: "Bests", hint: CounterHint::Bests, NothingLogged {} }
        };
    }
    rsx! {
        FeedSection { title: "Bests", hint: CounterHint::Bests,
            div { class: "opts",
                for (period, label) in periods {
                    Chip { key: "{label}", selected: best == period, toggle: true, onclick: move |_| on_pick.call(period), "{label}" }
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
