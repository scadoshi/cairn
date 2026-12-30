//! Everything derived from a counter's entries: the odometer reading, this
//! year's numbers, and standing against a yearly goal.
//!
//! All functions take `today` as a parameter. The clock is read once, at the
//! UI edge, so these are testable with fixed dates.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{Datelike, NaiveDate};

use super::{DayCount, Goal};
use crate::domain::preferences::Preferences;

/// Standing against a yearly goal as of `today`.
#[derive(Debug, Clone, PartialEq)]
pub struct Pace {
    /// This year's target: the whole year's goal, or for a counter made this
    /// year the goal's share of the days from its creation day on.
    pub goal: u32,
    /// Where the total should be today to finish exactly on time.
    pub target_today: u32,
    /// Total this year minus the target. Negative means behind.
    pub delta: i64,
    /// Per-day rate over the remaining days (today included) to land exactly
    /// on the goal. Negative once the goal is passed.
    pub needed_per_day: f64,
    /// Goal minus the total so far. Negative once the goal is passed.
    pub remaining: i64,
}

impl Pace {
    /// What is left of the goal, zero once it is reached.
    pub fn left(&self) -> u32 {
        u32::try_from(self.remaining.max(0)).unwrap_or(u32::MAX)
    }

    /// How far past the goal this year's total is, zero until it gets
    /// there.
    pub fn past(&self) -> u32 {
        u32::try_from(self.remaining.saturating_neg().max(0)).unwrap_or(u32::MAX)
    }

    /// Whether this year's total has reached the goal.
    pub fn is_met(&self) -> bool {
        self.remaining <= 0
    }
}

/// One calendar year of a counter.
#[derive(Debug, Clone, PartialEq)]
pub struct YearSummary {
    /// The year.
    pub year: i32,
    /// Total logged that year.
    pub total: u32,
    /// Days elapsed in the year through `today` (or the full year if past).
    pub days_elapsed: u32,
    /// Days in the year: 365 or 366.
    pub days_in_year: u32,
    /// Days the counter has had to log in this year through `today`, or
    /// tomorrow once it is logged. Runs from January 1, or from the creation
    /// day, that day included, in the year the counter was made.
    pub days_counted: u32,
    /// `total / days_counted`.
    pub per_day: f64,
    /// Days with at least one count, out of `days_counted`.
    pub active_days: u32,
    /// Standing against the goal, if one is set and this is the current year.
    pub pace: Option<Pace>,
}

/// The whole picture for one counter as of `today`.
#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    /// Today's count, zero if no row.
    pub today: u32,
    /// The odometer: every entry ever.
    pub lifetime: u32,
    /// Per-day average since the first entry (inclusive) through today, or
    /// tomorrow once it is logged.
    pub lifetime_per_day: f64,
    /// Total for the calendar month containing `today`.
    pub this_month: u32,
    /// The current year.
    pub this_year: YearSummary,
    /// Every year with at least one entry, newest first. Includes the current
    /// year even when it has none.
    pub years: Vec<YearSummary>,
    /// The single biggest day, if any.
    pub best_day: Option<DayCount>,
    /// Consecutive days with a non-zero count through today, or tomorrow once
    /// it is logged. Ends yesterday if today is still empty.
    pub streak: u32,
    /// The longest run of consecutive logged days ever.
    pub longest_streak: u32,
    /// Days since the last logged day; zero if today is logged, `None` if
    /// nothing was ever logged.
    pub days_since_last: Option<u32>,
    /// Active days this year over its counted days, as a fraction 0 to 1.
    pub consistency: f64,
    /// Year-end total if the rest of the year keeps this year's per-day rate,
    /// over the days counted so far plus the days still to come after them.
    pub projected_year_end: u32,
}

impl Summary {
    /// Whether anything has ever been logged. Until then every figure reads
    /// zero, and the screens show a line saying so in place of the rows.
    pub fn has_logged(&self) -> bool {
        self.lifetime > 0
    }
}

/// 365 or 366.
pub fn days_in_year(year: i32) -> u32 {
    if NaiveDate::from_ymd_opt(year, 1, 1).is_some_and(|d| d.leap_year()) {
        366
    } else {
        365
    }
}

fn ratio(total: u32, days: u32) -> f64 {
    if days == 0 {
        0.0
    } else {
        f64::from(total) / f64::from(days)
    }
}

/// The ordinal day this year's figures count from for a counter made on
/// `created_on`: its creation day when made this year (a creation day after
/// `today` counts as today), `None` when made before this year, whose
/// figures count from January 1.
fn start_this_year(created_on: NaiveDate, today: NaiveDate) -> Option<u32> {
    (created_on.year() >= today.year()).then(|| created_on.min(today).ordinal())
}

/// Standing against `goal` given `total_this_year` on `today`, counted from
/// January 1, as for a counter made before this year.
pub fn pace(goal: Goal, total_this_year: u32, today: NaiveDate) -> Pace {
    pace_since(goal, total_this_year, today, NaiveDate::MIN)
}

/// Standing against `goal` given `total_this_year` on `today`, for a counter
/// made on `created_on`.
///
/// A counter made before this year counts from January 1, and its line
/// includes today. A counter made this year counts from its creation day:
/// the year's target is the goal's share of the days from then through
/// December 31, rounded up, and its line includes today as an older
/// counter's does, the creation day included, so a counter made today with
/// nothing logged is behind by one day's share. A creation day after `today`
/// counts as today.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "u32 values widened to u64 or i64 before multiplying or subtracting, so no product or difference can overflow"
)]
pub fn pace_since(
    goal: Goal,
    total_this_year: u32,
    today: NaiveDate,
    created_on: NaiveDate,
) -> Pace {
    let year_len = days_in_year(today.year());
    let day = today.ordinal();
    let full = goal.yearly(year_len);
    let (yearly, due_days) = if let Some(start) = start_this_year(created_on, today) {
        let window = year_len.saturating_sub(start).saturating_add(1);
        let share = (u64::from(full) * u64::from(window)).div_ceil(u64::from(year_len));
        (
            u32::try_from(share).unwrap_or(u32::MAX),
            day.saturating_sub(start).saturating_add(1),
        )
    } else {
        (full, day)
    };
    // full * due_days / year_len, in u64 so a big goal can't overflow u32.
    let target_today = (u64::from(full) * u64::from(due_days) / u64::from(year_len))
        .try_into()
        .unwrap_or(u32::MAX);
    let remaining = i64::from(yearly) - i64::from(total_this_year);
    let days_left = year_len.saturating_sub(day).saturating_add(1).max(1);
    #[expect(
        clippy::as_conversions,
        clippy::cast_precision_loss,
        reason = "counts and indices sit far below 2^53, so the float is exact; std has no From<usize> or From<u64> for f64"
    )]
    let needed_per_day = remaining as f64 / f64::from(days_left);
    Pace {
        goal: yearly,
        target_today,
        delta: i64::from(total_this_year) - i64::from(target_today),
        needed_per_day,
        remaining,
    }
}

/// One year's figures. `through` is the last day they cover, `today` the day
/// the pace is held to.
fn summarize_year(
    entries: &[DayCount],
    year: i32,
    today: NaiveDate,
    through: NaiveDate,
    goal: Option<Goal>,
    created_on: NaiveDate,
) -> YearSummary {
    let in_year = entries.iter().filter(|e| e.day.year() == year);
    let mut total = 0u32;
    let mut active_days = 0u32;
    for e in in_year {
        total = total.saturating_add(e.count);
        if e.count > 0 && e.day <= through {
            active_days = active_days.saturating_add(1);
        }
    }
    let days_in_year = days_in_year(year);
    let days_up_to = |last: NaiveDate| match year.cmp(&last.year()) {
        std::cmp::Ordering::Less => days_in_year,
        std::cmp::Ordering::Greater => 0,
        std::cmp::Ordering::Equal => last.ordinal(),
    };
    let days_elapsed = days_up_to(today);
    let counted_to = days_up_to(through);
    let start = created_on.min(today);
    let days_counted = if start.year() == year {
        counted_to.saturating_sub(start.ordinal()).saturating_add(1)
    } else {
        counted_to
    };
    let pace = match goal {
        Some(g) if year == today.year() => Some(pace_since(g, total, today, created_on)),
        _ => None,
    };
    YearSummary {
        year,
        total,
        days_elapsed,
        days_in_year,
        days_counted,
        per_day: ratio(total, days_counted),
        active_days,
        pace,
    }
}

/// Whether `prev` to `next` is one step of a streak: consecutive days, or
/// separated only by rest days, which neither extend nor break it.
fn adjacent(prev: NaiveDate, next: NaiveDate, prefs: &Preferences) -> bool {
    let mut d = prev;
    loop {
        let Some(n) = d.succ_opt() else {
            return false;
        };
        if n == next {
            return true;
        }
        if !prefs.is_rest(n) {
            return false;
        }
        d = n;
    }
}

fn longest_streak(entries: &[DayCount], prefs: &Preferences) -> u32 {
    let mut days: Vec<NaiveDate> = entries
        .iter()
        .filter(|e| e.count > 0)
        .map(|e| e.day)
        .collect();
    days.sort_unstable();
    days.dedup();
    let mut best = 0u32;
    let mut run = 0u32;
    let mut prev: Option<NaiveDate> = None;
    for d in days {
        run = match prev {
            Some(p) if adjacent(p, d, prefs) => run.saturating_add(1),
            _ => 1,
        };
        best = best.max(run);
        prev = Some(d);
    }
    best
}

/// Consecutive logged days through today, or tomorrow once it is logged,
/// stepping over rest days. An empty today leaves the run up to yesterday,
/// and tomorrow only joins on to a today that is logged or a rest day. Ends
/// at the first day ever logged, so it ends with all seven days set to rest
/// too.
fn streak(entries: &[DayCount], today: NaiveDate, prefs: &Preferences) -> u32 {
    let logged: BTreeSet<NaiveDate> = entries
        .iter()
        .filter(|e| e.count > 0)
        .map(|e| e.day)
        .collect();
    let Some(&first) = logged.first() else {
        return 0;
    };
    let mut n = 0u32;
    let next = today
        .succ_opt()
        .filter(|t| logged.contains(t) && (logged.contains(&today) || prefs.is_rest(today)));
    let mut cursor = next.unwrap_or(today);
    while cursor >= first {
        if logged.contains(&cursor) {
            n = n.saturating_add(1);
        } else if cursor != today && !prefs.is_rest(cursor) {
            // Only today may be empty on a day that counts.
            break;
        }
        match cursor.pred_opt() {
            Some(prev) => cursor = prev,
            None => break,
        }
    }
    n
}

/// Elapsed days of `year` through `today` that are not rest days.
fn counting_days(year: i32, today: NaiveDate, prefs: &Preferences) -> u32 {
    let Some(from) = NaiveDate::from_ymd_opt(year, 1, 1) else {
        return 0;
    };
    let end = if year < today.year() {
        NaiveDate::from_ymd_opt(year, 12, 31).unwrap_or(today)
    } else {
        today
    };
    counting_days_between(from, end, prefs)
}

/// Days from `from` through `end`, both included, that are not rest days.
fn counting_days_between(from: NaiveDate, end: NaiveDate, prefs: &Preferences) -> u32 {
    let mut d = from;
    let mut n = 0u32;
    while d <= end {
        if !prefs.is_rest(d) {
            n = n.saturating_add(1);
        }
        match d.succ_opt() {
            Some(next) => d = next,
            None => break,
        }
    }
    n
}

/// Computes the full [`Summary`] for one counter with default rules.
pub fn summarize(entries: &[DayCount], goal: Option<Goal>, today: NaiveDate) -> Summary {
    summarize_with(entries, goal, today, &Preferences::default())
}

/// Computes the full [`Summary`] for one counter under the given rules:
/// rest days don't break streaks or count against consistency. Pace counts
/// from January 1.
pub fn summarize_with(
    entries: &[DayCount],
    goal: Option<Goal>,
    today: NaiveDate,
    prefs: &Preferences,
) -> Summary {
    summarize_since(entries, goal, NaiveDate::MIN, today, prefs)
}

/// [`summarize_with`] for a counter made on `created_on`, whose pace counts
/// from that day in the year it was made (see [`pace_since`]).
pub fn summarize_since(
    entries: &[DayCount],
    goal: Option<Goal>,
    created_on: NaiveDate,
    today: NaiveDate,
    prefs: &Preferences,
) -> Summary {
    // The last day the figures cover: tomorrow once it holds a log, which a
    // clock set back or a flight west leaves behind, else today.
    let through = today
        .succ_opt()
        .filter(|t| entries.iter().any(|e| e.day == *t && e.count > 0))
        .unwrap_or(today);
    let today_count = entries
        .iter()
        .find(|e| e.day == today)
        .map_or(0, |e| e.count);
    let lifetime = entries
        .iter()
        .fold(0u32, |acc, e| acc.saturating_add(e.count));
    let first_day = entries.iter().map(|e| e.day).min();
    let lifetime_days = first_day
        .and_then(|first| {
            u32::try_from(
                through
                    .signed_duration_since(first)
                    .num_days()
                    .saturating_add(1),
            )
            .ok()
        })
        .unwrap_or(0);
    let this_month = entries
        .iter()
        .filter(|e| e.day.year() == today.year() && e.day.month() == today.month())
        .fold(0u32, |acc, e| acc.saturating_add(e.count));

    let mut year_list: Vec<i32> = entries.iter().map(|e| e.day.year()).collect();
    year_list.push(today.year());
    year_list.sort_unstable();
    year_list.dedup();
    year_list.reverse();
    let years: Vec<YearSummary> = year_list
        .into_iter()
        .map(|y| summarize_year(entries, y, today, through, goal, created_on))
        .collect();
    let this_year = summarize_year(entries, today.year(), today, through, goal, created_on);

    let best_day = entries
        .iter()
        .filter(|e| e.count > 0)
        .max_by_key(|e| (e.count, std::cmp::Reverse(e.day)))
        .copied();
    let last_logged = entries.iter().filter(|e| e.count > 0).map(|e| e.day).max();
    let days_since_last =
        last_logged.and_then(|d| u32::try_from(today.signed_duration_since(d).num_days()).ok());
    // `through` within today's year, which ends on December 31.
    let through_this_year = if through.year() == today.year() {
        through
    } else {
        today
    };
    // From the creation day for a counter made this year, else January 1.
    let counting = match start_this_year(created_on, today).and_then(|s| today.with_ordinal(s)) {
        Some(from) => counting_days_between(from, through_this_year, prefs),
        None => counting_days(today.year(), through_this_year, prefs),
    };
    let consistency = ratio(
        this_year.active_days,
        counting.min(this_year.days_counted).max(1),
    )
    .min(1.0);
    // The days counted so far plus the days after them.
    let to_come = this_year
        .days_in_year
        .saturating_sub(through_this_year.ordinal());
    let window = this_year.days_counted.saturating_add(to_come);
    #[expect(
        clippy::as_conversions,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a per-day rate times the days in a year is never negative, and an f64 to u32 cast saturates rather than wrapping"
    )]
    let projected_year_end = (this_year.per_day * f64::from(window)).round() as u32;

    Summary {
        today: today_count,
        lifetime,
        lifetime_per_day: ratio(lifetime, lifetime_days),
        this_month,
        this_year,
        years,
        best_day,
        streak: streak(entries, today, prefs),
        longest_streak: longest_streak(entries, prefs),
        days_since_last,
        consistency,
        projected_year_end,
    }
}

/// One day's total across several counters, newest last.
///
/// The home screen's figures are about the day rather than any one counter,
/// so they run over this instead of over each counter in turn. Days that only
/// some counters logged still appear, carrying the counters that did.
///
/// Every list is assumed sorted by day, which is how the store returns them.
pub fn merge_days<'a>(per_counter: impl IntoIterator<Item = &'a [DayCount]>) -> Vec<DayCount> {
    let mut totals: BTreeMap<NaiveDate, u32> = BTreeMap::new();
    for entries in per_counter {
        for e in entries {
            let slot = totals.entry(e.day).or_insert(0);
            *slot = slot.saturating_add(e.count);
        }
    }
    totals
        .into_iter()
        .map(|(day, count)| DayCount { day, count })
        .collect()
}

/// What today still needs to hit `goal`, and whether it is already there.
///
/// Weekly and yearly goals are spread evenly across their period, so this is
/// the daily share rounded up: finishing the year needs every day to clear the
/// average, and rounding down would quietly let a goal slip.
pub fn remaining_today(goal: Goal, today_count: u32, days_in_year: u32) -> u32 {
    goal.daily_target(days_in_year).saturating_sub(today_count)
}

/// Whether a goal set per year is already reached at `year_total` of
/// `year_target`, which leaves nothing due for the rest of the year. A goal
/// per day or per week asks its share every day, however far the year is.
pub fn is_year_finished(goal: Goal, year_total: u32, year_target: u32) -> bool {
    matches!(goal, Goal::PerYear(_)) && year_total >= year_target
}

/// What `summary`'s counter still has due today toward `goal`: its daily share
/// less today's count, or nothing once [`is_year_finished`].
pub fn due_today(goal: Goal, summary: &Summary, days_in_year: u32) -> u32 {
    let year = &summary.this_year;
    let finished = year
        .pace
        .as_ref()
        .is_some_and(|p| is_year_finished(goal, year.total, p.goal));
    if finished {
        0
    } else {
        remaining_today(goal, summary.today, days_in_year)
    }
}

/// How much of `delta` a day holding `today_count` can actually take.
///
/// A day never goes below zero, so subtracting more than is there only takes
/// what is there, and subtracting from an empty day changes nothing. Callers
/// use this for both the store write and the message they show, so the two
/// always agree.
pub fn applied_delta(today_count: u32, delta: i64) -> i64 {
    if delta >= 0 {
        return delta;
    }
    // Negate first, then clamp, then negate back. Doing it in one step reads
    // as `-(delta.min(n))`, which turns a subtraction into an addition.
    let wanted = delta.saturating_neg();
    wanted.min(i64::from(today_count)).saturating_neg()
}

/// One counter's inputs for the figures that span all of them.
#[derive(Debug, Clone, Copy)]
pub struct CounterDays<'a> {
    /// That counter's goal, if it has one.
    pub goal: Option<Goal>,
    /// Its whole history, sorted by day.
    pub entries: &'a [DayCount],
}

/// Today across every counter at once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Across {
    /// Everything logged today, all counters summed.
    pub logged_today: u32,
    /// Every entry ever, all counters summed.
    pub lifetime: u32,
    /// Counters with nothing left due today (see [`due_today`]).
    pub goals_met: usize,
    /// Counters that have a goal at all, the denominator for `goals_met`.
    pub with_goals: usize,
    /// Consecutive days with something logged on any counter.
    pub streak: u32,
}

/// The home screen's headline figures.
///
/// The streak here is deliberately not the best of the per-counter streaks.
/// It merges every counter's history by day first, so it counts days you
/// logged anything at all, which is the run that is actually hard to break
/// and the one worth showing above a list.
///
/// Reading the entries is the caller's job; this only does the arithmetic,
/// which is what makes it testable. Every counter counts as made before this
/// year; [`across_counters_since`] takes their creation days.
pub fn across_counters(
    counters: &[CounterDays<'_>],
    today: NaiveDate,
    prefs: &Preferences,
) -> Across {
    let since: Vec<_> = counters.iter().map(|&c| (c, NaiveDate::MIN)).collect();
    across_counters_since(&since, today, prefs)
}

/// [`across_counters`] for counters each paired with the day it was made, so
/// each is held to its own target for the year (see [`pace_since`]).
pub fn across_counters_since(
    counters: &[(CounterDays<'_>, NaiveDate)],
    today: NaiveDate,
    prefs: &Preferences,
) -> Across {
    let days = days_in_year(today.year());
    let mut out = Across::default();

    for (c, created_on) in counters {
        let s = summarize_since(c.entries, c.goal, *created_on, today, prefs);
        out.logged_today = out.logged_today.saturating_add(s.today);
        out.lifetime = out.lifetime.saturating_add(s.lifetime);
        if let Some(g) = c.goal {
            out.with_goals = out.with_goals.saturating_add(1);
            if due_today(g, &s, days) == 0 {
                out.goals_met = out.goals_met.saturating_add(1);
            }
        }
    }

    let merged = merge_days(counters.iter().map(|(c, _)| c.entries));
    out.streak = summarize_with(&merged, None, today, prefs).streak;
    out
}

/// Whether this tap is the one that finished the day.
///
/// True only when the day was short before and is not after. Firing from the
/// tap rather than from render state is what keeps this free: there is no
/// celebrated-today flag to store or clear, and reopening the app on a day
/// already finished celebrates nothing.
pub fn crosses_goal(goal: Goal, before: u32, applied: i64, days_in_year: u32) -> bool {
    if applied <= 0 {
        return false;
    }
    let after = u64::from(before).saturating_add(applied.unsigned_abs());
    let after = u32::try_from(after).unwrap_or(u32::MAX);
    remaining_today(goal, before, days_in_year) > 0
        && remaining_today(goal, after, days_in_year) == 0
}

/// How far through a goal is worth marking, in percent.
///
/// Fractions of the goal rather than round rep counts, so the marks mean
/// the same thing to someone doing 50 a day as to someone doing 500.
pub const GOAL_MARKS: [u32; 10] = [10, 20, 30, 40, 50, 60, 70, 80, 90, 100];

/// Whether this tap took the total past `threshold`.
///
/// Upward only, so a minus that drops back under a line and a plus that
/// re-crosses it do not announce it twice. Same shape as
/// [`crosses_goal`], and for the same reason: asked of the tap, not of the
/// screen, so nothing has to be stored to remember what was already said.
#[must_use]
pub fn crosses(threshold: u64, before: u64, applied: i64) -> bool {
    if applied <= 0 || threshold == 0 {
        return false;
    }
    let after = before.saturating_add(applied.unsigned_abs());
    before < threshold && after >= threshold
}

/// The furthest mark of the year's goal this tap went past, in percent.
///
/// The furthest rather than each: a big enough tap can clear two at once,
/// and "40%" says everything "30%" would have.
///
/// `goal` is the yearly equivalent, so a per-day or per-week goal is
/// measured the same way: what the whole year asks for.
#[must_use]
pub fn goal_mark_crossed(goal: u32, year_total_before: u32, applied: i64) -> Option<u32> {
    GOAL_MARKS.into_iter().rev().find(|pct| {
        // Rounded up: a mark between two counts is reached at the higher one.
        let threshold = u64::from(goal)
            .saturating_mul(u64::from(*pct))
            .div_ceil(100);
        crosses(threshold, u64::from(year_total_before), applied)
    })
}

#[cfg(test)]
mod tests {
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

    #[test]
    fn empty_counter_is_all_zero() {
        let s = summarize(&[], None, d(2026, 9, 19));
        assert_eq!(s.lifetime, 0);
        assert_eq!(s.today, 0);
        assert_eq!(s.streak, 0);
        assert_eq!(s.best_day, None);
        assert_eq!(s.years.len(), 1);
        assert_eq!(s.this_year.days_elapsed, 262);
        assert!(s.this_year.per_day.abs() < f64::EPSILON);
        assert!(!s.has_logged());
    }

    #[test]
    fn one_count_ever_is_something_logged() {
        let s = summarize(&[e(2025, 3, 2, 1)], None, d(2026, 9, 19));
        assert!(s.has_logged(), "a count last year still counts");
    }

    #[test]
    fn lifetime_spans_years_and_per_day_uses_first_entry() {
        let entries = [e(2025, 12, 31, 10), e(2026, 1, 1, 20), e(2026, 1, 2, 30)];
        let s = summarize(&entries, None, d(2026, 1, 2));
        assert_eq!(s.lifetime, 60);
        // 3 days inclusive
        assert!((s.lifetime_per_day - 20.0).abs() < f64::EPSILON);
        assert_eq!(s.this_year.total, 50);
        assert_eq!(s.this_month, 50);
        assert_eq!(
            s.years.iter().map(|y| y.year).collect::<Vec<_>>(),
            vec![2026, 2025]
        );
        assert_eq!(s.years[1].days_elapsed, 365);
        assert_eq!(s.today, 30);
    }

    #[test]
    fn year_per_day_divides_by_days_elapsed() {
        let entries = [e(2026, 1, 1, 100)];
        let s = summarize(&entries, None, d(2026, 1, 10));
        assert!((s.this_year.per_day - 10.0).abs() < f64::EPSILON);
        assert_eq!(s.this_year.active_days, 1);
    }

    #[test]
    fn pace_on_track_and_behind() {
        let goal = Goal::per_year(3650).unwrap();
        // Day 100 of a 365-day year: target is 1000.
        let p = pace(goal, 1000, d(2026, 4, 10));
        assert_eq!(d(2026, 4, 10).ordinal(), 100);
        assert_eq!(p.target_today, 1000);
        assert_eq!(p.delta, 0);
        assert_eq!(p.remaining, 2650);
        // 266 days left including today.
        assert!((p.needed_per_day - 2650.0 / 266.0).abs() < 1e-9);

        let behind = pace(goal, 900, d(2026, 4, 10));
        assert_eq!(behind.delta, -100);
    }

    #[test]
    fn per_day_goal_targets_exactly_day_times_rate() {
        let goal = Goal::per_day(10).unwrap();
        let p = pace(goal, 950, d(2026, 4, 10));
        assert_eq!(p.goal, 3650);
        assert_eq!(p.target_today, 1000);
        assert_eq!(p.delta, -50);
        // A per-day goal behind pace still needs more than the base rate.
        assert!(p.needed_per_day > 10.0);
    }

    #[test]
    fn pace_past_the_goal_goes_negative() {
        let goal = Goal::per_year(10).unwrap();
        let p = pace(goal, 12, d(2026, 6, 1));
        assert_eq!(p.remaining, -2);
        assert!(p.needed_per_day < 0.0);
    }

    #[test]
    fn past_the_goal_counts_how_far_past() {
        let goal = Goal::per_year(10).unwrap();
        let past = pace(goal, 12, d(2026, 6, 1));
        assert_eq!((past.left(), past.past()), (0, 2));
        assert!(past.is_met());
        let exact = pace(goal, 10, d(2026, 6, 1));
        assert_eq!((exact.left(), exact.past()), (0, 0));
        assert!(exact.is_met(), "landing on the goal meets it");
        let short = pace(goal, 4, d(2026, 6, 1));
        assert_eq!((short.left(), short.past()), (6, 0));
        assert!(!short.is_met());
    }

    #[test]
    fn leap_year_uses_366() {
        let goal = Goal::per_year(366).unwrap();
        let p = pace(goal, 0, d(2028, 12, 31));
        assert_eq!(p.target_today, 366);
        assert!((p.needed_per_day - 366.0).abs() < f64::EPSILON);
    }

    #[test]
    fn pace_only_on_current_year() {
        let goal = Goal::per_year(100).unwrap();
        let s = summarize(&[e(2025, 5, 5, 1)], Some(goal), d(2026, 1, 1));
        assert!(s.this_year.pace.is_some());
        assert!(s.years[1].pace.is_none());
    }

    #[test]
    fn streak_counts_back_from_today_or_yesterday() {
        let entries = [e(2026, 9, 17, 1), e(2026, 9, 18, 1), e(2026, 9, 19, 1)];
        let p = Preferences::default();
        assert_eq!(streak(&entries, d(2026, 9, 19), &p), 3);
        // Today empty, yesterday counted: streak still alive.
        assert_eq!(streak(&entries, d(2026, 9, 20), &p), 3);
        // Two days gap: broken.
        assert_eq!(streak(&entries, d(2026, 9, 21), &p), 0);
        // Zero rows don't count.
        let with_zero = [e(2026, 9, 18, 0), e(2026, 9, 19, 5)];
        assert_eq!(streak(&with_zero, d(2026, 9, 19), &p), 1);
    }

    #[test]
    fn rest_days_neither_break_nor_extend_streaks() {
        use chrono::Weekday;
        // Fri 18, Sat 19, skip Sun 20 (rest), Mon 21.
        let entries = [e(2026, 9, 18, 1), e(2026, 9, 19, 1), e(2026, 9, 21, 1)];
        let p = Preferences::default().toggle_rest(Weekday::Sun);
        assert_eq!(streak(&entries, d(2026, 9, 21), &p), 3);
        assert_eq!(longest_streak(&entries, &p), 3);
        assert_eq!(longest_streak(&entries, &Preferences::default()), 2);
        // Consistency ignores rest days in the denominator: 3 of 3 counting days.
        let s = summarize_with(&entries, None, d(2026, 9, 21), &p);
        let counting = counting_days(2026, d(2026, 9, 21), &p);
        assert!(
            (s.consistency - 3.0 / f64::from(counting.min(s.this_year.days_elapsed))).abs() < 1e-9
        );
    }

    #[test]
    fn longest_streak_and_days_since_last() {
        let entries = [
            e(2026, 9, 1, 1),
            e(2026, 9, 2, 1),
            e(2026, 9, 3, 1),
            e(2026, 9, 10, 1),
        ];
        let s = summarize(&entries, None, d(2026, 9, 13));
        assert_eq!(s.longest_streak, 3);
        assert_eq!(s.streak, 0);
        assert_eq!(s.days_since_last, Some(3));
        assert!(
            summarize(&[], None, d(2026, 9, 13))
                .days_since_last
                .is_none()
        );
    }

    #[test]
    fn consistency_and_projection() {
        // 10 days in, logged 5 of them, 100 total: 10/day -> 3650 by year end.
        let entries: Vec<DayCount> = (1..=5).map(|day| e(2026, 1, day, 20)).collect();
        let s = summarize(&entries, None, d(2026, 1, 10));
        assert!((s.consistency - 0.5).abs() < f64::EPSILON);
        assert_eq!(s.projected_year_end, 3650);
    }

    #[test]
    fn best_day_prefers_earliest_on_tie() {
        let entries = [e(2026, 1, 1, 50), e(2026, 1, 2, 50), e(2026, 1, 3, 10)];
        let s = summarize(&entries, None, d(2026, 1, 3));
        assert_eq!(s.best_day, Some(e(2026, 1, 1, 50)));
    }

    #[test]
    fn crossing_the_goal_fires_once_on_the_tap_that_does_it() {
        let goal = Goal::per_day(100).unwrap();
        // The tap that lands on it, and the one that sails past it.
        assert!(crosses_goal(goal, 90, 10, 365));
        assert!(crosses_goal(goal, 90, 50, 365));
        // Short before and short after.
        assert!(!crosses_goal(goal, 10, 10, 365));
        // Already finished: every later tap is silent.
        assert!(!crosses_goal(goal, 100, 10, 365));
        assert!(!crosses_goal(goal, 250, 10, 365));
    }

    #[test]
    fn subtracting_never_celebrates() {
        let goal = Goal::per_day(100).unwrap();
        assert!(!crosses_goal(goal, 150, -10, 365));
        assert!(!crosses_goal(goal, 100, -1, 365));
        // A tap that applied nothing is not a crossing either.
        assert!(!crosses_goal(goal, 90, 0, 365));
    }

    #[test]
    fn a_weekly_goal_crosses_at_its_daily_share() {
        // 20,000 a week is 2,858 a day once rounded up.
        let goal = Goal::per_week(20_000).unwrap();
        assert!(!crosses_goal(goal, 2_800, 50, 365));
        assert!(crosses_goal(goal, 2_800, 58, 365));
    }

    #[test]
    fn subtracting_never_takes_more_than_the_day_holds() {
        assert_eq!(applied_delta(25, -10), -10);
        assert_eq!(applied_delta(4, -10), -4);
        assert_eq!(applied_delta(0, -10), 0);
    }

    #[test]
    fn adding_is_never_clamped() {
        assert_eq!(applied_delta(0, 10), 10);
        assert_eq!(applied_delta(999, 1), 1);
    }

    fn cd(goal: Option<Goal>, entries: &[DayCount]) -> CounterDays<'_> {
        CounterDays { goal, entries }
    }

    #[test]
    fn a_finished_year_leaves_nothing_due_today() {
        let today = d(2026, 12, 22);
        let entries = [e(2026, 3, 1, 150)];
        let due = |goal| due_today(goal, &summarize(&entries, Some(goal), today), 365);
        assert_eq!(due(Goal::PerYear(100)), 0, "150 of 100");
        assert_eq!(due(Goal::PerYear(150)), 0, "landing on it finishes it");
        assert_eq!(due(Goal::PerYear(151)), 1, "one short");
        assert_eq!(due(Goal::PerDay(10)), 10, "a goal per day asks every day");
    }

    #[test]
    fn a_finished_year_counts_as_met_against_the_counters_own_target() {
        // 365 a year made on July 2: its own target is about half.
        let entries = [e(2026, 8, 1, 200)];
        let counter = cd(Some(Goal::PerYear(365)), &entries);
        let (today, p) = (d(2026, 12, 22), Preferences::default());
        let met = |made| across_counters_since(&[(counter, made)], today, &p).goals_met;
        assert_eq!(met(d(2026, 7, 2)), 1);
        assert_eq!(met(NaiveDate::MIN), 0, "200 of 365");
    }

    #[test]
    fn across_counters_sums_today_and_lifetime() {
        let a = [e(2026, 1, 1, 10), e(2026, 1, 2, 5)];
        let b = [e(2026, 1, 2, 7)];
        let got = across_counters(
            &[cd(None, &a), cd(None, &b)],
            d(2026, 1, 2),
            &Preferences::default(),
        );
        assert_eq!(got.logged_today, 12);
        assert_eq!(got.lifetime, 22);
    }

    #[test]
    fn only_counters_with_a_goal_count_toward_goals_met() {
        let met = [e(2026, 1, 2, 100)];
        let short = [e(2026, 1, 2, 3)];
        let none = [e(2026, 1, 2, 999)];
        let goal = Goal::per_day(100).unwrap();
        let got = across_counters(
            &[
                cd(Some(goal), &met),
                cd(Some(goal), &short),
                cd(None, &none),
            ],
            d(2026, 1, 2),
            &Preferences::default(),
        );
        assert_eq!(
            got.with_goals, 2,
            "the counter without a goal is not a denominator"
        );
        assert_eq!(got.goals_met, 1);
    }

    #[test]
    fn the_streak_spans_counters_rather_than_taking_the_best_one() {
        // Neither counter ran three days alone. Together they did.
        let a = [e(2026, 1, 1, 1), e(2026, 1, 2, 1)];
        let b = [e(2026, 1, 3, 1)];
        let today = d(2026, 1, 3);
        let got = across_counters(
            &[cd(None, &a), cd(None, &b)],
            today,
            &Preferences::default(),
        );
        assert_eq!(got.streak, 3);
        // The best single counter only reaches 2: a's run ends yesterday,
        // which still counts because today is allowed to be empty, and b has
        // just the one day.
        assert_eq!(summarize(&a, None, today).streak, 2);
        assert_eq!(summarize(&b, None, today).streak, 1);
    }

    #[test]
    fn across_nothing_is_all_zero() {
        let got = across_counters(&[], d(2026, 1, 2), &Preferences::default());
        assert_eq!(got, Across::default());
    }

    #[test]
    fn merging_sums_shared_days_and_keeps_lone_ones() {
        let a = [e(2026, 1, 1, 10), e(2026, 1, 3, 5)];
        let b = [e(2026, 1, 1, 7), e(2026, 1, 2, 1)];
        let merged = merge_days([a.as_slice(), b.as_slice()]);
        assert_eq!(
            merged,
            vec![e(2026, 1, 1, 17), e(2026, 1, 2, 1), e(2026, 1, 3, 5)]
        );
    }

    #[test]
    fn merging_nothing_is_empty() {
        assert_eq!(merge_days(std::iter::empty()).len(), 0);
    }

    #[test]
    fn remaining_counts_down_to_met() {
        let goal = Goal::per_day(100).unwrap();
        assert_eq!(remaining_today(goal, 0, 365), 100);
        assert_eq!(remaining_today(goal, 40, 365), 60);
        assert_eq!(remaining_today(goal, 100, 365), 0);
        assert_eq!(remaining_today(goal, 250, 365), 0);
    }

    #[test]
    fn a_weekly_goal_spreads_over_seven_days() {
        // 20,000 a week is 2,857.14 a day, so the day is not done until 2,858.
        let goal = Goal::per_week(20_000).unwrap();
        assert_eq!(goal.daily_target(365), 2_858);
        assert_eq!(remaining_today(goal, 0, 365), 2_858);
        assert_eq!(remaining_today(goal, 2_857, 365), 1);
        assert_eq!(remaining_today(goal, 2_858, 365), 0);
        // An exact multiple of seven must not round up a spurious extra rep.
        assert_eq!(Goal::per_week(70).unwrap().daily_target(365), 10);
    }

    #[test]
    fn a_yearly_goal_rounds_its_daily_share_up() {
        // 1000/365 is 2.74 a day. Logging two would leave the year short, so
        // the day is not done until three.
        let goal = Goal::per_year(1000).unwrap();
        assert_eq!(remaining_today(goal, 0, 365), 3);
        assert_eq!(remaining_today(goal, 2, 365), 1);
        assert_eq!(remaining_today(goal, 3, 365), 0);
    }

    #[test]
    fn crossing_is_upward_only() {
        assert!(crosses(100, 90, 20));
        assert!(crosses(100, 0, 100), "landing exactly on it counts");
        assert!(!crosses(100, 100, 20), "already past");
        assert!(!crosses(100, 120, -30), "falling back under says nothing");
        assert!(!crosses(100, 90, 0));
    }

    #[test]
    fn a_big_tap_reports_the_furthest_mark_it_cleared() {
        // 10,000 a year, at 900, plus 3,200: past 10% and 20% and 30%.
        assert_eq!(goal_mark_crossed(10_000, 900, 3_200), Some(40));
    }

    #[test]
    fn marks_only_fire_on_the_tap_that_passes_them() {
        assert_eq!(goal_mark_crossed(10_000, 990, 10), Some(10));
        assert_eq!(goal_mark_crossed(10_000, 1_000, 10), None, "already past");
        assert_eq!(goal_mark_crossed(10_000, 900, 50), None, "not there yet");
    }

    #[test]
    fn the_last_mark_is_the_goal_itself() {
        assert_eq!(goal_mark_crossed(10_000, 9_990, 10), Some(100));
        assert_eq!(goal_mark_crossed(10_000, 10_000, 500), None);
    }

    #[test]
    fn marks_are_in_order_and_end_at_the_whole_goal() {
        assert!(GOAL_MARKS.windows(2).all(|w| w[0] < w[1]));
        assert_eq!(GOAL_MARKS.last().copied(), Some(100));
    }
}

#[cfg(test)]
mod pace_since_tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    #[test]
    fn a_counter_made_today_is_one_share_behind_and_asks_one_days_share() {
        let today = d(2026, 12, 19);
        let p = pace_since(Goal::per_day(10).unwrap(), 0, today, today);
        // 13 days from December 19 through 31.
        assert_eq!(p.goal, 130);
        assert_eq!(p.target_today, 10);
        assert_eq!(p.delta, -10, "today's share is due on the day it is made");
        assert!(
            (p.needed_per_day - 10.0).abs() < 1e-9,
            "{}",
            p.needed_per_day
        );
    }

    #[test]
    fn a_big_yearly_goal_made_in_december_asks_its_daily_share() {
        let today = d(2026, 12, 19);
        let p = pace_since(Goal::per_year(3_650_000).unwrap(), 0, today, today);
        assert_eq!(p.goal, 130_000);
        assert_eq!(p.delta, -10_000);
        assert!(
            (p.needed_per_day - 10_000.0).abs() < 1e-9,
            "{}",
            p.needed_per_day
        );
        let from_january = pace(Goal::per_year(3_650_000).unwrap(), 0, today);
        assert!(from_january.needed_per_day > 280_000.0);
    }

    #[test]
    fn a_counter_made_mid_year_counts_the_days_since() {
        let made = d(2026, 7, 1);
        assert_eq!(made.ordinal(), 182);
        let p = pace_since(Goal::per_day(10).unwrap(), 1000, d(2026, 12, 19), made);
        // 184 days from July 1 through December 31; 172 of them through today.
        assert_eq!(p.goal, 1840);
        assert_eq!(p.target_today, 1720);
        assert_eq!(p.delta, -720);
        assert_eq!(p.remaining, 840);
        assert!((p.needed_per_day - 840.0 / 13.0).abs() < 1e-9);
    }

    #[test]
    fn the_days_share_falls_due_on_the_day() {
        let made = d(2026, 1, 1);
        let goal = Goal::per_day(10).unwrap();
        assert_eq!(pace_since(goal, 0, made, made).target_today, 10);
        assert_eq!(pace_since(goal, 0, d(2026, 1, 2), made).target_today, 20);
        assert_eq!(pace_since(goal, 0, made, made).goal, 3650);
    }

    #[test]
    fn a_counter_made_before_this_year_counts_from_january() {
        let today = d(2026, 4, 10);
        for goal in [
            Goal::per_year(3650).unwrap(),
            Goal::per_week(70).unwrap(),
            Goal::per_day(10).unwrap(),
        ] {
            for made in [d(2025, 3, 1), d(2025, 12, 31), NaiveDate::MIN] {
                assert_eq!(
                    pace_since(goal, 900, today, made),
                    pace(goal, 900, today),
                    "{goal:?} made {made}"
                );
            }
        }
    }

    #[test]
    fn a_creation_day_after_today_counts_as_today() {
        let today = d(2026, 12, 19);
        let goal = Goal::per_day(10).unwrap();
        assert_eq!(
            pace_since(goal, 0, today, d(2026, 12, 25)),
            pace_since(goal, 0, today, today)
        );
        assert_eq!(
            pace_since(goal, 0, today, d(2027, 2, 1)),
            pace_since(goal, 0, today, today)
        );
    }

    #[test]
    fn a_rounded_share_never_lets_the_goal_slip() {
        // 1000 a year from July 1: 184/365 of it is 504.1, asked as 505.
        let p = pace_since(
            Goal::per_year(1000).unwrap(),
            0,
            d(2026, 7, 1),
            d(2026, 7, 1),
        );
        assert_eq!(p.goal, 505);
    }

    #[test]
    fn the_summary_carries_the_creation_day_into_this_years_pace() {
        let today = d(2026, 12, 19);
        let entries = [DayCount {
            day: today,
            count: 4,
        }];
        let per_day = Goal::per_day(10).unwrap();
        let goal = Some(per_day);
        let prefs = Preferences::default();
        let since = summarize_since(&entries, goal, today, today, &prefs);
        assert_eq!(since.this_year.pace.as_ref().map(|p| p.delta), Some(-6));
        let from_january = summarize_with(&entries, goal, today, &prefs);
        assert_eq!(from_january.this_year.pace, Some(pace(per_day, 4, today)));
        assert!(since.years.iter().skip(1).all(|y| y.pace.is_none()));
    }
}

#[cfg(test)]
mod creation_day_tests {
    use chrono::Weekday;

    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    /// `count` on every day from `from` through `to`.
    fn every_day(from: NaiveDate, to: NaiveDate, count: u32) -> Vec<DayCount> {
        from.iter_days()
            .take_while(|day| *day <= to)
            .map(|day| DayCount { day, count })
            .collect()
    }

    #[test]
    fn a_first_year_keeps_its_rate_once_it_is_past() {
        let made = d(2025, 7, 1);
        let entries = every_day(made, d(2026, 1, 1), 10);
        let s = summarize_since(&entries, None, made, d(2026, 1, 1), &Preferences::default());
        let counted: Vec<_> = s.years.iter().map(|y| (y.year, y.days_counted)).collect();
        // July 1 through December 31, then January 1 alone.
        assert_eq!(counted, vec![(2026, 1), (2025, 184)]);
        for y in &s.years {
            assert!((y.per_day - 10.0).abs() < 1e-9, "{}: {}", y.year, y.per_day);
        }
    }

    #[test]
    fn a_mid_year_counter_rates_and_projects_from_its_creation_day() {
        let (made, today) = (d(2026, 7, 1), d(2026, 12, 19));
        let entries = every_day(made, today, 10);
        let goal = Some(Goal::per_day(10).unwrap());
        let s = summarize_since(&entries, goal, made, today, &Preferences::default());
        // July 1 through December 19.
        assert_eq!(s.this_year.days_counted, 172);
        assert_eq!(
            s.this_year.days_elapsed, 353,
            "the year's day stays the calendar's"
        );
        assert!(
            (s.this_year.per_day - 10.0).abs() < 1e-9,
            "{}",
            s.this_year.per_day
        );
        assert!((s.consistency - 1.0).abs() < 1e-9, "{}", s.consistency);
        let target = s.this_year.pace.as_ref().map(|p| p.goal);
        assert_eq!(
            Some(s.projected_year_end),
            target,
            "10 a day lands on 1,840"
        );
    }

    #[test]
    fn half_the_days_since_creation_is_half_consistency() {
        let (made, today) = (d(2026, 7, 1), d(2026, 12, 19));
        let entries: Vec<DayCount> = every_day(made, today, 10).into_iter().step_by(2).collect();
        let s = summarize_since(&entries, None, made, today, &Preferences::default());
        assert_eq!(s.this_year.active_days, 86);
        assert!((s.consistency - 0.5).abs() < 1e-9, "{}", s.consistency);
    }

    #[test]
    fn a_counter_made_today_rates_its_one_day() {
        let today = d(2026, 12, 19);
        let entries = [DayCount {
            day: today,
            count: 10,
        }];
        let s = summarize_since(&entries, None, today, today, &Preferences::default());
        assert_eq!(s.this_year.days_counted, 1);
        assert!((s.this_year.per_day - 10.0).abs() < 1e-9);
        // 13 days from December 19 through 31.
        assert_eq!(s.projected_year_end, 130);
        assert!((s.consistency - 1.0).abs() < 1e-9);
    }

    #[test]
    fn rest_days_since_creation_leave_the_denominator() {
        let (made, today) = (d(2026, 12, 7), d(2026, 12, 19));
        assert_eq!(made.weekday(), Weekday::Mon);
        let prefs = Preferences::default().toggle_rest(Weekday::Sun);
        // Every day but Sunday, December 13.
        let entries: Vec<DayCount> = every_day(made, today, 1)
            .into_iter()
            .filter(|e| e.day.weekday() != Weekday::Sun)
            .collect();
        let s = summarize_since(&entries, None, made, today, &prefs);
        assert!((s.consistency - 1.0).abs() < 1e-9, "{}", s.consistency);
    }

    #[test]
    fn a_counter_made_before_this_year_is_unchanged() {
        let today = d(2026, 12, 19);
        let entries = every_day(d(2025, 3, 1), today, 10);
        let prefs = Preferences::default().toggle_rest(Weekday::Sat);
        for goal in [
            None,
            Some(Goal::per_day(10).unwrap()),
            Some(Goal::per_year(1000).unwrap()),
        ] {
            for made in [d(2025, 3, 1), d(2025, 12, 31)] {
                let mut since = summarize_since(&entries, goal, made, today, &prefs);
                let whole = summarize_with(&entries, goal, today, &prefs);
                // The first year alone counts from the creation day.
                for (first, full) in since.years.iter_mut().zip(&whole.years) {
                    if first.year == made.year() {
                        assert_eq!(first.days_counted, 366 - made.ordinal(), "made {made}");
                        first.days_counted = full.days_counted;
                        first.per_day = full.per_day;
                    }
                }
                assert_eq!(since, whole, "{goal:?} made {made}");
                assert_eq!(since.this_year.days_counted, since.this_year.days_elapsed);
            }
        }
    }

    #[test]
    fn logging_the_days_share_on_the_creation_day_reads_on_pace() {
        let today = d(2026, 12, 19);
        let goal = Goal::per_day(10).unwrap();
        assert_eq!(pace_since(goal, 10, today, today).delta, 0);
        assert_eq!(
            pace_since(goal, 15, today, today).delta,
            5,
            "past the share is ahead"
        );
    }

    #[test]
    fn a_counter_that_logs_its_share_every_day_is_on_pace_whatever_its_year() {
        let today = d(2026, 12, 19);
        let goal = Goal::per_day(10).unwrap();
        // Through today: 1 day from December 19, 172 from July 1, 353 from January 1.
        for (made, logged) in [
            (today, 10),
            (d(2026, 7, 1), 1720),
            (d(2026, 1, 1), 3530),
            (d(2025, 3, 1), 3530),
        ] {
            assert_eq!(
                pace_since(goal, logged, today, made).delta,
                0,
                "made {made}"
            );
        }
    }

    #[test]
    fn past_years_of_a_counter_made_this_year_count_whole_years() {
        // Entries imported from before the creation day.
        let (made, today) = (d(2026, 7, 1), d(2026, 12, 19));
        let entries = [DayCount {
            day: d(2025, 5, 5),
            count: 365,
        }];
        let s = summarize_since(&entries, None, made, today, &Preferences::default());
        let last_year = s.years.iter().find(|y| y.year == 2025).unwrap();
        assert_eq!(last_year.days_counted, 365);
        assert!((last_year.per_day - 1.0).abs() < 1e-9);
    }
}

#[cfg(test)]
mod every_day_rest_tests {
    use std::sync::mpsc;
    use std::thread;
    use std::time::Duration;

    use chrono::Weekday;

    use super::*;

    /// How long a summary may take before it counts as never ending.
    const LIMIT: Duration = Duration::from_secs(1);

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    fn on(day: NaiveDate) -> DayCount {
        DayCount { day, count: 1 }
    }

    /// Preferences with all seven days set to rest.
    fn all_rest() -> Preferences {
        [
            Weekday::Mon,
            Weekday::Tue,
            Weekday::Wed,
            Weekday::Thu,
            Weekday::Fri,
            Weekday::Sat,
            Weekday::Sun,
        ]
        .into_iter()
        .fold(Preferences::default(), Preferences::toggle_rest)
    }

    /// The summary on 2026-12-30 with every day a rest day, failing past [`LIMIT`].
    fn summary(entries: Vec<DayCount>) -> Summary {
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let _ = tx.send(summarize_with(&entries, None, d(2026, 12, 30), &all_rest()));
        });
        rx.recv_timeout(LIMIT)
            .expect("the summary should end at the first day logged")
    }

    #[test]
    fn nothing_logged_has_no_streak() {
        assert_eq!(summary(Vec::new()).streak, 0);
    }

    #[test]
    fn the_streak_counts_logged_days_and_steps_over_empty_ones() {
        let days = [d(2026, 12, 28), d(2026, 12, 20), d(2026, 1, 1)];
        let s = summary(days.map(on).to_vec());
        assert_eq!(s.streak, 3);
        assert_eq!(s.longest_streak, 3);
    }

    #[test]
    fn a_day_emptied_to_zero_is_not_the_first_day() {
        let emptied = DayCount {
            day: d(2020, 1, 1),
            count: 0,
        };
        assert_eq!(summary(vec![emptied, on(d(2026, 12, 1))]).streak, 1);
    }

    #[test]
    fn ten_years_of_days_end_too() {
        let days: Vec<DayCount> = d(2016, 12, 31)
            .iter_days()
            .take_while(|day| *day <= d(2026, 12, 30))
            .map(on)
            .collect();
        let logged = u32::try_from(days.len()).unwrap();
        assert_eq!(summary(days).streak, logged);
    }
}

#[cfg(test)]
mod small_goal_tests {
    use super::*;

    #[test]
    fn a_mark_waits_until_it_is_reached() {
        // 12 a year: the 3rd is 25%, the 4th 33%.
        assert_eq!(goal_mark_crossed(12, 2, 1), Some(20));
        assert_eq!(goal_mark_crossed(12, 3, 1), Some(30));
        // 5 a year: each one is 20%.
        assert_eq!(goal_mark_crossed(5, 0, 1), Some(20));
        assert_eq!(goal_mark_crossed(5, 4, 1), Some(100));
    }

    #[test]
    fn no_goal_is_told_a_tenth_it_has_not_reached() {
        for goal in 1..=400u32 {
            for before in 0..goal {
                let after = before + 1;
                // The last tenth reached by `after`, when `before` was short of it.
                let tenths = after * 10 / goal;
                let expected = (tenths > before * 10 / goal).then_some(tenths * 10);
                assert_eq!(
                    goal_mark_crossed(goal, before, 1),
                    expected,
                    "goal {goal}, from {before} to {after}"
                );
            }
        }
    }
}

#[cfg(test)]
mod logged_tomorrow_tests {
    use chrono::Weekday;

    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    fn logged(days: &[NaiveDate], count: u32) -> Vec<DayCount> {
        days.iter().map(|&day| DayCount { day, count }).collect()
    }

    #[test]
    fn an_entry_dated_tomorrow_counts_its_day_too() {
        let entries = logged(&[d(2026, 1, 1), d(2026, 1, 2)], 3);
        let s = summarize(&entries, None, d(2026, 1, 1));
        assert_eq!((s.this_year.active_days, s.this_year.days_counted), (2, 2));
        assert!((s.this_year.per_day - 3.0).abs() < f64::EPSILON);
        assert!((s.lifetime_per_day - 3.0).abs() < f64::EPSILON);
        assert!((s.consistency - 1.0).abs() < f64::EPSILON);
        assert_eq!(s.projected_year_end, 3 * 365);
        assert_eq!(s.this_year.days_elapsed, 1, "the pace stays on today");

        // The same on the day the counter was made.
        let made = d(2026, 6, 10);
        let entries = logged(&[made, d(2026, 6, 11)], 3);
        let s = summarize_since(&entries, None, made, made, &Preferences::default());
        assert_eq!((s.this_year.active_days, s.this_year.days_counted), (2, 2));
        assert!((s.consistency - 1.0).abs() < f64::EPSILON);
        assert_eq!(s.projected_year_end, 3 * 205, "June 10 to December 31");
    }

    #[test]
    fn an_empty_row_dated_tomorrow_counts_nothing() {
        let today = d(2026, 1, 1);
        let mut entries = logged(&[today], 3);
        entries.extend(logged(&[d(2026, 1, 2)], 0));
        let s = summarize(&entries, None, today);
        assert_eq!((s.this_year.active_days, s.this_year.days_counted), (1, 1));
        assert_eq!(s.streak, 1);
    }

    #[test]
    fn a_streak_runs_into_tomorrow() {
        let run = [d(2026, 9, 17), d(2026, 9, 18), d(2026, 9, 19)];
        let mut days = run.to_vec();
        days.push(d(2026, 9, 20));
        let s = summarize(&logged(&days, 1), None, d(2026, 9, 19));
        assert_eq!((s.streak, s.longest_streak), (4, 4));

        // Today still empty: the run up to yesterday, never past the best.
        let mut days = run.to_vec();
        days.push(d(2026, 9, 21));
        let entries = logged(&days, 1);
        let s = summarize(&entries, None, d(2026, 9, 20));
        assert_eq!((s.streak, s.longest_streak), (3, 3));

        // Unless today, a Sunday, is a rest day.
        let rest = Preferences::default().toggle_rest(Weekday::Sun);
        let s = summarize_with(&entries, None, d(2026, 9, 20), &rest);
        assert_eq!((s.streak, s.longest_streak), (4, 4));
    }

    #[test]
    fn new_year_s_day_logged_early_has_a_rate() {
        let entries = logged(&[d(2026, 12, 31), d(2027, 1, 1)], 3);
        let s = summarize(&entries, None, d(2026, 12, 31));
        let next = s.years.first().unwrap();
        assert_eq!(
            (next.year, next.active_days, next.days_counted),
            (2027, 1, 1)
        );
        assert!((next.per_day - 3.0).abs() < f64::EPSILON);
        assert_eq!(
            (s.this_year.active_days, s.this_year.days_counted),
            (1, 365)
        );
        assert_eq!(s.projected_year_end, 3, "2026 has no days to come");
    }
}
