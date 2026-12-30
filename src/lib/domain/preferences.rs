//! The preferences that change what the numbers mean, kept together so the
//! store saves one row and the stats take one value.

use chrono::{Datelike, NaiveDate, NaiveDateTime, NaiveTime, Weekday};
use serde::{Deserialize, Serialize};

/// How the counter list is ordered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum CounterOrder {
    /// Oldest first, the order they were made.
    #[default]
    Created,
    /// Alphabetical.
    Name,
    /// Highest this-year total first.
    MostActive,
    /// Highest lifetime first.
    Lifetime,
}

impl CounterOrder {
    /// Every option, in the order Settings shows them.
    pub const ALL: [Self; 4] = [Self::Created, Self::Name, Self::MostActive, Self::Lifetime];

    /// Short label.
    pub fn label(self) -> &'static str {
        match self {
            Self::Created => "Created",
            Self::Name => "Name",
            Self::MostActive => "Most active",
            Self::Lifetime => "Lifetime",
        }
    }
}

/// What colors the home-screen icon.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AppIcon {
    /// The theme picked in the App icon drawer, kept until another pick.
    #[default]
    Picked,
    /// The app's theme and its mode, switching with them.
    MatchesTheme,
}

/// Which mark the home screen shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Logo {
    /// The app's own mark.
    #[default]
    Cairn,
    /// The owner's dev mark, kept because this started as a personal app
    /// and the wordmark is his name.
    Scadoshi,
}

impl Logo {
    /// Every option, in the order Settings shows them.
    pub const ALL: [Self; 2] = [Self::Cairn, Self::Scadoshi];

    /// The letter itself, which is all the option is.
    ///
    /// Named for the glyph rather than for what it stands for: they are
    /// letters drawn in ASCII, and which one you like is the whole
    /// decision. More of them are coming.
    pub fn label(self) -> &'static str {
        match self {
            Self::Cairn => "C",
            Self::Scadoshi => "S",
        }
    }
}

/// The outline a goal's rings are drawn in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum RingShape {
    /// The kit's corner curve, carried all the way round.
    #[default]
    Squircle,
    /// Plain circles.
    Circle,
    /// Squares with sharp corners.
    Square,
}

impl RingShape {
    /// Every option, in the order Settings shows them.
    pub const ALL: [Self; 3] = [Self::Squircle, Self::Circle, Self::Square];

    /// Short label.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Squircle => "Squircle",
            Self::Circle => "Circle",
            Self::Square => "Square",
        }
    }
}

/// The typeface the app's words are set in: the kit's, so zwipe offers the same two.
pub use orangui_core::font::Font;

/// What happens when a counter's daily goal is met.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Celebration {
    /// A level-up: the words, a beam up the screen, and sparks with it.
    #[default]
    LevelUp,
    /// Confetti falling from the top, in the theme's colors.
    Confetti,
    /// Two party poppers going off from the bottom corners.
    Poppers,
    /// The screen edge flashing the success color. The quiet one.
    Pulse,
    /// A different one of the above each time.
    Random,
    /// Nothing.
    Off,
}

impl Celebration {
    /// Every option, in the order Settings shows them.
    pub const ALL: [Self; 6] = [
        Self::LevelUp,
        Self::Confetti,
        Self::Poppers,
        Self::Pulse,
        Self::Random,
        Self::Off,
    ];

    /// The ones that actually draw something, which is what [`Self::Random`]
    /// chooses between. Off is not a surprise worth having, and Random
    /// picking itself would not terminate.
    pub const ANIMATIONS: [Self; 3] = [Self::LevelUp, Self::Confetti, Self::Poppers];

    /// The animation to actually play, resolving [`Self::Random`] against a
    /// counter that the caller bumps.
    ///
    /// Rotation rather than chance: real randomness repeats, and the same
    /// animation twice running is exactly what picking Random is meant to
    /// avoid. Pulse is left out because it reads as a near-miss for Level up
    /// when the two land back to back.
    #[must_use]
    pub fn resolve(self, nth: u64) -> Self {
        if self != Self::Random {
            return self;
        }
        Self::ANIMATIONS
            .get(index(nth, Self::ANIMATIONS.len()))
            .copied()
            .unwrap_or(Self::LevelUp)
    }

    /// Short label.
    pub fn label(self) -> &'static str {
        match self {
            Self::LevelUp => "Level up",
            Self::Confetti => "Confetti",
            Self::Poppers => "Poppers",
            Self::Pulse => "Pulse",
            Self::Random => "Random",
            Self::Off => "Off",
        }
    }

    /// Stable key for storage, independent of the variant's name.
    pub fn key(self) -> &'static str {
        match self {
            // Still "sheen": this was the sheen before it became a level
            // up, and phones have the old key in their settings and in
            // every counter that picked it.
            Self::LevelUp => "sheen",
            Self::Confetti => "confetti",
            Self::Poppers => "poppers",
            Self::Pulse => "pulse",
            Self::Random => "random",
            Self::Off => "off",
        }
    }

    /// Reads a stored key back. `None` for anything unrecognized, so a
    /// column written by a newer build falls back rather than failing.
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.key() == key)
    }
}

/// Lines shown when a goal is met, one picked per crossing.
///
/// Alphabetical, which is only for finding one while editing. What order
/// they appear in is the stride's business, and it lands nowhere near here.
///
/// Stepped through with a stride coprime with the length, the way the quotes
/// rotate, so the same one does not come up twice running and nothing has to
/// be stored to remember which was last.
const DONE_LINES: [&str; 51] = [
    "Amor fati",
    "Another day of proof",
    "Another stone on the pile",
    "Callused",
    "Chop wood, carry water",
    "Crossed the finish line",
    "Day done",
    "Debt cleared",
    "Did the work of a human",
    "Discipline paid",
    "Do nothing that is of no use",
    "Done and dusted",
    "Future you noticed",
    "Get after it",
    "Goal met",
    "Good",
    "Into the cookie jar",
    "Just keep livin",
    "Keep hammering",
    "Let's freaking go",
    "Logged and done",
    "Mood follows action",
    "No one got strong watching",
    "No one was coming",
    "Nobody cares, work harder",
    "Not a highlight, a habit",
    "Nothing owed",
    "Objective completed",
    "One more than yesterday",
    "Out of the pain cave",
    "Reps in the bank",
    "Signed off",
    "Small and unsexy",
    "Squared away",
    "Standard met",
    "Stay hard",
    "That's the day",
    "That's the work",
    "The excuse lost",
    "The miles were the point",
    "The obstacle became the way",
    "The way is in training",
    "The work nobody saw",
    "Today is paid",
    "Today, victory over yourself",
    "Took a soul",
    "Went in anyway",
    "You carried the boats",
    "You didn't quit",
    "You just got 1% better",
    "You just got after it",
];

/// Stride through [`DONE_LINES`]; 8 is coprime with 51.
const DONE_STRIDE: usize = 8;

/// Lines for the tap that finishes the last counter of the day.
///
/// Separate from [`DONE_LINES`] because it is a different event: not this
/// counter done, but everything done.
const ALL_DONE_LINES: [&str; 8] = [
    "All of it, done",
    "Every counter cleared",
    "Nothing left today",
    "That's the whole day",
    "The board is clean",
    "All squared away",
    "Everything paid",
    "Day fully done",
];

/// Stride through [`ALL_DONE_LINES`]; 3 is coprime with 8.
const ALL_DONE_STRIDE: usize = 3;

/// `nth` wrapped into `0..len`, for picking from a fixed list. 0 for an
/// empty list.
fn index(nth: u64, len: usize) -> usize {
    u64::try_from(len)
        .ok()
        .and_then(|len| nth.checked_rem(len))
        .and_then(|i| usize::try_from(i).ok())
        .unwrap_or(0)
}

/// A line for the day being finished outright.
#[must_use]
pub fn all_done_line(nth: u64) -> &'static str {
    let len = ALL_DONE_LINES.len();
    let i = index(nth, len);
    ALL_DONE_LINES
        .get(
            i.wrapping_mul(ALL_DONE_STRIDE)
                .checked_rem(len)
                .unwrap_or(0),
        )
        .copied()
        .unwrap_or("All of it, done")
}

/// A success line, varied by `nth` so consecutive crossings differ.
pub fn done_line(nth: u64) -> &'static str {
    let len = DONE_LINES.len();
    let i = index(nth, len);
    DONE_LINES
        .get(i.wrapping_mul(DONE_STRIDE).checked_rem(len).unwrap_or(0))
        .copied()
        .unwrap_or("Goal met")
}

/// Whether a rest-day mask marks `weekday`.
///
/// The mask is here rather than in the UI because which bit is which day is
/// domain knowledge: it is what gets written to the settings blob, and a
/// screen holding a half-edited copy should not have to know the layout to
/// show it.
#[must_use]
pub fn rest_mask_has(mask: u8, weekday: Weekday) -> bool {
    mask & (1 << weekday.num_days_from_monday()) != 0
}

/// `mask` with `weekday` flipped.
#[must_use]
pub fn rest_mask_toggled(mask: u8, weekday: Weekday) -> u8 {
    mask ^ (1 << weekday.num_days_from_monday())
}

/// The settings that shape the statistics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    /// Monday or Sunday.
    pub week_start: Weekday,
    /// Hour of the day (0 to 6) at which a new day begins. A tap at 00:30
    /// with a rollover of 4 belongs to the day before.
    pub rollover_hour: u32,
    /// Weekdays that don't count against consistency or break a streak,
    /// as a bitmask with Monday at bit 0.
    pub rest_days: u8,
    /// Hourly chart divides by every day, not just active ones.
    pub hourly_all_days: bool,
    /// Weeks and Months charts show an average per active day rather than
    /// the period's total.
    pub trend_per_day: bool,
    /// Counter list order.
    #[serde(deserialize_with = "known_or_default")]
    pub counter_order: CounterOrder,
    /// Minus buttons ask before subtracting.
    pub confirm_minus: bool,
    /// Which mark the home screen shows.
    #[serde(deserialize_with = "known_or_default")]
    pub logo: Logo,
    /// What happens when a daily goal is met.
    #[serde(deserialize_with = "known_or_default")]
    pub celebration: Celebration,
    /// What colors the home-screen icon.
    #[serde(deserialize_with = "known_or_default")]
    pub app_icon: AppIcon,
    /// The typeface the app's words are set in.
    #[serde(deserialize_with = "known_or_default")]
    pub font: Font,
    /// The outline of the goal rings.
    #[serde(deserialize_with = "known_or_default")]
    pub ring_shape: RingShape,
}

/// Reads a stored choice, falling back to its default for anything this
/// build does not know.
///
/// Settings are one JSON blob, so a variant this build dropped, or one a newer
/// build added, would otherwise fail the whole struct and quietly reset the
/// theme, the rest days and the rollover hour along with it. Scanline is one:
/// phones that picked it while it was offered still have it stored.
fn known_or_default<'de, D, T>(d: D) -> Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de> + Default,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Stored<T> {
        Known(T),
        Unknown(serde::de::IgnoredAny),
    }
    Ok(match Stored::deserialize(d)? {
        Stored::Known(value) => value,
        Stored::Unknown(_) => T::default(),
    })
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            week_start: Weekday::Mon,
            rollover_hour: 0,
            rest_days: 0,
            hourly_all_days: false,
            trend_per_day: false,
            counter_order: CounterOrder::Created,
            confirm_minus: false,
            logo: Logo::Cairn,
            celebration: Celebration::LevelUp,
            app_icon: AppIcon::Picked,
            font: Font::JetBrainsMono,
            ring_shape: RingShape::Squircle,
        }
    }
}

impl Preferences {
    /// Rollover hours offered, on the hour, midnight to six.
    pub const ROLLOVER_HOURS: [u32; 4] = [0, 2, 4, 6];

    /// The calendar day a moment belongs to, given the rollover hour.
    pub fn day_of(&self, at: NaiveDateTime) -> NaiveDate {
        at.checked_sub_signed(chrono::Duration::hours(i64::from(self.rollover_hour)))
            .unwrap_or(at)
            .date()
    }

    /// When the day after the one `at` belongs to begins: the rollover hour
    /// on the next calendar day.
    pub fn next_day_start(&self, at: NaiveDateTime) -> NaiveDateTime {
        let next = self.day_of(at).succ_opt().unwrap_or(NaiveDate::MAX);
        next.and_hms_opt(self.rollover_hour, 0, 0)
            .unwrap_or_else(|| next.and_time(NaiveTime::MIN))
    }

    /// Whether a weekday is a rest day.
    pub fn is_rest(&self, day: NaiveDate) -> bool {
        rest_mask_has(self.rest_days, day.weekday())
    }

    /// Flips a weekday's rest status.
    #[must_use]
    pub fn toggle_rest(self, weekday: Weekday) -> Self {
        Self {
            rest_days: rest_mask_toggled(self.rest_days, weekday),
            ..self
        }
    }

    /// The first day of the week containing `day`.
    #[expect(
        clippy::arithmetic_side_effects,
        reason = "weekday numbers are 0 to 6, so the offset is 0 to 6, and stepping a real date back at most six days stays far inside chrono's range"
    )]
    pub fn week_start_of(&self, day: NaiveDate) -> NaiveDate {
        let offset =
            (7 + day.weekday().num_days_from_monday() - self.week_start.num_days_from_monday()) % 7;
        day - chrono::Duration::days(i64::from(offset))
    }

    /// Week number within the year: ISO weeks for a Monday start, the
    /// Sunday-based count (first Sunday starts week 1) otherwise.
    pub fn week_number(&self, day: NaiveDate) -> u32 {
        match self.week_start {
            Weekday::Sun => day
                .format("%U")
                .to_string()
                .parse::<u32>()
                .unwrap_or(0)
                .saturating_add(1),
            _ => day.iso_week().week(),
        }
    }

    /// Weekday names in this week's order, short.
    pub fn weekday_labels(&self) -> [&'static str; 7] {
        const MON: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
        let start = usize::try_from(self.week_start.num_days_from_monday()).unwrap_or(0);
        let mut out = [""; 7];
        for (i, slot) in out.iter_mut().enumerate() {
            *slot = MON.get(start.saturating_add(i) % 7).copied().unwrap_or("");
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    #[test]
    fn preferences_stored_before_a_field_existed_still_load() {
        // What a phone that last wrote settings before the logo option would
        // have in its settings row. Every field added later must fall back to
        // its default rather than failing the whole parse.
        let older = r#"{"week_start":"Mon","rollover_hour":4,"rest_days":6,
            "hourly_all_days":true,"counter_order":"Lifetime","confirm_minus":true}"#;
        let p: Preferences = serde_json::from_str(older).expect("old settings must still parse");
        assert_eq!(p.rollover_hour, 4);
        assert_eq!(p.rest_days, 6);
        assert_eq!(p.counter_order, CounterOrder::Lifetime);
        assert!(p.confirm_minus);
        assert_eq!(p.logo, Logo::Cairn, "a missing field takes its default");
        assert_eq!(p.font, Font::JetBrainsMono, "and so does the font");
        assert_eq!(p.app_icon, AppIcon::Picked);
    }

    #[test]
    fn every_success_line_is_reachable_before_any_repeats() {
        let mut seen = std::collections::HashSet::new();
        let mut last = "";
        for n in 0..u64::try_from(DONE_LINES.len()).unwrap() {
            let line = done_line(n);
            assert_ne!(line, last, "the same line twice running at {n}");
            seen.insert(line);
            last = line;
        }
        assert_eq!(seen.len(), DONE_LINES.len(), "some line never shows");
    }

    #[test]
    fn success_lines_never_repeat_consecutively_over_many_crossings() {
        // Three full cycles, the way a heavy day of counting would.
        let mut last = "";
        for n in 0..(u64::try_from(DONE_LINES.len()).unwrap() * 3) {
            let line = done_line(n);
            assert_ne!(line, last, "the same line twice running at {n}");
            last = line;
        }
    }

    #[test]
    fn random_never_resolves_to_itself_or_to_off() {
        for n in 0..50 {
            let got = Celebration::Random.resolve(n);
            assert_ne!(got, Celebration::Random, "resolve must terminate");
            assert_ne!(got, Celebration::Off, "Random should always show something");
        }
    }

    #[test]
    fn random_reaches_every_animation_before_repeating() {
        let mut seen = Vec::new();
        for n in 0..u64::try_from(Celebration::ANIMATIONS.len()).unwrap() {
            let got = Celebration::Random.resolve(n);
            assert!(
                !seen.contains(&got),
                "{got:?} came round twice in one cycle"
            );
            seen.push(got);
        }
        assert_eq!(seen.len(), Celebration::ANIMATIONS.len());
    }

    #[test]
    fn anything_but_random_resolves_to_itself() {
        for c in Celebration::ALL {
            if c != Celebration::Random {
                assert_eq!(c.resolve(7), c, "{c:?}");
            }
        }
    }

    #[test]
    fn a_removed_animation_reads_back_as_unknown() {
        assert_eq!(Celebration::from_key("typewriter"), None);
        assert_eq!(Celebration::from_key("stamp"), None);
        let stored = r#"{"week_start":"Sun","rest_days":5,"celebration":"Stamp"}"#;
        let p: Preferences = serde_json::from_str(stored).expect("parses");
        assert_eq!(p.celebration, Celebration::default());
    }

    #[test]
    fn settings_holding_a_removed_animation_still_load() {
        let stored = r#"{"week_start":"Sun","rest_days":5,"celebration":"Scanline"}"#;
        let p: Preferences =
            serde_json::from_str(stored).expect("stored settings must still parse");
        assert_eq!(p.celebration, Celebration::default());
        // The point of the fallback: everything else survives.
        assert_eq!(p.week_start, Weekday::Sun);
        assert_eq!(p.rest_days, 5);
    }

    #[test]
    fn an_unknown_font_falls_back_and_keeps_every_other_setting() {
        let stored = r#"{"week_start":"Sun","rest_days":5,"font":"Comic Sans"}"#;
        let p: Preferences =
            serde_json::from_str(stored).expect("stored settings must still parse");
        assert_eq!(p.font, Font::JetBrainsMono);
        assert_eq!(p.week_start, Weekday::Sun);
        assert_eq!(p.rest_days, 5);
    }

    #[test]
    fn an_unknown_order_logo_or_icon_falls_back_and_keeps_every_other_setting() {
        for field in ["counter_order", "logo", "app_icon"] {
            let stored = format!(r#"{{"week_start":"Sun","rest_days":5,"{field}":"Gone"}}"#);
            let read: Result<Preferences, _> = serde_json::from_str(&stored);
            let expected = Preferences {
                week_start: Weekday::Sun,
                rest_days: 5,
                ..Preferences::default()
            };
            assert_eq!(read.ok(), Some(expected), "{field}");
        }
    }

    #[test]
    fn a_picked_font_round_trips() {
        let picked = Preferences {
            font: Font::IosevkaAile,
            ..Preferences::default()
        };
        let json = serde_json::to_string(&picked).unwrap();
        let back: Preferences = serde_json::from_str(&json).unwrap();
        assert_eq!(back, picked, "{json}");
    }

    #[test]
    fn a_removed_animation_key_is_not_recognized() {
        // A counter that picked it falls back to the app-wide setting.
        assert_eq!(Celebration::from_key("scanline"), None);
    }

    #[test]
    fn the_old_sheen_key_still_reads_as_level_up() {
        // Phones in use have "sheen" stored, both in preferences and in
        // counters that picked it, from before it became a level up.
        assert_eq!(Celebration::from_key("sheen"), Some(Celebration::LevelUp));
    }

    #[test]
    fn every_celebration_key_round_trips() {
        for c in Celebration::ALL {
            assert_eq!(Celebration::from_key(c.key()), Some(c), "{c:?}");
        }
        assert_eq!(Celebration::from_key("fireworks"), None);
    }

    #[test]
    fn rollover_moves_early_taps_to_the_day_before() {
        let p = Preferences {
            rollover_hour: 4,
            ..Default::default()
        };
        let late = d(2026, 9, 20).and_hms_opt(0, 30, 0).unwrap();
        assert_eq!(p.day_of(late), d(2026, 9, 19));
        let morning = d(2026, 9, 20).and_hms_opt(4, 0, 0).unwrap();
        assert_eq!(p.day_of(morning), d(2026, 9, 20));
        assert_eq!(Preferences::default().day_of(late), d(2026, 9, 20));
    }

    #[test]
    fn the_next_day_starts_at_the_rollover_hour() {
        let p = Preferences {
            rollover_hour: 4,
            ..Default::default()
        };
        let late = d(2026, 9, 20).and_hms_opt(0, 30, 0).unwrap();
        assert_eq!(
            p.next_day_start(late),
            d(2026, 9, 20).and_hms_opt(4, 0, 0).unwrap()
        );
        let evening = d(2026, 9, 20).and_hms_opt(21, 0, 0).unwrap();
        assert_eq!(
            p.next_day_start(evening),
            d(2026, 9, 21).and_hms_opt(4, 0, 0).unwrap()
        );
        assert_eq!(
            Preferences::default().next_day_start(evening),
            d(2026, 9, 21).and_hms_opt(0, 0, 0).unwrap()
        );
    }

    #[test]
    fn week_start_and_number_follow_the_setting() {
        // 2026-09-20 is a Sunday.
        let mon = Preferences::default();
        assert_eq!(mon.week_start_of(d(2026, 9, 20)), d(2026, 9, 14));
        assert_eq!(mon.week_number(d(2026, 9, 20)), 38);
        let sun = Preferences {
            week_start: Weekday::Sun,
            ..Default::default()
        };
        assert_eq!(sun.week_start_of(d(2026, 9, 20)), d(2026, 9, 20));
        assert_eq!(sun.week_start_of(d(2026, 9, 23)), d(2026, 9, 20));
        assert_eq!(sun.weekday_labels()[0], "Sun");
        assert_eq!(sun.week_number(d(2026, 9, 20)), 39);
    }

    #[test]
    fn rest_days_toggle_by_bit() {
        let p = Preferences::default().toggle_rest(Weekday::Sun);
        assert!(p.is_rest(d(2026, 9, 20)));
        assert!(!p.is_rest(d(2026, 9, 21)));
        assert!(!p.toggle_rest(Weekday::Sun).is_rest(d(2026, 9, 20)));
    }

    #[test]
    fn a_rest_mask_flips_one_day_and_leaves_the_rest() {
        let monday_and_friday = rest_mask_toggled(rest_mask_toggled(0, Weekday::Mon), Weekday::Fri);
        assert!(rest_mask_has(monday_and_friday, Weekday::Mon));
        assert!(rest_mask_has(monday_and_friday, Weekday::Fri));
        assert!(!rest_mask_has(monday_and_friday, Weekday::Sun));
        let without_monday = rest_mask_toggled(monday_and_friday, Weekday::Mon);
        assert!(!rest_mask_has(without_monday, Weekday::Mon));
        assert!(rest_mask_has(without_monday, Weekday::Fri));
    }

    #[test]
    fn every_all_done_line_is_reachable_before_any_repeats() {
        let seen: std::collections::HashSet<_> = (0..u64::try_from(ALL_DONE_LINES.len()).unwrap())
            .map(all_done_line)
            .collect();
        assert_eq!(seen.len(), ALL_DONE_LINES.len(), "some line never shows");
    }
}
