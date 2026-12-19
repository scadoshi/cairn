//! What a counter and a day's entry are.

use chrono::{NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::domain::preferences::Celebration;

/// Why a value could not be constructed.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ValidationError {
    /// Counter names must have at least one non-whitespace character.
    #[error("counter name cannot be empty")]
    EmptyName,
    /// Counter names are capped so they fit a nav row and a CSV filename.
    #[error("counter name cannot be longer than {max} characters")]
    NameTooLong {
        /// The cap that was exceeded.
        max: usize,
    },
    /// A goal of zero means "no goal"; use `None` for that instead.
    #[error("goal must be at least 1")]
    ZeroGoal,
    /// Two buttons that move the count by nearly the same amount are not
    /// worth the width they cost.
    #[error("the big step must be larger than the step")]
    BigStepNotLarger,
    /// Steps come from a fixed menu so the buttons stay readable.
    #[error("step must be one of {allowed}", allowed = Step::allowed_list())]
    BadStep,
}

/// Row id of a counter in the store.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CounterId(pub i64);

impl std::fmt::Display for CounterId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A trimmed, non-empty counter name.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CounterName(String);

impl CounterName {
    /// Longest name accepted, in characters.
    ///
    /// Short because the name has to share a line with something else
    /// everywhere it appears: a toast beside the delta, a card title beside
    /// the goal tag, a header beside the hint. Forty-eight fit none of them.
    pub const MAX_LEN: usize = 24;

    /// Trims and validates.
    ///
    /// # Errors
    ///
    /// [`ValidationError::EmptyName`] when `raw` is blank after trimming, and
    /// [`ValidationError::NameTooLong`] when it is longer than [`Self::MAX_LEN`] characters.
    pub fn new(raw: &str) -> Result<Self, ValidationError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(ValidationError::EmptyName);
        }
        if trimmed.chars().count() > Self::MAX_LEN {
            return Err(ValidationError::NameTooLong { max: Self::MAX_LEN });
        }
        Ok(Self(trimmed.to_string()))
    }

    /// The name as text.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Lowercase, dashes for anything that is not alphanumeric. For filenames.
    pub fn slug(&self) -> String {
        let mut out = String::with_capacity(self.0.len());
        let mut last_dash = true;
        for c in self.0.chars() {
            if c.is_alphanumeric() {
                out.extend(c.to_lowercase());
                last_dash = false;
            } else if !last_dash {
                out.push('-');
                last_dash = true;
            }
        }
        out.trim_end_matches('-').to_string()
    }
}

impl std::fmt::Display for CounterName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// A target, at least 1, expressed the way the person thinks about it:
/// "5000 this year" or "15 a day". Pace math converts either to a yearly
/// figure for the year in question, so a per-day goal is exact on leap years.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Goal {
    /// Total for the calendar year.
    PerYear(u32),
    /// Reps every week; the yearly total is this times the weeks in the year.
    PerWeek(u32),
    /// Reps every day; the yearly total is this times the days in the year.
    PerDay(u32),
}

impl Goal {
    /// Rejects zero.
    ///
    /// # Errors
    ///
    /// [`ValidationError::ZeroGoal`] when `n` is zero.
    pub fn per_year(n: u32) -> Result<Self, ValidationError> {
        if n == 0 {
            return Err(ValidationError::ZeroGoal);
        }
        Ok(Self::PerYear(n))
    }

    /// Rejects zero.
    ///
    /// # Errors
    ///
    /// [`ValidationError::ZeroGoal`] when `n` is zero.
    pub fn per_week(n: u32) -> Result<Self, ValidationError> {
        if n == 0 {
            return Err(ValidationError::ZeroGoal);
        }
        Ok(Self::PerWeek(n))
    }

    /// Rejects zero.
    ///
    /// # Errors
    ///
    /// [`ValidationError::ZeroGoal`] when `n` is zero.
    pub fn per_day(n: u32) -> Result<Self, ValidationError> {
        if n == 0 {
            return Err(ValidationError::ZeroGoal);
        }
        Ok(Self::PerDay(n))
    }

    /// The target for a full year of `days_in_year` days.
    pub fn yearly(self, days_in_year: u32) -> u32 {
        match self {
            Self::PerYear(n) => n,
            // 365 days is 52.14 weeks; round rather than floor so 100 a week
            // reads as 5,214, not 5,200.
            Self::PerWeek(n) => {
                let total = f64::from(n) * f64::from(days_in_year) / 7.0;
                #[expect(
                    clippy::as_conversions,
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "a weekly goal over a year is never negative, and an f64 to u32 cast saturates rather than wrapping"
                )]
                let rounded = total.round() as u32;
                rounded
            }
            Self::PerDay(n) => n.saturating_mul(days_in_year),
        }
    }

    /// The daily rate the goal implies in a year of `days_in_year` days.
    pub fn daily(self, days_in_year: u32) -> f64 {
        match self {
            Self::PerYear(n) => f64::from(n) / f64::from(days_in_year.max(1)),
            Self::PerWeek(n) => f64::from(n) / 7.0,
            Self::PerDay(n) => f64::from(n),
        }
    }

    /// What a single day has to clear for the goal to stay on track, rounded
    /// up.
    ///
    /// Integer arithmetic rather than [`Self::daily`] rounded, because this
    /// decides whether a day counts as done and a float there would make the
    /// answer depend on the rounding mode. Rounding up rather than to nearest:
    /// a year of days that each fell a fraction short would miss the goal.
    pub fn daily_target(self, days_in_year: u32) -> u32 {
        let ceil_div = |n: u32, d: u32| n.div_ceil(d.max(1));
        match self {
            Self::PerDay(n) => n,
            Self::PerWeek(n) => ceil_div(n, 7),
            Self::PerYear(n) => ceil_div(n, days_in_year),
        }
    }

    /// Both figures as separate strings, the one entered first: `15/day` then
    /// `5,475/year`, or `10,000/year` then `27.4/day`.
    pub fn parts(self, days_in_year: u32) -> [String; 2] {
        use super::format;
        match self {
            Self::PerYear(n) => [
                format!("{}/year", format::compact(n)),
                format!("{}/day", format::rate(self.daily(days_in_year))),
            ],
            Self::PerWeek(n) => [
                format!("{}/week", format::compact(n)),
                format!("{}/year", format::compact(self.yearly(days_in_year))),
            ],
            Self::PerDay(n) => [
                format!("{}/day", format::compact(n)),
                format!("{}/year", format::compact(self.yearly(days_in_year))),
            ],
        }
    }

    /// [`Goal::parts`] for a year whose target is `target`, which is less
    /// than the whole year's goal for a counter made this year: the year
    /// figure then reads `1,840 this year`, so it adds up with what is left.
    pub fn parts_toward(self, days_in_year: u32, target: u32) -> [String; 2] {
        use super::format;
        if target == self.yearly(days_in_year) {
            return self.parts(days_in_year);
        }
        let this_year = format!("{} this year", format::compact(target));
        match self {
            Self::PerYear(_) => [
                this_year,
                format!("{}/day", format::rate(self.daily(days_in_year))),
            ],
            Self::PerWeek(n) => [format!("{}/week", format::compact(n)), this_year],
            Self::PerDay(n) => [format!("{}/day", format::compact(n)), this_year],
        }
    }

    /// Both figures in one string, for prose: "15/day, 5,475/year".
    pub fn label(self, days_in_year: u32) -> String {
        self.parts(days_in_year).join(", ")
    }

    /// The goal in every period, day then week then year, each formatted:
    /// whole numbers grouped, derived fractions to one decimal. `entered`
    /// says which of the three is the one typed in.
    pub fn breakdown(self, days_in_year: u32) -> [(String, bool); 3] {
        use super::format;
        let days = f64::from(days_in_year.max(1));
        let (day, week, year) = match self {
            Self::PerDay(n) => (f64::from(n), f64::from(n) * 7.0, f64::from(n) * days),
            Self::PerWeek(n) => (f64::from(n) / 7.0, f64::from(n), f64::from(n) * days / 7.0),
            Self::PerYear(n) => (f64::from(n) / days, f64::from(n) * 7.0 / days, f64::from(n)),
        };
        let show = |v: f64, exact: bool| {
            #[expect(
                clippy::as_conversions,
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "a goal rate is never negative, and an f64 to u32 cast saturates rather than wrapping"
            )]
            let whole = v.round() as u32;
            if exact || (v - v.round()).abs() < 1e-9 {
                format::thousands(whole)
            } else {
                format::rate(v)
            }
        };
        let unit = |v: f64, exact: bool, suffix: &str| format!("{}/{suffix}", show(v, exact));
        [
            (
                unit(day, matches!(self, Self::PerDay(_)), "day"),
                matches!(self, Self::PerDay(_)),
            ),
            (
                unit(week, matches!(self, Self::PerWeek(_)), "week"),
                matches!(self, Self::PerWeek(_)),
            ),
            (
                unit(year, matches!(self, Self::PerYear(_)), "year"),
                matches!(self, Self::PerYear(_)),
            ),
        ]
    }
}

impl std::fmt::Display for Goal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::PerYear(n) => write!(f, "{n}/year"),
            Self::PerWeek(n) => write!(f, "{n}/week"),
            Self::PerDay(n) => write!(f, "{n}/day"),
        }
    }
}

/// How much one tap adds, from a fixed menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Step(u32);

impl Step {
    /// The menu.
    pub const ALLOWED: [u32; 9] = [1, 5, 10, 20, 25, 30, 40, 50, 100];

    /// Rejects anything not on the menu.
    ///
    /// # Errors
    ///
    /// [`ValidationError::BadStep`] when `n` is not in [`Self::ALLOWED`].
    pub fn new(n: u32) -> Result<Self, ValidationError> {
        if Self::ALLOWED.contains(&n) {
            Ok(Self(n))
        } else {
            Err(ValidationError::BadStep)
        }
    }

    /// The menu as prose, for error messages. Built from [`Self::ALLOWED`]
    /// so the two cannot drift.
    pub fn allowed_list() -> String {
        Self::ALLOWED
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// The amount.
    pub fn get(self) -> u32 {
        self.0
    }
}

impl Default for Step {
    fn default() -> Self {
        Self(1)
    }
}

/// Checks a big step against the step it sits beside.
///
/// `None` is always fine: a counter without a big step keeps the
/// three-button bar. A big step that is not larger is rejected, because two
/// buttons moving the count by nearly the same amount are not worth the
/// width they cost.
///
/// # Errors
///
/// [`ValidationError::BigStepNotLarger`] when `big` is set and not larger than `step`.
pub fn check_big_step(step: Step, big: Option<Step>) -> Result<Option<Step>, ValidationError> {
    match big {
        Some(b) if b.get() <= step.get() => Err(ValidationError::BigStepNotLarger),
        other => Ok(other),
    }
}

/// A thing being counted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Counter {
    /// Store id.
    pub id: CounterId,
    /// Display name.
    pub name: CounterName,
    /// Optional target.
    pub goal: Option<Goal>,
    /// How much one tap adds.
    pub step: Step,
    /// A second, larger step, shown outside the first on the bar. `None`
    /// leaves the counter with the three-button bar it had.
    pub big_step: Option<Step>,
    /// What happens when this counter's day is finished. `None` follows the
    /// app-wide setting in Config.
    pub celebration: Option<Celebration>,
    /// Day the counter was created; the odometer starts here.
    pub created_on: NaiveDate,
}

/// One tap: when it happened and by how much the count moved. Entries are
/// the per-day rollup; events are what hour-of-day statistics read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Event {
    /// Local wall-clock time of the tap.
    pub at: NaiveDateTime,
    /// Signed change; -1 for an undo.
    pub delta: i64,
}

/// One counter's total for one day. Also the CSV row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DayCount {
    /// Calendar day, local time.
    pub day: NaiveDate,
    /// Total logged that day.
    pub count: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_step_menu_is_sorted_and_unique() {
        let mut sorted = Step::ALLOWED;
        sorted.sort_unstable();
        assert_eq!(sorted, Step::ALLOWED, "the picker renders them in order");
        let unique: std::collections::HashSet<_> = Step::ALLOWED.iter().collect();
        assert_eq!(unique.len(), Step::ALLOWED.len(), "a duplicate in the menu");
        assert!(
            Step::ALLOWED.iter().all(|n| *n > 0),
            "a step of zero moves nothing"
        );
    }

    #[test]
    fn the_error_message_lists_the_real_menu() {
        let msg = ValidationError::BadStep.to_string();
        for n in Step::ALLOWED {
            assert!(msg.contains(&n.to_string()), "{n} missing from {msg:?}");
        }
    }

    #[test]
    fn a_big_step_has_to_be_bigger() {
        let ten = Step::new(10).unwrap();
        assert_eq!(check_big_step(ten, None), Ok(None));
        assert_eq!(
            check_big_step(ten, Step::new(25).ok()),
            Ok(Step::new(25).ok())
        );
        assert_eq!(
            check_big_step(ten, Step::new(10).ok()),
            Err(ValidationError::BigStepNotLarger),
            "the same size twice is two buttons doing one job"
        );
        assert_eq!(
            check_big_step(ten, Step::new(5).ok()),
            Err(ValidationError::BigStepNotLarger)
        );
    }

    #[test]
    fn name_trims_and_rejects_empty() {
        assert_eq!(
            CounterName::new("  pull-ups ").unwrap().as_str(),
            "pull-ups"
        );
        assert_eq!(CounterName::new("   "), Err(ValidationError::EmptyName));
    }

    #[test]
    fn name_caps_length() {
        let long = "x".repeat(CounterName::MAX_LEN + 1);
        assert!(matches!(
            CounterName::new(&long),
            Err(ValidationError::NameTooLong { .. })
        ));
    }

    #[test]
    fn slug_is_filename_safe() {
        assert_eq!(CounterName::new("Pull Ups!").unwrap().slug(), "pull-ups");
        assert_eq!(CounterName::new("  a  b ").unwrap().slug(), "a-b");
    }

    #[test]
    fn step_comes_from_the_menu() {
        assert_eq!(Step::new(25).unwrap().get(), 25);
        assert_eq!(Step::new(3), Err(ValidationError::BadStep));
        assert_eq!(Step::default().get(), 1);
    }

    #[test]
    fn goal_rejects_zero() {
        assert_eq!(Goal::per_year(0), Err(ValidationError::ZeroGoal));
        assert_eq!(Goal::per_day(0), Err(ValidationError::ZeroGoal));
    }

    #[test]
    fn goal_yearly_scales_per_day_by_the_year_length() {
        assert_eq!(Goal::per_year(5000).unwrap().yearly(365), 5000);
        assert_eq!(Goal::per_day(10).unwrap().yearly(365), 3650);
        assert_eq!(Goal::per_day(10).unwrap().yearly(366), 3660);
        assert_eq!(Goal::per_week(100).unwrap().yearly(365), 5214);
        assert_eq!(Goal::per_week(0), Err(ValidationError::ZeroGoal));
        assert_eq!(
            Goal::per_week(100).unwrap().label(365),
            "100/week, 5,214/year"
        );
        assert_eq!(Goal::per_day(15).unwrap().to_string(), "15/day");
        assert_eq!(Goal::per_year(5000).unwrap().to_string(), "5000/year");
        assert_eq!(Goal::per_day(15).unwrap().label(365), "15/day, 5,475/year");
        assert_eq!(
            Goal::per_year(3650).unwrap().label(365),
            "3,650/year, 10.0/day"
        );
    }
}

#[cfg(test)]
mod parts_toward_tests {
    use super::*;

    #[test]
    fn a_smaller_target_takes_the_years_place() {
        assert_eq!(
            Goal::per_day(10).unwrap().parts_toward(365, 1840),
            ["10/day".to_owned(), "1,840 this year".to_owned()]
        );
        assert_eq!(
            Goal::per_week(70).unwrap().parts_toward(365, 1840),
            ["70/week".to_owned(), "1,840 this year".to_owned()]
        );
        assert_eq!(
            Goal::per_year(3650).unwrap().parts_toward(365, 1840),
            ["1,840 this year".to_owned(), "10.0/day".to_owned()]
        );
    }

    #[test]
    fn the_whole_years_target_reads_as_before() {
        for goal in [
            Goal::per_day(10).unwrap(),
            Goal::per_week(70).unwrap(),
            Goal::per_year(3650).unwrap(),
        ] {
            assert_eq!(goal.parts_toward(365, goal.yearly(365)), goal.parts(365));
        }
    }
}
