//! The Trends section's series: what each view plots, its caption, and the
//! plain-text legend under the chart. Pure, so the counter screen only draws
//! what comes back.

use chrono::{Datelike, Duration, NaiveDate};

use crate::domain::counter::models::{DayCount, Event};
use crate::domain::counter::series::{self, HourlyBasis, Shape};
use crate::domain::date_format::DateFormat;
use crate::domain::preferences::Preferences;
use crate::screens::counter::Trend;

/// One point: its axis label and its value, `None` for a gap.
pub type Labeled = (String, Option<f64>);

/// What one view plots.
#[derive(Debug, Clone, PartialEq)]
pub struct Series {
    /// The points, left to right.
    pub points: Vec<Labeled>,
    /// A second line over the first (the 7-day average), or empty.
    pub overlay: Vec<Option<f64>>,
    /// The caption above the chart.
    pub note: &'static str,
    /// Whether x is time, which is what makes a fitted trend line mean
    /// anything; across weekdays or hours it would only describe the order
    /// the buckets sit in.
    pub over_time: bool,
    /// Label every nth point along the bottom; 0 lets the chart choose.
    pub label_every: usize,
}

/// The series `trend` plots from `entries` and `events`, as of `now`.
pub fn series(
    trend: Trend,
    entries: &[DayCount],
    events: &[Event],
    now: NaiveDate,
    p: &Preferences,
    df: DateFormat,
) -> Series {
    match trend {
        Trend::ThisWeek => this_week(entries, now, p),
        Trend::Weekday => weekday(entries, p),
        Trend::Daily => daily(entries, now, df),
        Trend::Weekly => weekly(entries, now.year(), p, df),
        Trend::Monthly => monthly(entries, now.year(), p),
        Trend::Hourly => hourly(events, now, p),
    }
}

/// A series with no overlay.
fn plain(points: Vec<Labeled>, note: &'static str, over_time: bool, label_every: usize) -> Series {
    Series {
        points,
        overlay: Vec::new(),
        note,
        over_time,
        label_every,
    }
}

fn this_week(entries: &[DayCount], now: NaiveDate, p: &Preferences) -> Series {
    let points = series::this_week(entries, now, p)
        .iter()
        .zip(p.weekday_labels())
        .map(|(v, n)| (n.to_string(), v.map(f64::from)))
        .collect();
    plain(points, "this week, Monday to today", true, 1)
}

fn weekday(entries: &[DayCount], p: &Preferences) -> Series {
    let avg = series::weekday_average(entries);
    let start = usize::try_from(p.week_start.num_days_from_monday()).unwrap_or(0);
    let mut rotated = [None; 7];
    for (i, slot) in rotated.iter_mut().enumerate() {
        *slot = avg.get(start.saturating_add(i) % 7).copied().flatten();
    }
    let points = rotated
        .iter()
        .zip(p.weekday_labels())
        .map(|(v, n)| (n.to_string(), *v))
        .collect();
    plain(
        points,
        "average per active day, by weekday, all time",
        false,
        1,
    )
}

fn daily(entries: &[DayCount], now: NaiveDate, df: DateFormat) -> Series {
    let from = now.checked_sub_signed(Duration::days(59)).unwrap_or(now);
    let daily = series::daily(entries, from, now);
    Series {
        points: daily
            .iter()
            .map(|(d, c)| (df.short(*d), Some(f64::from(*c))))
            .collect(),
        overlay: series::rolling_average(&daily, 7)
            .iter()
            .map(|(_, v)| Some(*v))
            .collect(),
        note: "last 60 days, with the 7-day average",
        over_time: true,
        label_every: 0,
    }
}

fn weekly(entries: &[DayCount], year: i32, p: &Preferences, df: DateFormat) -> Series {
    let (points, note) = if p.trend_per_day {
        let points = series::weekly_average(entries, year, p)
            .iter()
            .map(|(d, v)| (df.short(*d), Some(*v)))
            .collect();
        (points, "average per active day, by week")
    } else {
        let points = series::weekly_totals(entries, year, p)
            .iter()
            .map(|(d, c)| (df.short(*d), Some(f64::from(*c))))
            .collect();
        (points, "total per week this year")
    };
    // A year is about 52 points, so every fifth keeps eight or nine dates
    // along the bottom: enough to place a rise without crowding them.
    plain(points, note, true, 5)
}

/// The months' axis labels.
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

fn monthly(entries: &[DayCount], year: i32, p: &Preferences) -> Series {
    let (points, note) = if p.trend_per_day {
        let points = series::monthly_average(entries, year)
            .iter()
            .zip(MONTHS)
            .map(|(v, n)| (n.to_string(), *v))
            .collect();
        (points, "average per active day, by month")
    } else {
        let points = series::monthly_totals(entries, year)
            .iter()
            .zip(MONTHS)
            .map(|(m, n)| (n.to_string(), m.map(|(total, _)| f64::from(total))))
            .collect();
        (points, "total per month this year")
    };
    plain(points, note, true, 1)
}

fn hourly(events: &[Event], now: NaiveDate, p: &Preferences) -> Series {
    let (basis, note) = if p.hourly_all_days {
        let first = events.first().map_or(now, |e| e.at.date());
        let days = u32::try_from(
            now.signed_duration_since(first)
                .num_days()
                .saturating_add(1),
        )
        .unwrap_or(1);
        (
            HourlyBasis::AllDays { days },
            "average reps per hour, over every day since the first tap",
        )
    } else {
        (
            HourlyBasis::ActiveDays,
            "average reps per hour, over days with taps",
        )
    };
    let points = series::hourly_average(events, basis)
        .iter()
        .enumerate()
        .map(|(h, v)| (format!("{h:02}:00"), Some(*v)))
        .collect();
    plain(points, note, false, 3)
}

/// The plain line under the chart naming what its lines are, empty when the
/// series has nothing to fit.
pub fn legend(trend: Trend, shape: Option<&Shape>, over_time: bool) -> String {
    let mut parts: Vec<String> = Vec::new();
    if trend == Trend::Daily {
        parts.push("thin line: each day".into());
        parts.push("bold line: 7-day average".into());
    }
    if let Some(f) = shape {
        if over_time {
            parts.push("dashed line: trend".into());
        }
        parts.push("band: 1 sd".into());
        parts.push(format!("avg {:.0}, sd {:.0}", f.mean, f.sd));
    }
    parts.join("; ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    #[test]
    fn every_view_has_its_shape() {
        let entries = [DayCount {
            day: day(2026, 3, 2),
            count: 12,
        }];
        let p = Preferences::default();
        let now = day(2026, 3, 4);
        let df = DateFormat::default();
        let len = |t| series(t, &entries, &[], now, &p, df).points.len();
        assert_eq!(len(Trend::ThisWeek), 7, "a week");
        assert_eq!(len(Trend::Weekday), 7, "the days of a week");
        assert_eq!(len(Trend::Daily), 60, "sixty days");
        assert_eq!(len(Trend::Monthly), 12, "a year of months");
        assert_eq!(len(Trend::Hourly), 24, "the hours of a day");
    }

    #[test]
    fn only_views_over_time_get_a_trend_line() {
        let p = Preferences::default();
        let at = |t| series(t, &[], &[], day(2026, 3, 4), &p, DateFormat::default()).over_time;
        assert!(at(Trend::Monthly) && at(Trend::Daily));
        assert!(!at(Trend::Weekday) && !at(Trend::Hourly));
    }

    #[test]
    fn the_legend_names_each_line_once_in_one_line() {
        let shape = Shape {
            slope: 0.0,
            intercept: 0.0,
            mean: 450.4,
            sd: 116.0,
        };
        assert_eq!(
            legend(Trend::Monthly, Some(&shape), true),
            "dashed line: trend; band: 1 sd; avg 450, sd 116"
        );
        assert_eq!(
            legend(Trend::Weekday, Some(&shape), false),
            "band: 1 sd; avg 450, sd 116"
        );
        assert!(legend(Trend::Daily, None, true).starts_with("thin line: each day; bold line"));
        assert_eq!(legend(Trend::Monthly, None, true), "");
    }
}
