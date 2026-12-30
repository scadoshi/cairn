//! The SQLite adapter: schema, migrations, and both store ports.
//!
//! All SQL in the crate lives in this file. Rows are mapped to domain types
//! here and nowhere else.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::{Mutex, MutexGuard};

use chrono::{NaiveDate, NaiveDateTime};
use orangui::ThemeConfig;
use rusqlite::{Connection, OptionalExtension, params};

use crate::domain::counter::backup::{AT_FORMAT, Backup, DAY_FORMAT, OnConflict, Restored};
use crate::domain::counter::{
    Counter, CounterId, CounterName, CounterStore, DayCount, Event, Goal, SettingsStore, Step,
    StoreError, names,
};
use crate::domain::date_format::DateFormat;
use crate::domain::preferences::{Celebration, Preferences};

/// Schema version written to SQLite's `user_version` pragma. Bump it and add
/// a step to [`STEPS`] for each schema change.
const SCHEMA_VERSION: i64 = 8;

const SCHEMA_V1: &str = "
CREATE TABLE IF NOT EXISTS counters (
    id            INTEGER PRIMARY KEY,
    name          TEXT    NOT NULL,
    goal_per_year INTEGER,
    created_on    TEXT    NOT NULL
);
CREATE TABLE IF NOT EXISTS entries (
    counter_id INTEGER NOT NULL REFERENCES counters(id) ON DELETE CASCADE,
    day        TEXT    NOT NULL,
    count      INTEGER NOT NULL CHECK (count >= 0),
    PRIMARY KEY (counter_id, day)
);
CREATE TABLE IF NOT EXISTS settings (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
";

/// v2: goals can be per day. Exactly one of `goal_per_year` / `goal_per_day` is
/// set, or neither.
const SCHEMA_V2: &str = "ALTER TABLE counters ADD COLUMN goal_per_day INTEGER;";

/// v3: every tap is kept with its local time, so hour-of-day stats exist.
/// Entries stay the source of truth for daily totals.
const SCHEMA_V3: &str = "
CREATE TABLE IF NOT EXISTS events (
    counter_id INTEGER NOT NULL REFERENCES counters(id) ON DELETE CASCADE,
    at         TEXT    NOT NULL,
    delta      INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS events_counter ON events(counter_id, at);
";

/// v4: how much one tap adds, per counter.
const SCHEMA_V4: &str = "ALTER TABLE counters ADD COLUMN step INTEGER NOT NULL DEFAULT 1;";

/// v5: goals can be per week. At most one of the three goal columns is set.
const SCHEMA_V5: &str = "ALTER TABLE counters ADD COLUMN goal_per_week INTEGER;";

/// v6: a counter can carry a second, larger step. Nullable, so a counter
/// without one keeps the three-button bar it had.
const SCHEMA_V6: &str = "ALTER TABLE counters ADD COLUMN big_step INTEGER;";

/// v7: a counter can pick its own celebration. Nullable, and null means it
/// follows the app-wide setting in Config.
const SCHEMA_V7: &str = "ALTER TABLE counters ADD COLUMN celebration TEXT;";

const THEME_KEY: &str = "theme";
const DATE_FORMAT_KEY: &str = "date_format";
const PREFS_KEY: &str = "prefs";

/// A connection behind a mutex. rusqlite is synchronous and every query here
/// is tiny, so the UI calls straight through.
pub struct SqliteStore {
    conn: Mutex<Connection>,
}

impl std::fmt::Debug for SqliteStore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SqliteStore").finish_non_exhaustive()
    }
}

impl From<rusqlite::Error> for StoreError {
    fn from(e: rusqlite::Error) -> Self {
        StoreError(e.to_string())
    }
}

impl SqliteStore {
    /// Opens (creating if needed) the database at `path` and migrates it.
    ///
    /// # Errors
    ///
    /// [`StoreError`] when the file can't be opened or created, or a migration fails.
    pub fn open(path: &Path) -> Result<Self, StoreError> {
        let conn = Connection::open(path)?;
        Self::init(conn)
    }

    /// An in-memory store, for tests.
    ///
    /// # Errors
    ///
    /// [`StoreError`] when SQLite can't open a memory database or a migration fails.
    pub fn in_memory() -> Result<Self, StoreError> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(conn: Connection) -> Result<Self, StoreError> {
        conn.execute_batch("PRAGMA foreign_keys = ON;")?;
        migrate(&conn)?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    fn conn(&self) -> Result<MutexGuard<'_, Connection>, StoreError> {
        self.conn
            .lock()
            .map_err(|_| StoreError("database lock poisoned".to_string()))
    }
}

/// One step up the schema.
type Migration = fn(&Connection) -> Result<(), StoreError>;

/// The steps in order, the first bringing a database to version 1.
const STEPS: [Migration; 8] = [
    |conn| Ok(conn.execute_batch(SCHEMA_V1)?),
    |conn| add_column(conn, "goal_per_day", SCHEMA_V2),
    |conn| Ok(conn.execute_batch(SCHEMA_V3)?),
    |conn| add_column(conn, "step", SCHEMA_V4),
    |conn| add_column(conn, "goal_per_week", SCHEMA_V5),
    |conn| add_column(conn, "big_step", SCHEMA_V6),
    |conn| add_column(conn, "celebration", SCHEMA_V7),
    rename_repeats,
];

/// Takes the database up to [`SCHEMA_VERSION`]. Each step commits together
/// with its version, so one cut off part way leaves the version before it.
fn migrate(conn: &Connection) -> Result<(), StoreError> {
    let current: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    for (version, step) in (1..=SCHEMA_VERSION).zip(STEPS) {
        if version > current {
            let tx = conn.unchecked_transaction()?;
            step(&tx)?;
            tx.pragma_update(None, "user_version", version)?;
            tx.commit()?;
        }
    }
    Ok(())
}

/// Runs `sql`, which adds `column` to `counters`, unless it is there
/// already: a database can hold a later step's column under an earlier
/// version, left by an upgrade that wrote its version only at the end.
fn add_column(conn: &Connection, column: &str, sql: &str) -> Result<(), StoreError> {
    let present = conn
        .prepare("SELECT 1 FROM pragma_table_info('counters') WHERE name = ?1")?
        .exists([column])?;
    if !present {
        conn.execute_batch(sql)?;
    }
    Ok(())
}

/// v8: names are unique, compared without case. Of each set of counters
/// sharing a name, the oldest keeps it and the later ones, in creation
/// order, take the next free " (n)".
fn rename_repeats(conn: &Connection) -> Result<(), StoreError> {
    let rows: Vec<(i64, String)> = {
        let mut stmt = conn.prepare("SELECT id, name FROM counters ORDER BY created_on, id")?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
        rows.collect::<Result<_, _>>()?
    };
    let counters: Vec<(CounterId, CounterName)> = rows
        .into_iter()
        .filter_map(|(id, name)| CounterName::new(&name).ok().map(|n| (CounterId(id), n)))
        .collect();
    for (id, name) in names::dedupe(&counters) {
        conn.execute(
            "UPDATE counters SET name = ?1 WHERE id = ?2",
            params![name.as_str(), id.0],
        )?;
    }
    Ok(())
}

/// Whether a counter other than `except` already has `name`, compared the
/// way [`names::key`] compares.
fn name_in_use(
    conn: &Connection,
    name: &CounterName,
    except: Option<CounterId>,
) -> Result<bool, StoreError> {
    let wanted = names::key(name);
    let mut stmt = conn.prepare("SELECT id, name FROM counters")?;
    let rows = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
    for row in rows {
        let (id, other) = row?;
        if Some(CounterId(id)) != except && other.trim().to_lowercase() == wanted {
            return Ok(true);
        }
    }
    Ok(false)
}

fn parse_day(text: &str) -> Result<NaiveDate, StoreError> {
    NaiveDate::parse_from_str(text, "%Y-%m-%d")
        .map_err(|e| StoreError(format!("bad date {text:?} in database: {e}")))
}

fn row_to_counter(row: &rusqlite::Row<'_>) -> Result<Counter, StoreError> {
    let id: i64 = row.get(0)?;
    let name: String = row.get(1)?;
    let per_year: Option<i64> = row.get(2)?;
    let per_day: Option<i64> = row.get(3)?;
    let created: String = row.get(4)?;
    let step: i64 = row.get(5)?;
    let per_week: Option<i64> = row.get(6)?;
    let big_step: Option<i64> = row.get(7)?;
    let celebration: Option<String> = row.get(8)?;
    let to_u32 =
        |g: i64| u32::try_from(g).map_err(|_| StoreError(format!("bad goal {g} in database")));
    let bad = |e: super::super::domain::counter::ValidationError| StoreError(e.to_string());
    let goal = match (per_year, per_week, per_day) {
        (Some(g), _, _) => Some(Goal::per_year(to_u32(g)?).map_err(bad)?),
        (None, Some(g), _) => Some(Goal::per_week(to_u32(g)?).map_err(bad)?),
        (None, None, Some(g)) => Some(Goal::per_day(to_u32(g)?).map_err(bad)?),
        (None, None, None) => None,
    };
    Ok(Counter {
        id: CounterId(id),
        name: CounterName::new(&name).map_err(|e| StoreError(e.to_string()))?,
        goal,
        step: Step::new(to_u32(step)?).map_err(|e| StoreError(e.to_string()))?,
        big_step: big_step
            .map(|b| Step::new(to_u32(b)?).map_err(|e| StoreError(e.to_string())))
            .transpose()?,
        // An unknown key means a newer build wrote it; fall back to the
        // app-wide setting rather than refusing to open the counter.
        celebration: celebration.as_deref().and_then(Celebration::from_key),
        created_on: parse_day(&created)?,
    })
}

/// The nullable goal columns a goal maps to: (per year, per day, per week).
fn goal_columns(goal: Option<Goal>) -> (Option<u32>, Option<u32>, Option<u32>) {
    match goal {
        Some(Goal::PerYear(n)) => (Some(n), None, None),
        Some(Goal::PerDay(n)) => (None, Some(n), None),
        Some(Goal::PerWeek(n)) => (None, None, Some(n)),
        None => (None, None, None),
    }
}

const COUNTER_COLS: &str = "id, name, goal_per_year, goal_per_day, created_on, step, \
                            goal_per_week, big_step, celebration";

impl CounterStore for SqliteStore {
    fn list_counters(&self) -> Result<Vec<Counter>, StoreError> {
        let conn = self.conn()?;
        let mut stmt = conn.prepare(&format!("SELECT {COUNTER_COLS} FROM counters ORDER BY id"))?;
        let rows = stmt.query_map([], |r| Ok(row_to_counter(r)))?;
        rows.map(|r| r?).collect()
    }

    fn fetch_counter(&self, id: CounterId) -> Result<Option<Counter>, StoreError> {
        let conn = self.conn()?;
        conn.query_row(
            &format!("SELECT {COUNTER_COLS} FROM counters WHERE id = ?1"),
            params![id.0],
            |r| Ok(row_to_counter(r)),
        )
        .optional()?
        .transpose()
    }

    fn create_counter(
        &self,
        name: &CounterName,
        goal: Option<Goal>,
        step: Step,
        big_step: Option<Step>,
        celebration: Option<Celebration>,
        today: NaiveDate,
    ) -> Result<Counter, StoreError> {
        let conn = self.conn()?;
        if name_in_use(&conn, name, None)? {
            return Err(StoreError(names::name_taken(name)));
        }
        let (per_year, per_day, per_week) = goal_columns(goal);
        conn.execute(
            "INSERT INTO counters (name, goal_per_year, goal_per_day, goal_per_week, created_on, step, big_step, celebration)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                name.as_str(),
                per_year,
                per_day,
                per_week,
                today.format("%Y-%m-%d").to_string(),
                step.get(),
                big_step.map(Step::get),
                celebration.map(Celebration::key)
            ],
        )?;
        Ok(Counter {
            id: CounterId(conn.last_insert_rowid()),
            name: name.clone(),
            goal,
            step,
            big_step,
            celebration,
            created_on: today,
        })
    }

    fn update_counter(
        &self,
        id: CounterId,
        name: &CounterName,
        goal: Option<Goal>,
        step: Step,
        big_step: Option<Step>,
        celebration: Option<Celebration>,
    ) -> Result<(), StoreError> {
        let conn = self.conn()?;
        // Only a change of name is checked, so a counter keeps its own
        // name in any case.
        let current: Option<String> = conn
            .query_row(
                "SELECT name FROM counters WHERE id = ?1",
                params![id.0],
                |r| r.get(0),
            )
            .optional()?;
        let renamed = current.is_none_or(|c| c.trim().to_lowercase() != names::key(name));
        if renamed && name_in_use(&conn, name, Some(id))? {
            return Err(StoreError(names::name_taken(name)));
        }
        let (per_year, per_day, per_week) = goal_columns(goal);
        conn.execute(
            "UPDATE counters
             SET name = ?1, goal_per_year = ?2, goal_per_day = ?3, goal_per_week = ?4, step = ?5,
                 big_step = ?6, celebration = ?7
             WHERE id = ?8",
            params![
                name.as_str(),
                per_year,
                per_day,
                per_week,
                step.get(),
                big_step.map(Step::get),
                celebration.map(Celebration::key),
                id.0
            ],
        )?;
        Ok(())
    }

    fn delete_counter(&self, id: CounterId) -> Result<(), StoreError> {
        self.conn()?
            .execute("DELETE FROM counters WHERE id = ?1", params![id.0])?;
        Ok(())
    }

    fn entries(&self, id: CounterId) -> Result<Vec<DayCount>, StoreError> {
        let conn = self.conn()?;
        let mut stmt =
            conn.prepare("SELECT day, count FROM entries WHERE counter_id = ?1 ORDER BY day")?;
        let rows = stmt.query_map(params![id.0], |r| {
            let day: String = r.get(0)?;
            let count: i64 = r.get(1)?;
            Ok((day, count))
        })?;
        rows.map(|r| {
            let (day, count) = r?;
            Ok(DayCount {
                day: parse_day(&day)?,
                count: u32::try_from(count)
                    .map_err(|_| StoreError(format!("bad count {count} in database")))?,
            })
        })
        .collect()
    }

    fn rebuild_entries(&self, prefs: &Preferences) -> Result<(), StoreError> {
        self.rebuild(prefs)
    }

    fn restore(&self, backup: &Backup, on_conflict: OnConflict) -> Result<Restored, StoreError> {
        let mut conn = self.conn()?;
        let tx = conn.transaction()?;
        // The store's counters before the import, by id and compared name.
        // A backup's own names are already unique (`backup::parse`).
        let before: Vec<(i64, String)> = {
            let mut stmt = tx.prepare("SELECT id, name FROM counters")?;
            let rows = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?.trim().to_lowercase(),
                ))
            })?;
            rows.collect::<Result<_, _>>()?
        };
        let had: BTreeSet<&str> = before.iter().map(|(_, key)| key.as_str()).collect();
        let incoming: BTreeSet<String> = backup
            .counters
            .iter()
            .map(|c| names::key(&c.name))
            .collect();
        let mut restored = Restored::default();
        if on_conflict == OnConflict::Replace {
            for (id, key) in &before {
                if incoming.contains(key) {
                    tx.execute("DELETE FROM counters WHERE id = ?1", params![id])?;
                }
            }
        }
        for c in &backup.counters {
            let clash = had.contains(names::key(&c.name).as_str());
            match (clash, on_conflict) {
                (true, OnConflict::Keep) => {
                    restored.kept = restored.kept.saturating_add(1);
                    continue;
                }
                (true, OnConflict::Replace) => {
                    restored.replaced = restored.replaced.saturating_add(1);
                }
                (false, _) => restored.added = restored.added.saturating_add(1),
            }
            let (per_year, per_day, per_week) = goal_columns(c.goal);
            tx.execute(
                "INSERT INTO counters (name, goal_per_year, goal_per_day, goal_per_week, created_on, step, big_step, celebration)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    c.name.as_str(),
                    per_year,
                    per_day,
                    per_week,
                    c.created_on.format(DAY_FORMAT).to_string(),
                    c.step.get(),
                    c.big_step.map(Step::get),
                    c.celebration.map(Celebration::key)
                ],
            )?;
            let id = tx.last_insert_rowid();
            for e in &c.entries {
                tx.execute(
                    "INSERT INTO entries (counter_id, day, count) VALUES (?1, ?2, ?3)",
                    params![id, e.day.format(DAY_FORMAT).to_string(), e.count],
                )?;
            }
            for e in &c.events {
                tx.execute(
                    "INSERT INTO events (counter_id, at, delta) VALUES (?1, ?2, ?3)",
                    params![id, e.at.format(AT_FORMAT).to_string(), e.delta],
                )?;
            }
        }
        tx.commit()?;
        Ok(restored)
    }

    fn events(&self, id: CounterId) -> Result<Vec<Event>, StoreError> {
        let conn = self.conn()?;
        let mut stmt =
            conn.prepare("SELECT at, delta FROM events WHERE counter_id = ?1 ORDER BY at")?;
        let rows = stmt.query_map(params![id.0], |r| {
            let at: String = r.get(0)?;
            let delta: i64 = r.get(1)?;
            Ok((at, delta))
        })?;
        rows.map(|r| {
            let (at, delta) = r?;
            let at = NaiveDateTime::parse_from_str(&at, "%Y-%m-%dT%H:%M:%S")
                .map_err(|e| StoreError(format!("bad time {at:?} in database: {e}")))?;
            Ok(Event { at, delta })
        })
        .collect()
    }

    fn adjust(
        &self,
        id: CounterId,
        at: NaiveDateTime,
        day: NaiveDate,
        delta: i64,
    ) -> Result<u32, StoreError> {
        let mut conn = self.conn()?;
        // The tap and its day's count are written together or not at all.
        let tx = conn.transaction()?;
        tx.execute(
            "INSERT INTO events (counter_id, at, delta) VALUES (?1, ?2, ?3)",
            params![id.0, at.format("%Y-%m-%dT%H:%M:%S").to_string(), delta],
        )?;
        let day = day.format("%Y-%m-%d").to_string();
        let current: i64 = tx
            .query_row(
                "SELECT count FROM entries WHERE counter_id = ?1 AND day = ?2",
                params![id.0, day],
                |r| r.get(0),
            )
            .optional()?
            .unwrap_or(0);
        let next = current.saturating_add(delta).max(0);
        if next == 0 {
            tx.execute(
                "DELETE FROM entries WHERE counter_id = ?1 AND day = ?2",
                params![id.0, day],
            )?;
        } else {
            tx.execute(
                "INSERT INTO entries (counter_id, day, count) VALUES (?1, ?2, ?3)
                 ON CONFLICT (counter_id, day) DO UPDATE SET count = excluded.count",
                params![id.0, day, next],
            )?;
        }
        tx.commit()?;
        Ok(u32::try_from(next).unwrap_or(u32::MAX))
    }
}

impl SqliteStore {
    fn setting(&self, key: &str) -> Result<Option<String>, StoreError> {
        Ok(self
            .conn()?
            .query_row(
                "SELECT value FROM settings WHERE key = ?1",
                params![key],
                |r| r.get(0),
            )
            .optional()?)
    }

    fn set_setting(&self, key: &str, value: &str) -> Result<(), StoreError> {
        self.conn()?.execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2)
             ON CONFLICT (key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?;
        Ok(())
    }
}

impl SqliteStore {
    /// Every counter's entries, re-derived from its events under `prefs`.
    fn rebuild(&self, prefs: &Preferences) -> Result<(), StoreError> {
        let mut conn = self.conn()?;
        let tx = conn.transaction()?;
        tx.execute("DELETE FROM entries", [])?;
        let mut totals: std::collections::BTreeMap<(i64, NaiveDate), i64> =
            std::collections::BTreeMap::new();
        {
            let mut stmt = tx.prepare("SELECT counter_id, at, delta FROM events")?;
            let rows = stmt.query_map([], |r| {
                let id: i64 = r.get(0)?;
                let at: String = r.get(1)?;
                let delta: i64 = r.get(2)?;
                Ok((id, at, delta))
            })?;
            for row in rows {
                let (id, at, delta) = row?;
                let at = NaiveDateTime::parse_from_str(&at, "%Y-%m-%dT%H:%M:%S")
                    .map_err(|e| StoreError(format!("bad time {at:?} in database: {e}")))?;
                let total = totals.entry((id, prefs.day_of(at))).or_default();
                *total = total.saturating_add(delta);
            }
        }
        for ((id, day), total) in totals {
            if total > 0 {
                tx.execute(
                    "INSERT INTO entries (counter_id, day, count) VALUES (?1, ?2, ?3)",
                    params![id, day.format("%Y-%m-%d").to_string(), total],
                )?;
            }
        }
        tx.commit()?;
        Ok(())
    }
}

impl SettingsStore for SqliteStore {
    fn preferences(&self) -> Result<Preferences, StoreError> {
        let Some(saved) = self.setting(PREFS_KEY)? else {
            return Ok(Preferences::default());
        };
        serde_json::from_str(&saved)
            .map_err(|e| StoreError(format!("bad settings in database: {e}")))
    }

    fn set_preferences(&self, prefs: &Preferences) -> Result<(), StoreError> {
        let json = serde_json::to_string(prefs).map_err(|e| StoreError(e.to_string()))?;
        self.set_setting(PREFS_KEY, &json)
    }

    fn date_format(&self) -> Result<DateFormat, StoreError> {
        let Some(saved) = self.setting(DATE_FORMAT_KEY)? else {
            return Ok(DateFormat::default());
        };
        // `from_key` takes an unknown key for the default, whose own key differs.
        let format = DateFormat::from_key(&saved);
        if format.key() == saved {
            Ok(format)
        } else {
            Err(StoreError(format!("bad date format {saved:?} in database")))
        }
    }

    fn set_date_format(&self, format: DateFormat) -> Result<(), StoreError> {
        self.set_setting(DATE_FORMAT_KEY, format.key())
    }

    fn theme(&self) -> Result<Option<ThemeConfig>, StoreError> {
        // A retired theme reads back as its replacement, and one that names
        // no theme as Gruvbox in the same mode.
        self.setting(THEME_KEY)?
            .map(|saved| serde_json::from_str(&saved).map(ThemeConfig::resolve))
            .transpose()
            .map_err(|e| StoreError(format!("bad theme in database: {e}")))
    }

    fn set_theme(&self, theme: &ThemeConfig) -> Result<(), StoreError> {
        let json = serde_json::to_string(theme).map_err(|e| StoreError(e.to_string()))?;
        self.conn()?.execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2)
             ON CONFLICT (key) DO UPDATE SET value = excluded.value",
            params![THEME_KEY, json],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    fn at(y: i32, m: u32, day: u32) -> NaiveDateTime {
        d(y, m, day).and_hms_opt(7, 30, 0).unwrap()
    }

    fn store() -> SqliteStore {
        SqliteStore::in_memory().unwrap()
    }

    #[test]
    fn create_list_get_delete() {
        let s = store();
        let name = CounterName::new("pull-ups").unwrap();
        let c = s
            .create_counter(
                &name,
                Some(Goal::per_year(5000).unwrap()),
                Step::default(),
                None,
                None,
                d(2026, 9, 19),
            )
            .unwrap();
        assert_eq!(s.list_counters().unwrap(), vec![c.clone()]);
        assert_eq!(s.fetch_counter(c.id).unwrap(), Some(c.clone()));
        s.delete_counter(c.id).unwrap();
        assert_eq!(s.list_counters().unwrap().len(), 0);
        assert_eq!(s.fetch_counter(c.id).unwrap(), None);
    }

    #[test]
    fn update_persists_name_goal_and_step() {
        let s = store();
        let c = s
            .create_counter(
                &CounterName::new("x").unwrap(),
                None,
                Step::default(),
                None,
                None,
                d(2026, 1, 1),
            )
            .unwrap();
        s.update_counter(
            c.id,
            &CounterName::new("pull-ups").unwrap(),
            Some(Goal::per_day(20).unwrap()),
            Step::new(25).unwrap(),
            Step::new(50).ok(),
            Some(Celebration::Poppers),
        )
        .unwrap();
        let got = s.fetch_counter(c.id).unwrap().unwrap();
        assert_eq!(got.name.as_str(), "pull-ups");
        assert_eq!(got.goal, Some(Goal::PerDay(20)));
        assert_eq!(got.step.get(), 25);
        assert_eq!(got.big_step, Step::new(50).ok(), "the big step round trips");
        assert_eq!(
            got.celebration,
            Some(Celebration::Poppers),
            "the celebration round trips"
        );
        s.update_counter(
            c.id,
            &got.name,
            Some(Goal::per_week(100).unwrap()),
            got.step,
            got.big_step,
            got.celebration,
        )
        .unwrap();
        assert_eq!(
            s.fetch_counter(c.id).unwrap().unwrap().goal,
            Some(Goal::PerWeek(100))
        );
        s.update_counter(c.id, &got.name, None, got.step, None, None)
            .unwrap();
        assert_eq!(s.fetch_counter(c.id).unwrap().unwrap().goal, None);
    }

    #[test]
    fn adjust_upserts_clamps_and_removes_zero_rows() {
        let s = store();
        let c = s
            .create_counter(
                &CounterName::new("x").unwrap(),
                None,
                Step::default(),
                None,
                None,
                d(2026, 1, 1),
            )
            .unwrap();
        let today = at(2026, 1, 1);
        assert_eq!(s.adjust(c.id, today, today.date(), 3).unwrap(), 3);
        assert_eq!(s.adjust(c.id, today, today.date(), 2).unwrap(), 5);
        assert_eq!(s.adjust(c.id, today, today.date(), -10).unwrap(), 0);
        assert_eq!(s.events(c.id).unwrap().len(), 3);
        assert_eq!(s.entries(c.id).unwrap().len(), 0);
        s.adjust(c.id, at(2026, 1, 2), d(2026, 1, 2), 7).unwrap();
        s.adjust(c.id, at(2026, 1, 1), d(2026, 1, 1), 1).unwrap();
        assert_eq!(
            s.entries(c.id).unwrap(),
            vec![
                DayCount {
                    day: d(2026, 1, 1),
                    count: 1
                },
                DayCount {
                    day: d(2026, 1, 2),
                    count: 7
                },
            ]
        );
    }

    #[test]
    fn deleting_counter_cascades_entries() {
        let s = store();
        let c = s
            .create_counter(
                &CounterName::new("x").unwrap(),
                None,
                Step::default(),
                None,
                None,
                d(2026, 1, 1),
            )
            .unwrap();
        s.adjust(c.id, at(2026, 1, 1), d(2026, 1, 1), 1).unwrap();
        s.delete_counter(c.id).unwrap();
        assert_eq!(s.entries(c.id).unwrap().len(), 0);
        assert_eq!(s.events(c.id).unwrap().len(), 0);
    }

    #[test]
    fn theme_round_trips() {
        let s = store();
        assert!(s.theme().unwrap().is_none());
        let t = ThemeConfig {
            name: "dracula".to_string(),
            is_dark: false,
        };
        s.set_theme(&t).unwrap();
        // ThemeConfig has no Debug impl, so compare field by field.
        let got = s.theme().unwrap().unwrap();
        assert_eq!(got.name, "dracula");
        assert!(!got.is_dark);
    }

    #[test]
    fn a_retired_theme_reads_back_as_its_replacement() {
        let s = store();
        s.set_theme(&ThemeConfig {
            name: "visual-studio".to_string(),
            is_dark: false,
        })
        .unwrap();
        let got = s.theme().unwrap().unwrap();
        assert_eq!(got.name, "vscode");
        assert!(!got.is_dark);
    }

    #[test]
    fn a_theme_no_build_lists_reads_back_as_gruvbox_in_its_mode() {
        let s = store();
        for (name, is_dark) in [("a-theme-from-a-newer-build", true), ("flexoki", false)] {
            s.set_theme(&ThemeConfig {
                name: name.to_string(),
                is_dark,
            })
            .unwrap();
            let got = s.theme().unwrap().unwrap();
            assert_eq!(got.name, "gruvbox", "{name}");
            assert_eq!(got.is_dark, is_dark, "{name} keeps its mode");
        }
    }

    #[test]
    fn date_format_round_trips_and_defaults() {
        let s = store();
        assert_eq!(s.date_format().unwrap(), DateFormat::MonthDayYear);
        s.set_date_format(DateFormat::DayMonthYear).unwrap();
        assert_eq!(s.date_format().unwrap(), DateFormat::DayMonthYear);
    }

    #[test]
    fn preferences_round_trip_and_default() {
        let s = store();
        assert_eq!(s.preferences().unwrap(), Preferences::default());
        let p = Preferences {
            rollover_hour: 4,
            ..Preferences::default()
        };
        s.set_preferences(&p).unwrap();
        assert_eq!(s.preferences().unwrap(), p);
    }

    #[test]
    fn damaged_settings_fail_to_read() {
        let s = store();
        for damaged in ["", "{", r#"{"week_start":"Someday"}"#] {
            s.set_setting(PREFS_KEY, damaged).unwrap();
            assert!(s.preferences().is_err(), "{damaged:?}");
        }
        for damaged in ["", "{", "[]"] {
            s.set_setting(THEME_KEY, damaged).unwrap();
            assert!(s.theme().is_err(), "{damaged:?}");
        }
        for damaged in ["", "ymd"] {
            s.set_setting(DATE_FORMAT_KEY, damaged).unwrap();
            assert!(s.date_format().is_err(), "{damaged:?}");
        }
    }

    #[test]
    fn rebuild_reassigns_late_taps_by_rollover() {
        let s = store();
        let c = s
            .create_counter(
                &CounterName::new("x").unwrap(),
                None,
                Step::default(),
                None,
                None,
                d(2026, 1, 1),
            )
            .unwrap();
        let late = d(2026, 1, 2).and_hms_opt(0, 30, 0).unwrap();
        s.adjust(c.id, late, d(2026, 1, 2), 5).unwrap();
        assert_eq!(s.entries(c.id).unwrap()[0].day, d(2026, 1, 2));
        let p = Preferences {
            rollover_hour: 4,
            ..Preferences::default()
        };
        s.rebuild_entries(&p).unwrap();
        let entries = s.entries(c.id).unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].day, d(2026, 1, 1));
        assert_eq!(entries[0].count, 5);
    }

    /// Build a database at an older schema version, the way an installed app
    /// would have left it, then open it and see whether the upgrade lands.
    fn aged_db(dir: &std::path::Path, version: i64, steps: &[&str]) -> std::path::PathBuf {
        let path = dir.join("aged.db");
        let conn = Connection::open(&path).unwrap();
        for s in steps {
            conn.execute_batch(s).unwrap();
        }
        conn.execute(
            "INSERT INTO counters (id, name, goal_per_year, created_on) \
             VALUES (1, 'pushups', 3650, '2026-01-01')",
            [],
        )
        .unwrap();
        conn.pragma_update(None, "user_version", version).unwrap();
        drop(conn);
        path
    }

    /// Every other store test starts from `in_memory()`, which is version 0,
    /// so all five rungs always run and the version guards are never
    /// exercised. That leaves the path a real phone takes, an existing
    /// database being upgraded, with no coverage at all: a change from
    /// `if version < 5` to `if version < 4` passes every other test while
    /// breaking every install that already has data.
    #[test]
    fn opens_a_database_left_at_every_older_version() {
        let ladder = [
            SCHEMA_V1, SCHEMA_V2, SCHEMA_V3, SCHEMA_V4, SCHEMA_V5, SCHEMA_V6, SCHEMA_V7,
        ];
        for version in 1..=SCHEMA_VERSION {
            let dir = std::env::temp_dir().join(format!("cairn-aged-{version}"));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            let steps: Vec<&str> = ladder
                .iter()
                .take(usize::try_from(version).unwrap())
                .copied()
                .collect();
            let path = aged_db(&dir, version, &steps);

            let s = SqliteStore::open(&path)
                .unwrap_or_else(|e| panic!("v{version} database would not open: {e}"));
            let list = s
                .list_counters()
                .unwrap_or_else(|e| panic!("v{version} database would not read: {e}"));
            assert_eq!(list.len(), 1, "v{version} lost the existing counter");
            assert_eq!(list[0].name.as_str(), "pushups");
            let _ = std::fs::remove_dir_all(&dir);
        }
    }

    #[test]
    fn migrate_is_idempotent() {
        let conn = Connection::open_in_memory().unwrap();
        migrate(&conn).unwrap();
        migrate(&conn).unwrap();
        let v: i64 = conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap();
        assert_eq!(v, SCHEMA_VERSION);
    }

    /// A store with two counters, every optional setting used on one, and
    /// entries and taps (an undo among them) on both.
    fn filled() -> SqliteStore {
        let s = store();
        let push = s
            .create_counter(
                &CounterName::new("Push-ups").unwrap(),
                Some(Goal::per_day(50).unwrap()),
                Step::new(10).unwrap(),
                Some(Step::new(25).unwrap()),
                Celebration::ALL.last().copied(),
                d(2025, 12, 30),
            )
            .unwrap();
        let read = s
            .create_counter(
                &CounterName::new("Pages").unwrap(),
                None,
                Step::default(),
                None,
                None,
                d(2026, 1, 1),
            )
            .unwrap();
        s.adjust(push.id, at(2026, 1, 1), d(2026, 1, 1), 10)
            .unwrap();
        s.adjust(push.id, at(2026, 1, 1), d(2026, 1, 1), 25)
            .unwrap();
        s.adjust(push.id, at(2026, 1, 1), d(2026, 1, 1), -10)
            .unwrap();
        s.adjust(push.id, at(2026, 1, 3), d(2026, 1, 3), 10)
            .unwrap();
        s.adjust(read.id, at(2026, 1, 2), d(2026, 1, 2), 1).unwrap();
        s
    }

    fn names(s: &SqliteStore) -> Vec<String> {
        s.list_counters()
            .unwrap()
            .into_iter()
            .map(|c| c.name.as_str().to_string())
            .collect()
    }

    #[test]
    fn a_backup_round_trips_through_its_file_into_an_empty_store() {
        let from = filled();
        let backup = Backup::from_store(&from).unwrap();
        let text = backup.to_json().unwrap();
        let read = crate::domain::counter::backup::parse(&text).unwrap();
        assert_eq!(read, backup, "the file reads back as written");

        let to = store();
        let restored = to.restore(&read, OnConflict::Keep).unwrap();
        assert_eq!(
            restored,
            Restored {
                added: 2,
                replaced: 0,
                kept: 0
            }
        );
        assert_eq!(
            Backup::from_store(&to).unwrap(),
            backup,
            "every counter, setting, entry and tap is back"
        );
    }

    #[test]
    fn keep_leaves_a_shared_counter_and_adds_the_rest() {
        let backup = Backup::from_store(&filled()).unwrap();
        let s = store();
        let mine = s
            .create_counter(
                &CounterName::new("Pages").unwrap(),
                None,
                Step::default(),
                None,
                None,
                d(2026, 5, 5),
            )
            .unwrap();
        s.adjust(mine.id, at(2026, 5, 5), d(2026, 5, 5), 7).unwrap();
        let restored = s.restore(&backup, OnConflict::Keep).unwrap();
        assert_eq!((restored.added, restored.kept), (1, 1));
        assert_eq!(names(&s), ["Pages", "Push-ups"]);
        assert_eq!(
            s.entries(mine.id).unwrap().len(),
            1,
            "mine keeps its own day"
        );
        assert_eq!(s.fetch_counter(mine.id).unwrap(), Some(mine));
    }

    #[test]
    fn replace_swaps_a_shared_counter_for_the_backups() {
        let backup = Backup::from_store(&filled()).unwrap();
        let s = store();
        let mine = s
            .create_counter(
                &CounterName::new("Pages").unwrap(),
                None,
                Step::default(),
                None,
                None,
                d(2026, 5, 5),
            )
            .unwrap();
        s.adjust(mine.id, at(2026, 5, 5), d(2026, 5, 5), 7).unwrap();
        let restored = s.restore(&backup, OnConflict::Replace).unwrap();
        assert_eq!((restored.added, restored.replaced), (1, 1));
        assert_eq!(
            Backup::from_store(&s).unwrap(),
            backup,
            "only the backup's counters remain, mine and its day gone"
        );
    }

    #[test]
    fn a_failed_import_writes_nothing() {
        let backup = Backup::from_store(&filled()).unwrap();
        let s = store();
        let mine = s
            .create_counter(
                &CounterName::new("Pages").unwrap(),
                None,
                Step::default(),
                None,
                None,
                d(2026, 5, 5),
            )
            .unwrap();
        let before = Backup::from_store(&s).unwrap();
        // The last tap the import writes (Pages' only one) fails, after
        // Push-ups and the replace's delete have gone in.
        s.conn()
            .unwrap()
            .execute_batch(
                "CREATE TRIGGER no_pages BEFORE INSERT ON events
                 WHEN NEW.counter_id = (SELECT MAX(id) FROM counters)
                  AND (SELECT name FROM counters WHERE id = NEW.counter_id) = 'Pages'
                 BEGIN SELECT RAISE(ABORT, 'disk full'); END;",
            )
            .unwrap();
        assert!(s.restore(&backup, OnConflict::Replace).is_err());
        assert_eq!(
            Backup::from_store(&s).unwrap(),
            before,
            "the store is as it was"
        );
        assert_eq!(s.fetch_counter(mine.id).unwrap(), Some(mine));
    }

    fn make(s: &SqliteStore, name: &str) -> Result<Counter, StoreError> {
        let name = CounterName::new(name).unwrap();
        s.create_counter(&name, None, Step::default(), None, None, d(2026, 5, 5))
    }

    #[test]
    fn a_store_with_repeated_names_renames_the_later_ones_once() {
        let conn = Connection::open_in_memory().unwrap();
        migrate(&conn).unwrap();
        for (name, day) in [
            ("Pull-ups", "2026-01-01"),
            ("pull-ups", "2026-02-01"),
            ("Squats", "2026-01-05"),
            ("Pull-ups (1)", "2026-03-01"),
            ("PULL-UPS", "2026-03-02"),
        ] {
            conn.execute(
                "INSERT INTO counters (name, created_on) VALUES (?1, ?2)",
                params![name, day],
            )
            .unwrap();
        }
        conn.pragma_update(None, "user_version", 7).unwrap();
        migrate(&conn).unwrap();
        let mut stmt = conn
            .prepare("SELECT name FROM counters ORDER BY id")
            .unwrap();
        let names: Vec<String> = stmt
            .query_map([], |r| r.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(
            names,
            [
                "Pull-ups",
                "pull-ups (2)",
                "Squats",
                "Pull-ups (1)",
                "PULL-UPS (3)"
            ],
            "the oldest keeps its name and the later ones take the next free suffix"
        );
        let v: i64 = conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap();
        assert_eq!(v, SCHEMA_VERSION);
    }

    #[test]
    fn a_name_already_taken_is_refused_on_create() {
        let s = store();
        make(&s, "Pull-ups").unwrap();
        let err = make(&s, " pull-UPS ").unwrap_err();
        assert_eq!(err.to_string(), "a counter named pull-UPS already exists");
        assert_eq!(names(&s), ["Pull-ups"]);
    }

    #[test]
    fn a_rename_to_a_taken_name_is_refused_but_a_case_change_is_not() {
        let s = store();
        let pull = make(&s, "Pull-ups").unwrap();
        let squats = make(&s, "Squats").unwrap();
        let rename = |id, name: &str| {
            s.update_counter(
                id,
                &CounterName::new(name).unwrap(),
                None,
                Step::default(),
                None,
                None,
            )
        };
        assert!(
            rename(squats.id, "PULL-UPS").is_err(),
            "taken by another counter"
        );
        assert!(
            rename(pull.id, "pull-ups").is_ok(),
            "its own name in another case"
        );
        assert!(rename(pull.id, "Chin-ups").is_ok());
        assert_eq!(names(&s), ["Chin-ups", "Squats"]);
    }

    #[test]
    fn an_import_matches_names_without_case_and_counts_what_it_kept() {
        let s = store();
        make(&s, "push-ups").unwrap();
        let backup = Backup::from_store(&filled()).unwrap();
        let shared = backup.conflicts(&s.list_counters().unwrap());
        assert_eq!(shared.len(), 1, "Push-ups and push-ups are one name");
        let restored = s.restore(&backup, OnConflict::Keep).unwrap();
        assert_eq!(
            restored.kept,
            shared.len(),
            "the dialog and the toast agree"
        );
        assert_eq!(
            names(&s),
            ["push-ups", "Pages"],
            "mine stays, the rest is added"
        );
        let replaced = store();
        make(&replaced, "PAGES").unwrap();
        let done = replaced.restore(&backup, OnConflict::Replace).unwrap();
        assert_eq!((done.added, done.replaced), (1, 1));
        assert_eq!(
            names(&replaced),
            ["Push-ups", "Pages"],
            "the backup's, in its order"
        );
    }

    /// Whether `counters` has `column`.
    fn has(conn: &Connection, column: &str) -> bool {
        conn.prepare("SELECT 1 FROM pragma_table_info('counters') WHERE name = ?1")
            .unwrap()
            .exists([column])
            .unwrap()
    }

    fn user_version(conn: &Connection) -> i64 {
        conn.query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap()
    }

    #[test]
    fn a_database_cut_off_part_way_up_still_opens() {
        let ladder = [
            SCHEMA_V1, SCHEMA_V2, SCHEMA_V3, SCHEMA_V4, SCHEMA_V5, SCHEMA_V6, SCHEMA_V7,
        ];
        // Steps done up to `done`, the version still what it was at `from`.
        for done in 1..=ladder.len() {
            for from in 0..=done {
                let conn = Connection::open_in_memory().unwrap();
                for step in ladder.iter().take(done) {
                    conn.execute_batch(step).unwrap();
                }
                conn.execute(
                    "INSERT INTO counters (id, name, created_on) VALUES (1, 'pushups', '2026-01-01')",
                    [],
                )
                .unwrap();
                conn.pragma_update(None, "user_version", i64::try_from(from).unwrap())
                    .unwrap();
                let s = SqliteStore::init(conn)
                    .unwrap_or_else(|e| panic!("at v{from} with {done} steps done: {e}"));
                assert_eq!(names(&s), ["pushups"], "at v{from} with {done} steps done");
                assert_eq!(user_version(&s.conn().unwrap()), SCHEMA_VERSION);
            }
        }
    }

    #[test]
    fn a_step_that_fails_leaves_the_steps_before_it_and_none_of_itself() {
        let conn = Connection::open_in_memory().unwrap();
        for step in [
            SCHEMA_V1, SCHEMA_V2, SCHEMA_V3, SCHEMA_V4, SCHEMA_V5, SCHEMA_V6,
        ] {
            conn.execute_batch(step).unwrap();
        }
        conn.pragma_update(None, "user_version", 6).unwrap();
        // The last step renames counters 2 and 3; the second rename fails.
        conn.execute_batch(
            "INSERT INTO counters (id, name, created_on) VALUES
                 (1, 'Squats', '2026-01-01'),
                 (2, 'squats', '2026-01-02'),
                 (3, 'SQUATS', '2026-01-03');
             CREATE TRIGGER cut_off BEFORE UPDATE ON counters WHEN old.id = 3
             BEGIN SELECT RAISE(ABORT, 'cut off'); END;",
        )
        .unwrap();
        assert!(migrate(&conn).is_err());
        assert_eq!(user_version(&conn), 7, "each step carries its version");
        assert!(has(&conn, "celebration"));
        let second: String = conn
            .query_row("SELECT name FROM counters WHERE id = 2", [], |r| r.get(0))
            .unwrap();
        assert_eq!(
            second, "squats",
            "the first rename goes back with the second"
        );

        conn.execute_batch("DROP TRIGGER cut_off;").unwrap();
        migrate(&conn).unwrap();
        assert_eq!(user_version(&conn), SCHEMA_VERSION);
    }

    #[test]
    fn a_press_that_loses_its_count_leaves_no_tap() {
        let s = store();
        let c = make(&s, "Pushups").unwrap();
        s.conn()
            .unwrap()
            .execute_batch(
                "CREATE TRIGGER cut_off BEFORE INSERT ON entries
                 BEGIN SELECT RAISE(ABORT, 'cut off'); END;",
            )
            .unwrap();
        assert!(s.adjust(c.id, at(2026, 1, 1), d(2026, 1, 1), 5).is_err());
        assert!(
            s.events(c.id).unwrap().is_empty(),
            "no tap without its count"
        );

        s.conn()
            .unwrap()
            .execute_batch("DROP TRIGGER cut_off;")
            .unwrap();
        assert_eq!(s.adjust(c.id, at(2026, 1, 1), d(2026, 1, 1), 5).unwrap(), 5);
        assert_eq!(s.events(c.id).unwrap().len(), 1);
    }
}
