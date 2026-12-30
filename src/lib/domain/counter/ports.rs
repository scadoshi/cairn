//! What the app needs from storage, written from the app's side. The SQLite
//! adapter in `outbound` implements these; a watch build would add another.

use chrono::{NaiveDate, NaiveDateTime};
use orangui::ThemeConfig;
use thiserror::Error;

use super::backup::{Backup, OnConflict, Restored};
use super::{Counter, CounterId, CounterName, DayCount, Event, Goal, Step};
use crate::domain::date_format::DateFormat;
use crate::domain::preferences::{Celebration, Preferences};

/// Storage failure, already reduced to a message. Screens show it; they never
/// branch on it.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{0}")]
pub struct StoreError(pub String);

/// Counters and their daily entries.
pub trait CounterStore {
    /// Every counter, oldest first.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError`] when the database can't run the query: the file is unreadable, locked or corrupt.
    fn list_counters(&self) -> Result<Vec<Counter>, StoreError>;
    /// One counter, or `None` if the id is unknown.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError`] when the database can't run the query: the file is unreadable, locked or corrupt.
    fn fetch_counter(&self, id: CounterId) -> Result<Option<Counter>, StoreError>;
    /// Creates a counter starting today.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError`] when the database can't run the query: the file is unreadable, locked or corrupt.
    fn create_counter(
        &self,
        name: &CounterName,
        goal: Option<Goal>,
        step: Step,
        big_step: Option<Step>,
        celebration: Option<Celebration>,
        today: NaiveDate,
    ) -> Result<Counter, StoreError>;
    /// Changes a counter's name, goal, and step.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError`] when the database can't run the query: the file is unreadable, locked or corrupt.
    fn update_counter(
        &self,
        id: CounterId,
        name: &CounterName,
        goal: Option<Goal>,
        step: Step,
        big_step: Option<Step>,
        celebration: Option<Celebration>,
    ) -> Result<(), StoreError>;
    /// Deletes the counter and every entry under it.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError`] when the database can't run the query: the file is unreadable, locked or corrupt.
    fn delete_counter(&self, id: CounterId) -> Result<(), StoreError>;
    /// Every entry for a counter, oldest first. Days with no row are absent.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError`] when the database can't run the query: the file is unreadable, locked or corrupt.
    fn entries(&self, id: CounterId) -> Result<Vec<DayCount>, StoreError>;
    /// Every tap for a counter, oldest first.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError`] when the database can't run the query: the file is unreadable, locked or corrupt.
    fn events(&self, id: CounterId) -> Result<Vec<Event>, StoreError>;
    /// Records a tap at `at` and adds `delta` to `day`'s total, clamped at
    /// zero. `day` is the caller's call (the rollover preference decides
    /// which day a late tap belongs to). Returns the new total. Creates the
    /// day row on first touch and removes it when it hits zero.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError`] when the database can't run the query: the file is unreadable, locked or corrupt.
    fn adjust(
        &self,
        id: CounterId,
        at: NaiveDateTime,
        day: NaiveDate,
        delta: i64,
    ) -> Result<u32, StoreError>;
    /// Rebuilds every counter's daily entries from its events, assigning each
    /// tap to a day by `prefs`. Called when the rollover hour changes.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError`] when the database can't run the query: the file is unreadable, locked or corrupt.
    fn rebuild_entries(&self, prefs: &Preferences) -> Result<(), StoreError>;
    /// Adds every counter in `backup` with its entries and taps, as new
    /// counters under new ids. A backup counter whose name the store already
    /// has is skipped under [`OnConflict::Keep`]; under
    /// [`OnConflict::Replace`] every store counter of that name is deleted
    /// first. All of it happens in one transaction: on any failure the store
    /// is left as it was.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError`] when the database can't run the transaction; nothing is written then.
    fn restore(&self, backup: &Backup, on_conflict: OnConflict) -> Result<Restored, StoreError>;
}

/// App-wide preferences.
pub trait SettingsStore {
    /// The saved theme, or `None` on first launch.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError`] when the database can't run the query: the file is unreadable, locked or corrupt,
    /// and when the saved value doesn't parse.
    fn theme(&self) -> Result<Option<ThemeConfig>, StoreError>;
    /// Persists the theme.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError`] when the database can't run the query: the file is unreadable, locked or corrupt.
    fn set_theme(&self, theme: &ThemeConfig) -> Result<(), StoreError>;
    /// The saved date format, or the default.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError`] when the database can't run the query: the file is unreadable, locked or corrupt,
    /// and when the saved value doesn't parse.
    fn date_format(&self) -> Result<DateFormat, StoreError>;
    /// Persists the date format.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError`] when the database can't run the query: the file is unreadable, locked or corrupt.
    fn set_date_format(&self, format: DateFormat) -> Result<(), StoreError>;
    /// The saved preferences, or the defaults.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError`] when the database can't run the query: the file is unreadable, locked or corrupt,
    /// and when the saved value doesn't parse.
    fn preferences(&self) -> Result<Preferences, StoreError>;
    /// Persists the preferences.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError`] when the database can't run the query: the file is unreadable, locked or corrupt.
    fn set_preferences(&self, prefs: &Preferences) -> Result<(), StoreError>;
}

/// Both ports behind one object, which is what the UI holds in context.
pub trait Store: CounterStore + SettingsStore {}

impl<T: CounterStore + SettingsStore> Store for T {}
