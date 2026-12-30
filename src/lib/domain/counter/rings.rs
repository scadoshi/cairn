//! A goal's progress over the periods Home's rings draw: today, this week,
//! this month and this year, each against its share of the goal.
//!
//! Every period's target comes from the same goal, so a 10 a day counter asks
//! 70 of a week, 310 of a 31-day month and the year's target of the year.

use chrono::{Datelike, NaiveDate};

use super::{DayCount, Goal, stats};
use crate::domain::preferences::Preferences;

/// The stretch of time a ring counts over.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Period {
    /// Today, after the rollover hour.
    Day,
    /// The week holding today, from the preferred first weekday.
    Week,
    /// The calendar month holding today.
    Month,
    /// The calendar year holding today.
    Year,
}

impl Period {
    /// Inside out, the order the rings and their figures appear in.
    pub const ALL: [Self; 4] = [Self::Day, Self::Week, Self::Month, Self::Year];

    /// The label over the period's figure.
    pub fn label(self) -> &'static str {
        match self {
            Self::Day => "today",
            Self::Week => "week",
            Self::Month => "month",
            Self::Year => "year",
        }
    }

    /// A short name for classes.
    pub fn key(self) -> &'static str {
        match self {
            Self::Day => "day",
            Self::Week => "week",
            Self::Month => "month",
            Self::Year => "year",
        }
    }
}

/// What one period has logged and what it was asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ring {
    /// The period counted.
    pub period: Period,
    /// Logged in the whole period, a day dated after today included.
    pub count: u32,
    /// The goal's share of the period, at least 1; 0 for a period inside a year
    /// already finished (see [`stats::is_year_finished`]), which asks nothing.
    pub target: u32,
}

impl Ring {
    /// The share filled, 0 to 1. Past the target the ring stays full.
    pub fn fraction(&self) -> f64 {
        if self.target == 0 {
            return 1.0;
        }
        (f64::from(self.count) / f64::from(self.target)).min(1.0)
    }

    /// Whether the period has reached its target.
    pub fn is_met(&self) -> bool {
        self.count >= self.target
    }
}

/// Days in the month holding `day`: 28 to 31.
pub fn days_in_month(day: NaiveDate) -> u32 {
    let (y, m) = (day.year(), day.month());
    let next = if m == 12 {
        NaiveDate::from_ymd_opt(y.saturating_add(1), 1, 1)
    } else {
        NaiveDate::from_ymd_opt(y, m.saturating_add(1), 1)
    };
    let first = NaiveDate::from_ymd_opt(y, m, 1);
    match (first, next) {
        (Some(first), Some(next)) => {
            u32::try_from(next.signed_duration_since(first).num_days()).unwrap_or(30)
        }
        _ => 30,
    }
}

/// The goal's share of a stretch of `days` days in a year of `days_in_year`.
fn share(goal: Goal, days: u32, days_in_year: u32) -> u32 {
    match goal {
        Goal::PerDay(n) => n.saturating_mul(days),
        Goal::PerWeek(n) | Goal::PerYear(n) => {
            let per = if let Goal::PerWeek(_) = goal {
                7
            } else {
                days_in_year.max(1)
            };
            let total = f64::from(n) * f64::from(days) / f64::from(per);
            #[expect(
                clippy::as_conversions,
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "a goal's share of some days is never negative, and an f64 to u32 cast saturates rather than wrapping"
            )]
            let rounded = total.round() as u32;
            rounded
        }
    }
}

/// What `entries` logged in the whole `period` holding `today`. An entry dated
/// after today counts, as it does in the year's total: a clock set back or a
/// flight west leaves one.
pub fn period_count(
    entries: &[DayCount],
    period: Period,
    today: NaiveDate,
    prefs: &Preferences,
) -> u32 {
    let week_from = prefs.week_start_of(today);
    let keep = |d: NaiveDate| match period {
        Period::Day => d == today,
        Period::Week => d >= week_from && d.signed_duration_since(week_from).num_days() < 7,
        Period::Month => d.year() == today.year() && d.month() == today.month(),
        Period::Year => d.year() == today.year(),
    };
    entries
        .iter()
        .filter(|e| keep(e.day))
        .fold(0u32, |acc, e| acc.saturating_add(e.count))
}

/// The ring for each of `periods` toward `goal` as of `today`. `year_target`
/// is this year's target, the one the year chip shows (smaller for a counter
/// made this year). Once a goal per year is reached, the shorter periods ask
/// nothing and their rings are full.
pub fn rings(
    entries: &[DayCount],
    goal: Goal,
    year_target: u32,
    today: NaiveDate,
    prefs: &Preferences,
    periods: &[Period],
) -> Vec<Ring> {
    let days_in_year = stats::days_in_year(today.year());
    let year_total = period_count(entries, Period::Year, today, prefs);
    let finished = stats::is_year_finished(goal, year_total, year_target);
    periods
        .iter()
        .map(|&period| {
            let target = match period {
                Period::Day | Period::Week | Period::Month if finished => 0,
                Period::Day => goal.daily_target(days_in_year).max(1),
                Period::Week => share(goal, 7, days_in_year).max(1),
                Period::Month => share(goal, days_in_month(today), days_in_year).max(1),
                Period::Year => year_target.max(1),
            };
            Ring {
                period,
                count: period_count(entries, period, today, prefs),
                target,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, m, d).unwrap()
    }

    #[test]
    fn each_period_counts_its_own_days_against_its_share() {
        let entries = [
            DayCount {
                day: day(11, 30),
                count: 7,
            },
            DayCount {
                day: day(12, 1),
                count: 5,
            },
            DayCount {
                day: day(12, 21),
                count: 4,
            },
            DayCount {
                day: day(12, 22),
                count: 3,
            },
        ];
        let prefs = Preferences::default();
        let got = rings(
            &entries,
            Goal::PerDay(10),
            3650,
            day(12, 22),
            &prefs,
            &Period::ALL,
        );
        let counts: Vec<(u32, u32)> = got.iter().map(|r| (r.count, r.target)).collect();
        // Monday start: Dec 22 2026 is a Tuesday, so the week is the 21st on.
        assert_eq!(counts, [(3, 10), (7, 70), (12, 310), (19, 3650)], "{got:?}");
    }

    #[test]
    fn a_finished_year_asks_nothing_of_the_day_or_the_month() {
        let entries = [DayCount {
            day: day(3, 1),
            count: 150,
        }];
        let prefs = Preferences::default();
        let at = |goal, year_target| {
            rings(
                &entries,
                goal,
                year_target,
                day(12, 22),
                &prefs,
                &Period::ALL,
            )
        };
        let done = at(Goal::PerYear(100), 100);
        assert!(
            done.iter().all(|r| r.is_met() && r.fraction() >= 1.0),
            "{done:?}"
        );
        let targets: Vec<u32> = done.iter().map(|r| r.target).collect();
        assert_eq!(targets, [0, 0, 0, 100]);
        let short = at(Goal::PerYear(1000), 1000);
        assert!(short.iter().all(|r| r.target > 0 && !r.is_met()));
        let daily = at(Goal::PerDay(1), 100);
        assert_eq!(
            daily.first().map(|r| (r.count, r.target)),
            Some((0, 1)),
            "a goal per day asks today's share all year"
        );
    }

    #[test]
    fn a_ring_past_its_target_stays_full_and_met() {
        let r = Ring {
            period: Period::Day,
            count: 15,
            target: 10,
        };
        assert!(r.is_met());
        assert!((r.fraction() - 1.0).abs() < f64::EPSILON);
    }

    #[test]
    fn an_entry_dated_tomorrow_counts_in_the_ring_as_in_the_year() {
        let prefs = Preferences::default();
        let entries = [
            DayCount {
                day: day(12, 22),
                count: 3,
            },
            DayCount {
                day: day(12, 23),
                count: 4,
            },
        ];
        let at = |period| period_count(&entries, period, day(12, 22), &prefs);
        assert_eq!(Period::ALL.map(at), [3, 7, 7, 7]);
        let year = stats::summarize(&entries, None, day(12, 22))
            .this_year
            .total;
        assert_eq!(at(Period::Year), year);
    }

    #[test]
    fn an_entry_seven_days_on_is_next_week() {
        let prefs = Preferences::default();
        let monday = day(12, 21);
        let count = |on| {
            period_count(
                &[DayCount { day: on, count: 4 }],
                Period::Week,
                monday,
                &prefs,
            )
        };
        assert_eq!(count(day(12, 27)), 4, "the week's last day");
        assert_eq!(count(day(12, 28)), 0, "the next week's first");
    }
}
