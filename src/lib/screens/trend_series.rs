//! The Trends section's series: what each view plots. Pure, so the counter
//! screen only draws what comes back.

use chrono::{Datelike, Duration, NaiveDate};

use crate::domain::counter::models::{DayCount, Event};
use crate::domain::counter::series::{self, HourlyBasis};
use crate::domain::date_format::DateFormat;
use crate::domain::preferences::Preferences;
use crate::screens::config;
use crate::screens::counter::Trend;

/// One point: its axis label and its value, `None` for a gap.
pub type Labeled = (String, Option<f64>);

/// What one view plots.
#[derive(Debug, Clone, PartialEq)]
pub struct Series {
    /// The points, left to right.
    pub points: Vec<Labeled>,
    /// A second line over the first (the 7-day average, or last week), or empty.
    pub overlay: Vec<Option<f64>>,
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
fn plain(points: Vec<Labeled>, over_time: bool, label_every: usize) -> Series {
    Series {
        points,
        overlay: Vec::new(),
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
    let last_week = series::week_start(now, p)
        .pred_opt()
        .map(|end| series::this_week(entries, end, p))
        .filter(|week| week.iter().flatten().any(|&count| count > 0));
    Series {
        overlay: last_week.map_or_else(Vec::new, |week| {
            week.iter().map(|v| v.map(f64::from)).collect()
        }),
        ..plain(points, true, 1)
    }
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
    plain(points, false, 1)
}

fn daily(entries: &[DayCount], now: NaiveDate, df: DateFormat) -> Series {
    // Six days more than are drawn, so the first point's average has its
    // whole week.
    let from = now.checked_sub_signed(Duration::days(65)).unwrap_or(now);
    let daily = series::daily(entries, from, now);
    let early = daily.len().saturating_sub(60);
    Series {
        points: daily
            .iter()
            .skip(early)
            .map(|(d, c)| (df.short(*d), Some(f64::from(*c))))
            .collect(),
        overlay: series::rolling_average(&daily, 7)
            .iter()
            .skip(early)
            .map(|(_, v)| Some(*v))
            .collect(),
        over_time: true,
        label_every: 0,
    }
}

fn weekly(entries: &[DayCount], year: i32, p: &Preferences, df: DateFormat) -> Series {
    let points = if p.trend_per_day {
        series::weekly_average(entries, year, p)
            .iter()
            .map(|(d, v)| (df.short(*d), Some(*v)))
            .collect()
    } else {
        series::weekly_totals(entries, year, p)
            .iter()
            .map(|(d, c)| (df.short(*d), Some(f64::from(*c))))
            .collect()
    };
    // A year is about 52 points, so every fifth keeps eight or nine dates
    // along the bottom: enough to place a rise without crowding them.
    plain(points, true, 5)
}

/// The months' axis labels.
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

fn monthly(entries: &[DayCount], year: i32, p: &Preferences) -> Series {
    let points = if p.trend_per_day {
        series::monthly_average(entries, year)
            .iter()
            .zip(MONTHS)
            .map(|(v, n)| (n.to_string(), *v))
            .collect()
    } else {
        series::monthly_totals(entries, year)
            .iter()
            .zip(MONTHS)
            .map(|(m, n)| (n.to_string(), m.map(|(total, _)| f64::from(total))))
            .collect()
    };
    plain(points, true, 1)
}

fn hourly(events: &[Event], now: NaiveDate, p: &Preferences) -> Series {
    let basis = if p.hourly_all_days {
        let first = events.first().map_or(now, |e| e.at.date());
        let days = u32::try_from(
            now.signed_duration_since(first)
                .num_days()
                .saturating_add(1),
        )
        .unwrap_or(1);
        HourlyBasis::AllDays { days }
    } else {
        HourlyBasis::ActiveDays
    };
    let points = series::hourly_average(events, basis)
        .iter()
        .zip(0..)
        .map(|(v, h)| (config::rollover_label(h), Some(*v)))
        .collect();
    plain(points, false, 4)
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
    fn every_point_of_the_seven_day_line_averages_a_whole_week() {
        let now = day(2026, 3, 4);
        // The six days before the first of the 60 drawn, 7 on each.
        let entries: Vec<DayCount> = (60..66)
            .map(|back| DayCount {
                day: now - Duration::days(back),
                count: 7,
            })
            .collect();
        let p = Preferences::default();
        let drawn = series(Trend::Daily, &entries, &[], now, &p, DateFormat::default());
        assert_eq!(drawn.overlay.len(), drawn.points.len());
        assert!(drawn.points.iter().all(|(_, v)| *v == Some(0.0)));
        let first: Vec<_> = drawn.overlay.iter().take(7).copied().collect();
        let falling = [6.0, 5.0, 4.0, 3.0, 2.0, 1.0, 0.0].map(Some);
        assert_eq!(first, falling);
    }

    #[test]
    fn only_views_over_time_get_a_trend_line() {
        let p = Preferences::default();
        let at = |t| series(t, &[], &[], day(2026, 3, 4), &p, DateFormat::default()).over_time;
        assert!(at(Trend::Monthly) && at(Trend::Daily));
        assert!(!at(Trend::Weekday) && !at(Trend::Hourly));
    }
}
