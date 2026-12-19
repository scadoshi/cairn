//! A tap on a counter's step buttons, from Home's cards or the counter's own
//! screen: what it writes and what it says.
//!
//! One rule for both screens, so a crossing looks the same from either. A
//! tap is two steps around the store's write: [`Tap::plan`] says whether
//! there is anything to write, and [`Tap::outcome`] says what an applied tap
//! shows.

use chrono::{Datelike, NaiveDate};

use crate::domain::counter::models::{DayCount, Goal};
use crate::domain::counter::stats;
use crate::domain::preferences::{self, Celebration};
use crate::screens::saying::Saying;
use crate::screens::toast::Toast;

/// A tap on one counter, with the counter as the store has it at the tap.
#[derive(Debug, Clone, Copy)]
pub struct Tap<'entries> {
    /// The counter's name, for the tap's note and the "-0" toast.
    pub name: &'entries str,
    /// Every day the counter has logged, read from the store at the tap
    /// rather than from the last render: the day may have turned since.
    pub entries: &'entries [DayCount],
    /// The counter's goal, if it has one.
    pub goal: Option<Goal>,
    /// The counter's own celebration; `None` follows the app's.
    pub own: Option<Celebration>,
    /// The app's celebration setting.
    pub app: Celebration,
    /// The day the tap counts on.
    pub day: NaiveDate,
}

/// Whether a tap writes anything.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Plan {
    /// Nothing to write: a minus on an empty day. Show the toast.
    Nothing(Toast),
    /// Write this delta, which a minus may have trimmed so the day stays at
    /// zero or above.
    Apply(i64),
}

/// What a tap the store applied shows.
#[derive(Debug, Clone)]
pub enum Outcome {
    /// No celebration: the tap shows in its counter's figures alone.
    Quiet,
    /// A celebration, which the client plays and toasts the line of.
    Celebrate {
        /// The animation, the counter's own choice or else the app's.
        how: Celebration,
        /// What it says; `None` is the usual rotating line.
        saying: Option<Saying>,
    },
}

/// What a tap crossed: its counter's day, a year mark, or both.
#[derive(Debug, Clone, Copy)]
struct Crossing {
    done: bool,
    mark: Option<u32>,
    how: Celebration,
}

impl Tap<'_> {
    /// The day's count before the tap.
    pub fn today(&self) -> u32 {
        self.entries
            .iter()
            .find(|e| e.day == self.day)
            .map_or(0, |e| e.count)
    }

    /// The year's total before the tap.
    pub fn year_before(&self) -> u32 {
        self.entries
            .iter()
            .filter(|e| e.day.year() == self.day.year())
            .fold(0, |total, e| total.saturating_add(e.count))
    }

    /// Whether the tap of `delta` writes anything.
    ///
    /// Reports what actually happens rather than what was asked for: a day
    /// cannot go below zero, so a minus on an empty day reads "-0" without
    /// a case of its own.
    pub fn plan(&self, delta: i64) -> Plan {
        match stats::applied_delta(self.today(), delta) {
            0 => Plan::Nothing(Toast::info(format!("{} -0", self.name))),
            applied => Plan::Apply(applied),
        }
    }

    /// What the tap shows once the store applied `applied`.
    ///
    /// `all_met` says whether every counter's goal for the day is met, the
    /// tapped one included. It is asked only when this tap finished its own
    /// day, since no other tap can have finished them all.
    ///
    /// Asked of the tap rather than of the screen, so nothing is stored to
    /// remember what was already said, and reopening the app on a finished
    /// day is silent.
    ///
    /// The year marks are fractions of the whole year's goal, as for a
    /// counter made before this year; [`Tap::outcome_since`] takes the
    /// creation day.
    pub fn outcome(&self, applied: i64, all_met: impl FnOnce() -> bool) -> Outcome {
        self.outcome_since(NaiveDate::MIN, applied, all_met)
    }

    /// [`Tap::outcome`] for a counter made on `created_on`, whose year marks
    /// are fractions of its own target for the year (see
    /// [`stats::pace_since`]), so its 100% mark lands as its goal is met.
    pub fn outcome_since(
        &self,
        created_on: NaiveDate,
        applied: i64,
        all_met: impl FnOnce() -> bool,
    ) -> Outcome {
        let Some(crossing) = self.crossing(created_on, applied) else {
            return Outcome::Quiet;
        };
        // Rarest first. A fraction of the year comes round a few times a
        // year, the whole day most days, one counter's day several times a
        // day.
        let saying = if let Some(pct) = crossing.mark {
            Some(Saying::Fixed(format!("{pct}% of the year")))
        } else if crossing.done && all_met() {
            Some(Saying::Rotating(preferences::all_done_line))
        } else {
            None
        };
        Outcome::Celebrate {
            how: crossing.how,
            saying,
        }
    }

    /// Whether [`Tap::outcome`] asks `all_met` for this tap: it finished
    /// the counter's day, crossed no year mark, and celebrates. A client
    /// whose store answers `all_met` reads it only then.
    pub fn needs_all_met(&self, applied: i64) -> bool {
        self.needs_all_met_since(NaiveDate::MIN, applied)
    }

    /// [`Tap::needs_all_met`] for a counter made on `created_on`, matching
    /// [`Tap::outcome_since`].
    pub fn needs_all_met_since(&self, created_on: NaiveDate, applied: i64) -> bool {
        self.crossing(created_on, applied)
            .is_some_and(|c| c.done && c.mark.is_none())
    }

    /// What an applied tap crossed, when it crossed something worth a
    /// celebration that is not Off.
    fn crossing(&self, created_on: NaiveDate, applied: i64) -> Option<Crossing> {
        let goal = self.goal?;
        let days = stats::days_in_year(self.day.year());
        let done = stats::crosses_goal(goal, self.today(), applied, days);
        let target = stats::pace_since(goal, 0, self.day, created_on).goal;
        let mark = stats::goal_mark_crossed(target, self.year_before(), applied);
        let how = self.own.unwrap_or(self.app);
        ((done || mark.is_some()) && how != Celebration::Off).then_some(Crossing {
            done,
            mark,
            how,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, m, d).unwrap()
    }

    fn entry(m: u32, d: u32, count: u32) -> DayCount {
        DayCount {
            day: day(m, d),
            count,
        }
    }

    fn tap(entries: &[DayCount], goal: Option<Goal>) -> Tap<'_> {
        Tap {
            name: "Pushups",
            entries,
            goal,
            own: None,
            app: Celebration::Confetti,
            day: day(11, 8),
        }
    }

    fn never() -> bool {
        panic!("all_met is asked only when the tap finished its day")
    }

    #[test]
    fn a_minus_on_an_empty_day_writes_nothing_and_says_minus_zero() {
        let entries = [entry(11, 7, 30)];
        assert_eq!(
            tap(&entries, None).plan(-1),
            Plan::Nothing(Toast::info("Pushups -0"))
        );
    }

    #[test]
    fn a_minus_past_zero_is_trimmed_to_the_day() {
        let entries = [entry(11, 8, 3)];
        assert_eq!(tap(&entries, None).plan(-10), Plan::Apply(-3));
        assert_eq!(tap(&entries, None).plan(5), Plan::Apply(5));
    }

    #[test]
    fn today_and_the_year_come_from_the_entries() {
        let entries = [
            entry(11, 8, 4),
            entry(11, 1, 6),
            DayCount {
                day: NaiveDate::from_ymd_opt(2025, 12, 31).unwrap(),
                count: 100,
            },
        ];
        let t = tap(&entries, None);
        assert_eq!(t.today(), 4);
        assert_eq!(t.year_before(), 10, "last year's days are not this year's");
    }

    #[test]
    fn a_plain_plus_one_is_quiet() {
        let entries = [entry(11, 8, 3)];
        let goal = Some(Goal::PerDay(10));
        assert!(matches!(
            tap(&entries, goal).outcome(1, never),
            Outcome::Quiet
        ));
        assert!(matches!(
            tap(&entries, None).outcome(1, never),
            Outcome::Quiet
        ));
    }

    #[test]
    fn finishing_the_day_celebrates_with_the_usual_line() {
        let entries = [entry(11, 8, 9)];
        let out = tap(&entries, Some(Goal::PerDay(10))).outcome(1, || false);
        assert!(
            matches!(
                out,
                Outcome::Celebrate {
                    how: Celebration::Confetti,
                    saying: None
                }
            ),
            "{out:?}"
        );
    }

    #[test]
    fn finishing_every_goal_says_the_all_done_line() {
        let entries = [entry(11, 8, 9)];
        let out = tap(&entries, Some(Goal::PerDay(10))).outcome(1, || true);
        let Outcome::Celebrate {
            saying: Some(Saying::Rotating(pick)),
            ..
        } = out
        else {
            panic!("{out:?}");
        };
        assert_eq!(pick(0), preferences::all_done_line(0));
    }

    #[test]
    fn a_year_mark_wins_over_all_done() {
        // 1,000 a year: 99 before, so the tap of 1 reaches 10%.
        let entries = [entry(11, 1, 99)];
        let out = tap(&entries, Some(Goal::PerYear(1000))).outcome(1, || true);
        let Outcome::Celebrate {
            saying: Some(Saying::Fixed(text)),
            ..
        } = out
        else {
            panic!("{out:?}");
        };
        assert_eq!(text, "10% of the year");
    }

    #[test]
    fn a_year_mark_celebrates_without_finishing_the_day() {
        let entries = [entry(11, 1, 99)];
        let out = tap(&entries, Some(Goal::PerYear(1_000_000))).outcome(1, never);
        assert!(matches!(out, Outcome::Quiet), "{out:?}");
        let out = tap(&entries, Some(Goal::PerYear(1000))).outcome(1, || false);
        assert!(
            matches!(
                out,
                Outcome::Celebrate {
                    saying: Some(Saying::Fixed(_)),
                    ..
                }
            ),
            "{out:?}"
        );
    }

    #[test]
    fn the_counters_own_celebration_wins_over_the_apps() {
        let entries = [entry(11, 8, 9)];
        let mut t = tap(&entries, Some(Goal::PerDay(10)));
        t.own = Some(Celebration::Poppers);
        let out = t.outcome(1, || false);
        assert!(
            matches!(
                out,
                Outcome::Celebrate {
                    how: Celebration::Poppers,
                    ..
                }
            ),
            "{out:?}"
        );
    }

    #[test]
    fn off_is_quiet() {
        let entries = [entry(11, 8, 9)];
        let mut t = tap(&entries, Some(Goal::PerDay(10)));
        t.app = Celebration::Off;
        assert!(matches!(t.outcome(1, || true), Outcome::Quiet));
        t.app = Celebration::Confetti;
        t.own = Some(Celebration::Off);
        assert!(matches!(t.outcome(1, || true), Outcome::Quiet));
    }

    #[test]
    fn a_minus_never_celebrates() {
        let entries = [entry(11, 8, 10)];
        let out = tap(&entries, Some(Goal::PerDay(10))).outcome(-1, never);
        assert!(matches!(out, Outcome::Quiet));
    }
    /// The entries, goal, applied delta and own celebration of one tap.
    type Case<'a> = (&'a [DayCount], Option<Goal>, i64, Option<Celebration>);

    #[test]
    fn needs_all_met_is_exactly_when_outcome_asks() {
        let cases: [Case<'_>; 6] = [
            (&[entry(11, 8, 9)], Some(Goal::PerDay(10)), 1, None),
            (&[entry(11, 8, 3)], Some(Goal::PerDay(10)), 1, None),
            (&[entry(11, 1, 99)], Some(Goal::PerYear(1000)), 1, None),
            (
                &[entry(11, 8, 9)],
                Some(Goal::PerDay(10)),
                1,
                Some(Celebration::Off),
            ),
            (&[entry(11, 8, 9)], None, 1, None),
            (&[entry(11, 8, 10)], Some(Goal::PerDay(10)), -1, None),
        ];
        for (entries, goal, applied, own) in cases {
            let mut t = tap(entries, goal);
            t.own = own;
            let mut asked = false;
            t.outcome(applied, || {
                asked = true;
                true
            });
            assert_eq!(
                t.needs_all_met(applied),
                asked,
                "{entries:?} {goal:?} {applied} {own:?}"
            );
        }
    }
}

#[cfg(test)]
mod creation_day_tests {
    use super::*;

    fn d(m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, m, day).unwrap()
    }

    /// A 10-a-day counter, made July 1 and so aiming at 1,840 this year,
    /// holding `year_total` before a tap on December 19.
    fn tap(entries: &[DayCount]) -> Tap<'_> {
        Tap {
            name: "Pushups",
            entries,
            goal: Some(Goal::PerDay(10)),
            own: None,
            app: Celebration::Confetti,
            day: d(12, 19),
        }
    }

    fn mark(out: &Outcome) -> Option<String> {
        match out {
            Outcome::Celebrate {
                saying: Some(Saying::Fixed(s)),
                ..
            } => Some(s.clone()),
            Outcome::Celebrate { .. } | Outcome::Quiet => None,
        }
    }

    #[test]
    fn the_whole_mark_lands_on_the_counters_own_target() {
        let entries = [DayCount {
            day: d(12, 18),
            count: 1839,
        }];
        let out = tap(&entries).outcome_since(d(7, 1), 1, || false);
        assert_eq!(mark(&out).as_deref(), Some("100% of the year"));
        // Counted from January 1, 1,840 is no mark of 3,650.
        let from_january = tap(&entries).outcome(1, || false);
        assert_eq!(mark(&from_january), None);
    }

    #[test]
    fn half_the_counters_own_target_is_the_half_mark() {
        let entries = [DayCount {
            day: d(12, 18),
            count: 919,
        }];
        let out = tap(&entries).outcome_since(d(7, 1), 1, || false);
        assert_eq!(mark(&out).as_deref(), Some("50% of the year"));
        let before = [DayCount {
            day: d(12, 18),
            count: 1823,
        }];
        let out = tap(&before).outcome_since(d(7, 1), 1, || false);
        assert_eq!(mark(&out).as_deref(), None, "1,824 is no mark of 1,840");
    }

    #[test]
    fn a_counter_made_last_year_keeps_the_whole_years_marks() {
        let entries = [DayCount {
            day: d(12, 18),
            count: 1824,
        }];
        let made = NaiveDate::from_ymd_opt(2025, 3, 1).unwrap();
        let since = mark(&tap(&entries).outcome_since(made, 1, || false));
        assert_eq!(since, mark(&tap(&entries).outcome(1, || false)));
        assert_eq!(since.as_deref(), Some("50% of the year"));
    }

    #[test]
    fn asking_all_met_follows_the_same_target() {
        // Finishes the day's 10 and reaches 1,840 at once: the mark wins.
        let entries = [
            DayCount {
                day: d(12, 18),
                count: 1830,
            },
            DayCount {
                day: d(12, 19),
                count: 9,
            },
        ];
        assert!(!tap(&entries).needs_all_met_since(d(7, 1), 1));
        assert!(tap(&entries).needs_all_met(1));
    }
}
