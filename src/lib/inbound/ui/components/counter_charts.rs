//! The counter screen's two chart sections: Trends draws the picked series as
//! a line, Bests draws the current day, week, month and streak against the
//! best of each.

use dioxus::prelude::*;
use orangui::Chip;

use crate::domain::counter::rings::{self, Period};
use crate::domain::counter::stats::Summary;
use crate::domain::counter::{DayCount, Event, format, series};
use crate::inbound::ui::components::counter_hints::CounterHint;
use crate::inbound::ui::components::counter_sections::FeedSection;
use crate::inbound::ui::components::line_chart::{LineChart, Point};
use crate::inbound::ui::components::meter::Meter;
use crate::inbound::ui::components::stat_rows::{NothingLogged, OverTotal, Tone};
use crate::inbound::ui::{self, use_date_format, use_prefs};
use crate::screens::counter::Trend;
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
        over_time,
        label_every,
    } = trend_series::series(trend, &entries, &events, now, &p, df);
    let points: Vec<Point> = points
        .into_iter()
        .map(|(label, value)| Point { label, value })
        .collect();
    let values: Vec<Option<f64>> = points.iter().map(|p| p.value).collect();
    let shape = series::shape(&values);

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
            LineChart { points, overlay, faint_overlay: trend == Trend::ThisWeek, unit: String::new(), shape, trend: over_time, label_every }
            div { class: "chart-opts",
                if trend == Trend::Hourly {
                    ChartPair {
                        labels: ["Active days", "All days"],
                        second: p.hourly_all_days,
                        on_pick: move |all| prefs.with_mut(|q| q.hourly_all_days = all),
                    }
                }
                // Weeks and Months are the two that hold a period's worth of
                // days, so they are the two where the total and the average
                // say different things.
                if matches!(trend, Trend::Weekly | Trend::Monthly) {
                    ChartPair {
                        labels: ["Total", "Per day"],
                        second: p.trend_per_day,
                        on_pick: move |per_day| prefs.with_mut(|q| q.trend_per_day = per_day),
                    }
                }
            }
        }
    }
}

/// The two ways to read the chart shown, as the small chips under it, the
/// second lit when `second` is set. `on_pick` hears whether the second was
/// picked.
#[component]
fn ChartPair(labels: [&'static str; 2], second: bool, on_pick: EventHandler<bool>) -> Element {
    rsx! {
        for (label, value) in labels.into_iter().zip([false, true]) {
            Chip { key: "{label}", selected: second == value, toggle: true, onclick: move |_| on_pick.call(value), "{label}" }
        }
    }
}

/// One record: the current figure against the best, and when the best was.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Record {
    label: &'static str,
    now: u32,
    best: u32,
    when: Option<String>,
}

impl Record {
    /// Whether the current stretch matches or beats the best.
    fn is_met(&self) -> bool {
        self.best > 0 && self.now >= self.best
    }

    /// The fill's color class.
    fn class(&self) -> &'static str {
        if self.is_met() {
            "ring-met"
        } else {
            "meter-progress"
        }
    }
}

/// Today, this week, this month and the streak against the best of each.
/// Until anything is logged, one muted line.
#[component]
pub fn BestsSection(entries: Vec<DayCount>, summary: Summary) -> Element {
    let now = ui::shown_day();
    let df = use_date_format()();
    let prefs = use_prefs()();
    if !summary.has_logged() {
        return rsx! {
            FeedSection { title: "Bests", hint: CounterHint::Bests, NothingLogged {} }
        };
    }
    let count = |period| rings::period_count(&entries, period, now, &prefs);
    let record = |label, now, best: Option<DayCount>, when: &dyn Fn(DayCount) -> String| Record {
        label,
        now,
        best: best.map_or(0, |b| b.count),
        when: best.map(when),
    };
    let records = [
        record("Day", summary.today, summary.best_day, &|b| df.date(b.day)),
        record(
            "Week",
            count(Period::Week),
            series::best_week(&entries, &prefs),
            &|b| format!("Week of {}", df.date(b.day)),
        ),
        record(
            "Month",
            count(Period::Month),
            series::best_month(&entries),
            &|b| b.day.format("%B %Y").to_string(),
        ),
        Record {
            label: "Streak",
            now: summary.streak,
            best: summary.longest_streak,
            when: None,
        },
    ];
    rsx! {
        FeedSection { title: "Bests", hint: CounterHint::Bests,
            div { class: "meter-rows",
                for r in records {
                    span { class: "muted", "{r.label}" }
                    Meter {
                        fill: f64::from(r.now) / f64::from(r.best.max(1)),
                        class: r.class(),
                    }
                    span { class: "meter-figure",
                        OverTotal {
                            count: format::thousands(r.now),
                            total: format!("/{}", format::thousands(r.best)),
                            tone: r.is_met().then_some(Tone::Success),
                        }
                    }
                    span { class: "small muted meter-under", "{r.when.as_deref().unwrap_or_default()}" }
                }
            }
        }
    }
}
