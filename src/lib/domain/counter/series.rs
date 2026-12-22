//! Series behind the trend charts. Pure functions over entries and events,
//! with `today` or a year passed in; the UI picks which to draw.

use std::collections::BTreeMap;

use chrono::{Datelike, Duration, NaiveDate, Timelike, Weekday};

use super::{DayCount, Event};
use crate::domain::preferences::Preferences;

/// One count per day for every day from `from` to `to` inclusive, zero where
/// nothing was logged, so the line has a point for every day.
pub fn daily(entries: &[DayCount], from: NaiveDate, to: NaiveDate) -> Vec<(NaiveDate, u32)> {
    let mut out = Vec::new();
    let mut day = from;
    while day <= to {
        let count = entries.iter().find(|e| e.day == day).map_or(0, |e| e.count);
        out.push((day, count));
        match day.succ_opt() {
            Some(next) => day = next,
            None => break,
        }
    }
    out
}

/// Trailing average over the last `window` points (fewer at the start), the
/// smoothed line that shows the trend under the daily noise.
pub fn rolling_average(series: &[(NaiveDate, u32)], window: usize) -> Vec<(NaiveDate, f64)> {
    let window = window.max(1);
    series
        .iter()
        .enumerate()
        .map(|(i, (day, _))| {
            let start = i.saturating_sub(window.saturating_sub(1));
            let slice = series.get(start..=i).unwrap_or(&[]);
            let sum: u32 = slice.iter().map(|(_, c)| c).sum();
            let n = slice.len().max(1);
            #[expect(
                clippy::as_conversions,
                clippy::cast_precision_loss,
                reason = "counts and indices sit far below 2^53, so the float is exact; std has no From<usize> or From<u64> for f64"
            )]
            let avg = f64::from(sum) / n as f64;
            (*day, avg)
        })
        .collect()
}

/// The first day of the week containing `day`, per the week-start setting.
pub fn week_start(day: NaiveDate, prefs: &Preferences) -> NaiveDate {
    prefs.week_start_of(day)
}

/// Counts for the seven days of the week containing `today`, in the
/// preference's weekday order; days after today are `None` so the line
/// stops at the present.
pub fn this_week(entries: &[DayCount], today: NaiveDate, prefs: &Preferences) -> [Option<u32>; 7] {
    let first = week_start(today, prefs);
    let mut out = [None; 7];
    for (i, slot) in (0i64..).zip(out.iter_mut()) {
        let Some(day) = first.checked_add_signed(Duration::days(i)) else {
            continue;
        };
        if day <= today {
            *slot = Some(entries.iter().find(|e| e.day == day).map_or(0, |e| e.count));
        }
    }
    out
}

/// Total for the seven days ending `end` inclusive.
pub fn window_total(entries: &[DayCount], end: NaiveDate, days: i64) -> u32 {
    let start = end
        .checked_sub_signed(Duration::days(days.saturating_sub(1)))
        .unwrap_or(NaiveDate::MIN);
    entries
        .iter()
        .filter(|e| e.day >= start && e.day <= end)
        .fold(0u32, |acc, e| acc.saturating_add(e.count))
}

/// The biggest week of all time, keyed by its first day; `None` with nothing
/// logged.
pub fn best_week(entries: &[DayCount], prefs: &Preferences) -> Option<DayCount> {
    biggest_by(entries, |day| week_start(day, prefs))
}

/// The biggest calendar month of all time, keyed by its first day; `None`
/// with nothing logged.
pub fn best_month(entries: &[DayCount]) -> Option<DayCount> {
    biggest_by(entries, |day| day.with_day(1).unwrap_or(day))
}

/// The biggest total over the stretches `start_of` sorts the days into, the
/// latest of them on a tie.
fn biggest_by(entries: &[DayCount], start_of: impl Fn(NaiveDate) -> NaiveDate) -> Option<DayCount> {
    let mut totals: BTreeMap<NaiveDate, u32> = BTreeMap::new();
    for e in entries {
        let total = totals.entry(start_of(e.day)).or_default();
        *total = total.saturating_add(e.count);
    }
    totals
        .into_iter()
        .filter(|&(_, count)| count > 0)
        .max_by_key(|&(_, count)| count)
        .map(|(day, count)| DayCount { day, count })
}

/// Average count per active day for each weekday, Monday first, over all
/// entries. `None` for a weekday never logged.
pub fn weekday_average(entries: &[DayCount]) -> [Option<f64>; 7] {
    let mut sums = [0u32; 7];
    let mut days = [0u32; 7];
    for e in entries.iter().filter(|e| e.count > 0) {
        let Ok(i) = usize::try_from(e.day.weekday().num_days_from_monday()) else {
            continue;
        };
        if let (Some(s), Some(d)) = (sums.get_mut(i), days.get_mut(i)) {
            *s = s.saturating_add(e.count);
            *d = d.saturating_add(1);
        }
    }
    let mut out = [None; 7];
    for ((o, sum), n) in out.iter_mut().zip(sums).zip(days) {
        if n > 0 {
            *o = Some(f64::from(sum) / f64::from(n));
        }
    }
    out
}

/// Short weekday names, Monday first, for chart labels.
pub const WEEKDAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

/// The weekday of `day`, as an index into [`WEEKDAYS`].
pub fn weekday_index(day: NaiveDate) -> usize {
    match day.weekday() {
        Weekday::Mon => 0,
        Weekday::Tue => 1,
        Weekday::Wed => 2,
        Weekday::Thu => 3,
        Weekday::Fri => 4,
        Weekday::Sat => 5,
        Weekday::Sun => 6,
    }
}

/// Total per week, keyed by its first day, for the weeks touching `year`.
pub fn weekly_totals(
    entries: &[DayCount],
    year: i32,
    prefs: &Preferences,
) -> Vec<(NaiveDate, u32)> {
    let mut out: Vec<(NaiveDate, u32)> = Vec::new();
    for e in entries.iter().filter(|e| e.day.year() == year) {
        let monday = week_start(e.day, prefs);
        match out.iter_mut().find(|(m, _)| *m == monday) {
            Some((_, total)) => *total = total.saturating_add(e.count),
            None => out.push((monday, e.count)),
        }
    }
    out.sort_by_key(|(m, _)| *m);
    out
}

/// Total and active-day count for each calendar month of `year`. `None`
/// Average per active day for each week of `year`, the weekly twin of
/// [`monthly_average`].
///
/// Per active day rather than per calendar day, so a week with four
/// sessions is not read as four sevenths of itself. Weeks with nothing
/// logged are absent rather than zero, the same as the totals.
#[must_use]
pub fn weekly_average(
    entries: &[DayCount],
    year: i32,
    prefs: &Preferences,
) -> Vec<(NaiveDate, f64)> {
    let mut out: Vec<(NaiveDate, u32, u32)> = Vec::new();
    for e in entries
        .iter()
        .filter(|e| e.day.year() == year && e.count > 0)
    {
        let monday = week_start(e.day, prefs);
        match out.iter_mut().find(|(m, _, _)| *m == monday) {
            Some((_, total, days)) => {
                *total = total.saturating_add(e.count);
                *days = days.saturating_add(1);
            }
            None => out.push((monday, e.count, 1)),
        }
    }
    out.sort_by_key(|(m, _, _)| *m);
    out.into_iter()
        .map(|(m, total, days)| (m, f64::from(total) / f64::from(days.max(1))))
        .collect()
}

/// where nothing was logged that month.
pub fn monthly_totals(entries: &[DayCount], year: i32) -> [Option<(u32, u32)>; 12] {
    let mut sums = [0u32; 12];
    let mut days = [0u32; 12];
    for e in entries
        .iter()
        .filter(|e| e.day.year() == year && e.count > 0)
    {
        let Ok(m) = usize::try_from(e.day.month0()) else {
            continue;
        };
        if let (Some(s), Some(d)) = (sums.get_mut(m), days.get_mut(m)) {
            *s = s.saturating_add(e.count);
            *d = d.saturating_add(1);
        }
    }
    let mut out = [None; 12];
    for ((o, sum), n) in out.iter_mut().zip(sums).zip(days) {
        if n > 0 {
            *o = Some((sum, n));
        }
    }
    out
}

/// Average count per active day, for each calendar month of `year`. `None`
/// where nothing was logged that month, so the line can skip it.
pub fn monthly_average(entries: &[DayCount], year: i32) -> [Option<f64>; 12] {
    let mut sums = [0u32; 12];
    let mut days = [0u32; 12];
    for e in entries
        .iter()
        .filter(|e| e.day.year() == year && e.count > 0)
    {
        let Ok(m) = usize::try_from(e.day.month0()) else {
            continue;
        };
        if let (Some(s), Some(d)) = (sums.get_mut(m), days.get_mut(m)) {
            *s = s.saturating_add(e.count);
            *d = d.saturating_add(1);
        }
    }
    let mut out = [None; 12];
    for ((o, sum), n) in out.iter_mut().zip(sums).zip(days) {
        if n > 0 {
            *o = Some(f64::from(sum) / f64::from(n));
        }
    }
    out
}

/// What a series looks like as a whole: the straight line through it and
/// how far the points scatter around their own average.
///
/// Both are in the chart's own units, over point index, so the UI can draw
/// them without knowing what the points mean.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shape {
    /// Change per point of the least-squares line.
    pub slope: f64,
    /// That line's value at the first point.
    pub intercept: f64,
    /// Average of the points that have a value.
    pub mean: f64,
    /// Population standard deviation around that mean.
    pub sd: f64,
}

impl Shape {
    /// The fitted line at point `i`, never below zero, since none of these
    /// series can be negative and a falling line would otherwise run off
    /// the bottom of the chart.
    #[must_use]
    pub fn at(&self, i: usize) -> f64 {
        #[expect(
            clippy::as_conversions,
            clippy::cast_precision_loss,
            reason = "counts and indices sit far below 2^53, so the float is exact; std has no From<usize> or From<u64> for f64"
        )]
        let x = i as f64;
        (self.intercept + self.slope * x).max(0.0)
    }
}

/// Fits a line and measures the scatter. Gaps are skipped, not read as zero:
/// a day with nothing logged is a day, but a weekday with no data at all is
/// not a weekday averaging zero.
///
/// `None` when fewer than two points have values, where a line through them
/// would be a line through one point.
#[must_use]
pub fn shape(values: &[Option<f64>]) -> Option<Shape> {
    let points: Vec<(f64, f64)> = values
        .iter()
        .enumerate()
        .filter_map(|(i, v)| {
            #[expect(
                clippy::as_conversions,
                clippy::cast_precision_loss,
                reason = "counts and indices sit far below 2^53, so the float is exact; std has no From<usize> or From<u64> for f64"
            )]
            let x = i as f64;
            v.map(|y| (x, y))
        })
        .collect();
    if points.len() < 2 {
        return None;
    }
    #[expect(
        clippy::as_conversions,
        clippy::cast_precision_loss,
        reason = "counts and indices sit far below 2^53, so the float is exact; std has no From<usize> or From<u64> for f64"
    )]
    let n = points.len() as f64;
    let mean_x = points.iter().map(|(x, _)| x).sum::<f64>() / n;
    let mean = points.iter().map(|(_, y)| y).sum::<f64>() / n;
    let mut cov = 0.0;
    let mut var_x = 0.0;
    let mut var_y = 0.0;
    for (x, y) in &points {
        cov += (x - mean_x) * (y - mean);
        var_x += (x - mean_x) * (x - mean_x);
        var_y += (y - mean) * (y - mean);
    }
    // Every x is distinct, so var_x is only zero when there is one point,
    // which the length check already ruled out.
    let slope = if var_x == 0.0 { 0.0 } else { cov / var_x };
    Some(Shape {
        slope,
        intercept: mean - slope * mean_x,
        mean,
        sd: (var_y / n).sqrt(),
    })
}

/// What an hourly average is divided by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HourlyBasis {
    /// Days with at least one tap. A rest day doesn't pull the curve down,
    /// so it reads as "on a day I train, when do I train".
    ActiveDays,
    /// Every calendar day in the span, rest days included, so it reads as
    /// "how many reps does a typical day hold at this hour".
    AllDays {
        /// Length of the span in days, at least 1.
        days: u32,
    },
}

/// Average reps logged in each hour of the day: the sum of positive deltas
/// in that hour divided by the day count `basis` picks. Shows when in the
/// day the reps happen.
pub fn hourly_average(events: &[Event], basis: HourlyBasis) -> [f64; 24] {
    let mut sums = [0i64; 24];
    let mut active: Vec<NaiveDate> = Vec::new();
    for e in events {
        let Ok(h) = usize::try_from(e.at.hour()) else {
            continue;
        };
        if let Some(s) = sums.get_mut(h) {
            *s = s.saturating_add(e.delta.max(0));
        }
        let d = e.at.date();
        if !active.contains(&d) {
            active.push(d);
        }
    }
    let n = match basis {
        HourlyBasis::ActiveDays => active.len().max(1),
        HourlyBasis::AllDays { days } => usize::try_from(days.max(1)).unwrap_or(1),
    };
    let mut out = [0.0; 24];
    for (o, sum) in out.iter_mut().zip(sums) {
        #[expect(
            clippy::as_conversions,
            clippy::cast_precision_loss,
            reason = "counts and indices sit far below 2^53, so the float is exact; std has no From<usize> or From<u64> for f64"
        )]
        let avg = sum as f64 / n as f64;
        *o = avg;
    }
    out
}

#[cfg(test)]
mod tests {
    use chrono::NaiveTime;

    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }
    fn e(y: i32, m: u32, day: u32, count: u32) -> DayCount {
        DayCount {
            day: d(y, m, day),
            count,
        }
    }
    fn ev(y: i32, m: u32, day: u32, h: u32, delta: i64) -> Event {
        Event {
            at: d(y, m, day).and_time(NaiveTime::from_hms_opt(h, 0, 0).unwrap()),
            delta,
        }
    }

    #[test]
    fn this_week_stops_at_today() {
        // 2026-09-16 is a Wednesday.
        let p = Preferences::default();
        let w = this_week(&[e(2026, 9, 14, 5), e(2026, 9, 16, 7)], d(2026, 9, 16), &p);
        assert_eq!(w, [Some(5), Some(0), Some(7), None, None, None, None]);
        let sun = Preferences {
            week_start: Weekday::Sun,
            ..p
        };
        let w = this_week(
            &[e(2026, 9, 13, 9), e(2026, 9, 14, 5)],
            d(2026, 9, 16),
            &sun,
        );
        assert_eq!(w[0], Some(9));
        assert_eq!(w[1], Some(5));
    }

    #[test]
    fn the_best_week_and_month_are_all_time() {
        let entries = [
            e(2025, 3, 2, 40),
            e(2025, 3, 30, 30),
            e(2026, 9, 14, 20),
            e(2026, 9, 16, 25),
        ];
        let p = Preferences::default();
        assert_eq!(best_week(&entries, &p), Some(e(2026, 9, 14, 45)));
        assert_eq!(best_month(&entries), Some(e(2025, 3, 1, 70)));
        assert_eq!(best_month(&[e(2026, 1, 1, 0)]), None);
    }

    #[test]
    fn window_total_is_inclusive() {
        let t = window_total(
            &[e(2026, 9, 10, 1), e(2026, 9, 11, 2), e(2026, 9, 17, 4)],
            d(2026, 9, 17),
            7,
        );
        assert_eq!(t, 6);
    }

    #[test]
    fn weekday_average_groups_by_weekday() {
        // 14th and 21st are Mondays.
        let w = weekday_average(&[e(2026, 9, 14, 10), e(2026, 9, 21, 20), e(2026, 9, 15, 3)]);
        assert!((w[0].unwrap() - 15.0).abs() < f64::EPSILON);
        assert!((w[1].unwrap() - 3.0).abs() < f64::EPSILON);
        assert!(w[2].is_none());
        assert_eq!(weekday_index(d(2026, 9, 20)), 6);
    }

    #[test]
    fn daily_fills_gaps_with_zero() {
        let s = daily(
            &[e(2026, 1, 1, 5), e(2026, 1, 3, 7)],
            d(2026, 1, 1),
            d(2026, 1, 3),
        );
        assert_eq!(
            s,
            vec![(d(2026, 1, 1), 5), (d(2026, 1, 2), 0), (d(2026, 1, 3), 7)]
        );
    }

    #[test]
    fn rolling_average_trails() {
        let s = vec![(d(2026, 1, 1), 2), (d(2026, 1, 2), 4), (d(2026, 1, 3), 6)];
        let r = rolling_average(&s, 2);
        assert!((r[0].1 - 2.0).abs() < f64::EPSILON);
        assert!((r[1].1 - 3.0).abs() < f64::EPSILON);
        assert!((r[2].1 - 5.0).abs() < f64::EPSILON);
    }

    #[test]
    fn weekly_groups_by_monday() {
        // 2026-01-05 is a Monday.
        let s = weekly_totals(
            &[e(2026, 1, 5, 1), e(2026, 1, 7, 2), e(2026, 1, 12, 3)],
            2026,
            &Preferences::default(),
        );
        assert_eq!(s, vec![(d(2026, 1, 5), 3), (d(2026, 1, 12), 3)]);
    }

    #[test]
    fn monthly_totals_pair_total_with_active_days() {
        let m = monthly_totals(
            &[e(2026, 1, 1, 10), e(2026, 1, 2, 20), e(2026, 3, 1, 5)],
            2026,
        );
        assert_eq!(m[0], Some((30, 2)));
        assert_eq!(m[1], None);
        assert_eq!(m[2], Some((5, 1)));
    }

    #[test]
    fn monthly_average_skips_empty_months() {
        let m = monthly_average(
            &[e(2026, 1, 1, 10), e(2026, 1, 2, 20), e(2026, 3, 1, 5)],
            2026,
        );
        assert!((m[0].unwrap() - 15.0).abs() < f64::EPSILON);
        assert!(m[1].is_none());
        assert!((m[2].unwrap() - 5.0).abs() < f64::EPSILON);
    }

    #[test]
    fn hourly_average_over_all_days_counts_rest_days() {
        let evs = [ev(2026, 1, 1, 7, 10), ev(2026, 1, 2, 7, 20)];
        let h = hourly_average(&evs, HourlyBasis::AllDays { days: 4 });
        assert!((h[7] - 7.5).abs() < f64::EPSILON);
    }

    #[test]
    fn hourly_average_is_per_active_day_and_ignores_undo() {
        let evs = [
            ev(2026, 1, 1, 7, 10),
            ev(2026, 1, 1, 7, -1),
            ev(2026, 1, 2, 7, 20),
            ev(2026, 1, 2, 18, 4),
        ];
        let h = hourly_average(&evs, HourlyBasis::ActiveDays);
        assert!((h[7] - 15.0).abs() < f64::EPSILON);
        assert!((h[18] - 2.0).abs() < f64::EPSILON);
        assert!(h[0].abs() < f64::EPSILON);
    }

    #[test]
    fn shape_finds_a_rising_line() {
        let v = [Some(10.0), Some(20.0), Some(30.0), Some(40.0)];
        let f = shape(&v).expect("four points fit");
        assert!((f.slope - 10.0).abs() < 1e-9);
        assert!((f.intercept - 10.0).abs() < 1e-9);
        assert!((f.at(3) - 40.0).abs() < 1e-9);
    }

    #[test]
    fn shape_holds_flat_when_nothing_moves() {
        let v = [Some(7.0); 5];
        let f = shape(&v).expect("five points fit");
        assert!(f.slope.abs() < 1e-9);
        assert!(f.sd.abs() < 1e-9);
        assert!((f.mean - 7.0).abs() < 1e-9);
    }

    #[test]
    fn shape_measures_scatter_around_the_mean() {
        let v = [
            Some(2.0),
            Some(4.0),
            Some(4.0),
            Some(4.0),
            Some(5.0),
            Some(5.0),
            Some(7.0),
            Some(9.0),
        ];
        let f = shape(&v).expect("eight points fit");
        assert!((f.mean - 5.0).abs() < 1e-9);
        assert!((f.sd - 2.0).abs() < 1e-9);
    }

    #[test]
    fn shape_skips_gaps_rather_than_reading_them_as_zero() {
        let with_gap = [Some(10.0), None, Some(30.0)];
        let without = [Some(10.0), Some(30.0)];
        let a = shape(&with_gap).expect("two values fit");
        let b = shape(&without).expect("two values fit");
        // The gap keeps its x position, so the line is half as steep, but
        // the mean is the mean of what is there either way.
        assert!((a.mean - b.mean).abs() < 1e-9);
        assert!((a.slope - 10.0).abs() < 1e-9);
        assert!((b.slope - 20.0).abs() < 1e-9);
    }

    #[test]
    fn shape_needs_two_points() {
        assert!(shape(&[]).is_none());
        assert!(shape(&[Some(5.0)]).is_none());
        assert!(shape(&[Some(5.0), None, None]).is_none());
    }

    #[test]
    fn a_falling_line_stops_at_zero() {
        let v = [Some(10.0), Some(5.0), Some(0.0)];
        let f = shape(&v).expect("three points fit");
        assert!(f.at(9).abs() < f64::EPSILON);
    }

    #[test]
    fn weekly_average_is_per_active_day() {
        // Two days in one week, 10 and 30, is an average of 20, not of
        // 40/7. A week with nothing in it does not appear at all.
        let entries = [e(2026, 9, 21, 10), e(2026, 9, 23, 30), e(2026, 10, 5, 50)];
        let weeks = weekly_average(&entries, 2026, &Preferences::default());
        assert_eq!(weeks.len(), 2, "only the weeks with something logged");
        assert!((weeks[0].1 - 20.0).abs() < f64::EPSILON);
        assert!((weeks[1].1 - 50.0).abs() < f64::EPSILON);
    }
}
