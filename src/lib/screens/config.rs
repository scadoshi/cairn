//! Settings: the hint topics, and the Data rows' backup, import and CSV
//! export with the line each leaves under its row.
//!
//! A picker's tap is a [`Pick`], applied to the app's preference signal,
//! which the app persists. The files are the client's to write and read: an export or a
//! backup is an effect, answered with what happened, and what happened is
//! said once, in a note under the row that did it.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use chrono::Weekday;

use crate::domain::counter::CounterName;
use crate::domain::counter::backup::{Backup, OnConflict, Restored};
use crate::domain::preferences::{
    self, Celebration, CounterOrder, Font, Logo, Preferences, RingShape,
};

/// What Replace and Keep mine do, under the conflict dialog's names.
pub const CONFLICT_BODY: &str = "Replace swaps yours, and their history, for the backup's. Keep mine leaves yours and imports the rest.";

/// Which row's hint is showing.
#[expect(missing_docs, reason = "each names its Settings row")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Topic {
    AppIcon,
    Mark,
    Font,
    RingShape,
    Celebration,
    Dates,
    DayStarts,
    WeekStarts,
    RestDays,
    SortCounters,
    ConfirmMinus,
    Backup,
    Export,
}

/// A tap on one of Settings' pickers, with the value it stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pick {
    /// Mark: the letter.
    Mark(Logo),
    /// Font: the typeface.
    Font(Font),
    /// Ring shape: the outline of the goal rings.
    RingShape(RingShape),
    /// Day starts: the rollover hour.
    DayStarts(u32),
    /// Week starts: Monday or Sunday.
    WeekStarts(Weekday),
    /// Rest days: a day, which flips.
    RestDay(Weekday),
    /// Sort: the order.
    Sort(CounterOrder),
    /// Goal animation: the animation.
    Animation(Celebration),
    /// Confirm minus: on or off.
    ConfirmMinus(bool),
}

/// `prefs` with `pick` applied: a rest day flips, every other pick sets its
/// value.
#[must_use]
pub fn picked(prefs: Preferences, pick: Pick) -> Preferences {
    let mut next = prefs;
    match pick {
        Pick::Mark(logo) => next.logo = logo,
        Pick::Font(font) => next.font = font,
        Pick::RingShape(shape) => next.ring_shape = shape,
        Pick::DayStarts(hour) => next.rollover_hour = hour,
        Pick::WeekStarts(day) => next.week_start = day,
        Pick::RestDay(day) => next.rest_days = preferences::rest_mask_toggled(prefs.rest_days, day),
        Pick::Sort(order) => next.counter_order = order,
        Pick::Animation(celebration) => next.celebration = celebration,
        Pick::ConfirmMinus(on) => next.confirm_minus = on,
    }
    next
}

/// The Data row a note sits under.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataRow {
    /// Backup's Export and Import.
    Backup,
    /// The CSV export.
    Export,
}

/// What the last file action did, said under its row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    /// The row it sits under.
    pub row: DataRow,
    /// What happened: where a file went, what was imported, or what failed.
    pub text: String,
    /// Whether it failed, which draws it in the error color.
    pub failed: bool,
}

impl Notice {
    fn done(row: DataRow, text: String) -> Self {
        Self {
            row,
            text,
            failed: false,
        }
    }

    fn failed(row: DataRow, text: String) -> Self {
        Self {
            row,
            text,
            failed: true,
        }
    }
}

/// An hour of the day, 0 to 23, as Settings and the Hour chart write it:
/// "Midnight", "8am", "12pm", "8pm".
pub fn rollover_label(hour: u32) -> String {
    match hour {
        0 => "Midnight".to_owned(),
        h @ 1..12 => format!("{h}am"),
        12 => "12pm".to_owned(),
        h => format!("{}pm", h.saturating_sub(12)),
    }
}

/// A path as a note names it: its last part, the file or the folder, since
/// the row's hint says where that is.
fn short(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}

/// What failed on `path`, which the note names by its last part.
pub fn file_error(path: &Path, e: &impl std::fmt::Display) -> String {
    format!("{}: {e}", short(path))
}

/// The export folder `dir` holds no backup.
pub fn no_backup(dir: &Path) -> String {
    format!("no backup in {}", short(dir))
}

/// "1 file written to {folder}", "3 files written to {folder}".
fn exported_line(n: usize, dir: &Path) -> String {
    let files = if n == 1 { "file" } else { "files" };
    format!("{n} {files} written to {}", short(dir))
}

/// "1 counter is already here", "3 counters are already here".
pub fn conflict_title(n: usize) -> String {
    if n == 1 {
        "1 counter is already here".to_owned()
    } else {
        format!("{n} counters are already here")
    }
}

/// The shared names, comma separated.
pub fn conflict_names(names: &[CounterName]) -> String {
    names
        .iter()
        .map(CounterName::as_str)
        .collect::<Vec<&str>>()
        .join(", ")
}

/// What an import did and the file it read.
fn restored_line(done: Restored, file: &Path) -> String {
    let imported = done.added.saturating_add(done.replaced);
    let mut line = match imported {
        1 => "Imported 1 counter".to_owned(),
        n => format!("Imported {n} counters"),
    };
    if done.replaced > 0 {
        let _ = write!(line, ", {} replaced", done.replaced);
    }
    if done.kept > 0 {
        let _ = write!(line, ", kept {} of yours", done.kept);
    }
    let _ = write!(line, ". Read from {}", short(file));
    line
}

/// A backup read and checked, with the names it shares with the store.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingImport {
    /// The backup.
    pub backup: Backup,
    /// Its counters' names the store already has.
    pub conflicts: Vec<CounterName>,
    /// The file it came from.
    pub file: PathBuf,
}

/// Settings' model.
#[derive(Debug, Default)]
pub struct State {
    notice: Option<Notice>,
    pending: Option<PendingImport>,
    /// The file a restore under way came from, for the note after it.
    restoring: Option<PathBuf>,
    topic: Option<Topic>,
}

/// What happened on Settings.
#[derive(Debug, Clone)]
pub enum Action {
    /// A row's ?.
    Topic(Topic),
    /// The CSV button.
    ExportCsv,
    /// The client's answer to [`Effect::ExportCsv`]: how many files and the
    /// folder, or what failed.
    Exported(Result<(usize, PathBuf), String>),
    /// Backup's Export.
    SaveBackup,
    /// The client's answer to [`Effect::SaveBackup`]: the file, or what failed.
    BackupSaved(Result<PathBuf, String>),
    /// Backup's Import.
    Import,
    /// The client's answer to [`Effect::ReadBackup`].
    BackupRead(Result<PendingImport, String>),
    /// Keep mine or Replace in the conflict dialog.
    Restore(OnConflict),
    /// The store's answer to [`Effect::Restore`].
    Restored(Result<Restored, String>),
}

/// What Settings asks the client to do.
#[derive(Debug, Clone)]
pub enum Effect {
    /// Write one CSV per counter, answering [`Action::Exported`].
    ExportCsv,
    /// Write the backup file, answering [`Action::BackupSaved`].
    SaveBackup,
    /// Read and check the newest backup, answering [`Action::BackupRead`].
    ReadBackup,
    /// Open the conflict dialog over the pending import.
    AskConflict,
    /// Import the backup, answering [`Action::Restored`].
    Restore(Backup, OnConflict),
    /// Tell the rest of the app the store changed.
    StoreChanged,
}

impl State {
    /// Applies `action` and returns what the client should do, in order.
    pub fn update(&mut self, action: Action) -> Vec<Effect> {
        match action {
            Action::Topic(topic) => {
                self.topic = Some(topic);
                Vec::new()
            }
            Action::ExportCsv => {
                self.notice = None;
                vec![Effect::ExportCsv]
            }
            Action::Exported(result) => {
                self.notice = Some(match result {
                    Ok((n, dir)) => Notice::done(DataRow::Export, exported_line(n, &dir)),
                    Err(e) => Notice::failed(DataRow::Export, format!("Couldn't export CSV: {e}")),
                });
                Vec::new()
            }
            Action::SaveBackup => {
                self.notice = None;
                vec![Effect::SaveBackup]
            }
            Action::BackupSaved(result) => {
                self.notice = Some(match result {
                    Ok(file) => {
                        Notice::done(DataRow::Backup, format!("Written to {}", short(&file)))
                    }
                    Err(e) => {
                        Notice::failed(DataRow::Backup, format!("Couldn't save the backup: {e}"))
                    }
                });
                Vec::new()
            }
            Action::Import => {
                self.notice = None;
                vec![Effect::ReadBackup]
            }
            // With no name in common it imports at once; otherwise it asks.
            Action::BackupRead(Ok(found)) => {
                let ask = !found.conflicts.is_empty();
                self.pending = Some(found);
                if ask {
                    vec![Effect::AskConflict]
                } else {
                    self.restore(OnConflict::Keep)
                }
            }
            Action::BackupRead(Err(e)) => {
                self.notice = Some(Notice::failed(
                    DataRow::Backup,
                    format!("Couldn't import: {e}"),
                ));
                Vec::new()
            }
            Action::Restore(on_conflict) => self.restore(on_conflict),
            Action::Restored(result) => self.restored(result),
        }
    }

    /// Takes the pending import into a restore; nothing when none waits.
    fn restore(&mut self, on_conflict: OnConflict) -> Vec<Effect> {
        let Some(import) = self.pending.take() else {
            return Vec::new();
        };
        self.restoring = Some(import.file);
        vec![Effect::Restore(import.backup, on_conflict)]
    }

    fn restored(&mut self, result: Result<Restored, String>) -> Vec<Effect> {
        let Some(file) = self.restoring.take() else {
            return Vec::new();
        };
        match result {
            Ok(done) => {
                self.notice = Some(Notice::done(DataRow::Backup, restored_line(done, &file)));
                vec![Effect::StoreChanged]
            }
            Err(e) => {
                self.notice = Some(Notice::failed(
                    DataRow::Backup,
                    format!("Couldn't import: {e}. Nothing was changed"),
                ));
                Vec::new()
            }
        }
    }

    /// The note under `row`, when the last file action was that row's.
    pub fn notice(&self, row: DataRow) -> Option<&Notice> {
        self.notice.as_ref().filter(|n| n.row == row)
    }

    /// The import waiting on the conflict dialog.
    pub fn pending(&self) -> Option<&PendingImport> {
        self.pending.as_ref()
    }

    /// The hint topic last asked for.
    pub fn topic(&self) -> Option<Topic> {
        self.topic
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::counter::backup;

    fn name(n: &str) -> CounterName {
        CounterName::new(n).unwrap()
    }

    fn pending(conflicts: &[&str]) -> PendingImport {
        PendingImport {
            backup: backup::parse(r#"{"format":"cairn-backup","version":1,"counters":[]}"#)
                .unwrap(),
            conflicts: conflicts.iter().map(|c| name(c)).collect(),
            file: PathBuf::from("/exports/cairn-backup.json"),
        }
    }

    fn note(state: &State, row: DataRow) -> Option<(&str, bool)> {
        state.notice(row).map(|n| (n.text.as_str(), n.failed))
    }

    #[test]
    fn a_failure_names_the_file_or_folder_not_the_full_path() {
        let docs = Path::new("/var/mobile/Containers/Data/Application/X/Documents");
        assert_eq!(no_backup(docs), "no backup in Documents");
        assert_eq!(
            file_error(&docs.join("count-pushups.csv"), &"permission denied"),
            "count-pushups.csv: permission denied"
        );
    }

    #[test]
    fn hours_past_noon_read_pm() {
        assert_eq!(
            [1, 11, 12, 13, 20, 23].map(rollover_label),
            ["1am", "11am", "12pm", "1pm", "8pm", "11pm"]
        );
    }

    #[test]
    fn the_labels_read_as_the_app_says_them() {
        assert_eq!(conflict_title(1), "1 counter is already here");
        assert_eq!(conflict_title(2), "2 counters are already here");
        assert_eq!(
            conflict_names(&[name("Pushups"), name("Pages")]),
            "Pushups, Pages"
        );
        assert_eq!(rollover_label(0), "Midnight");
        assert_eq!(rollover_label(4), "4am");
        assert_eq!(
            short(Path::new("/a/Cairn")),
            "Cairn",
            "the folder's own name"
        );
        assert_eq!(
            short(Path::new("/")),
            "/",
            "a path with no last part stays whole"
        );
    }

    #[test]
    fn an_import_note_counts_what_it_did_and_names_the_file() {
        let file = PathBuf::from("/x/b.json");
        let done = |added, replaced, kept| Restored {
            added,
            replaced,
            kept,
        };
        assert_eq!(
            restored_line(done(1, 0, 0), &file),
            "Imported 1 counter. Read from b.json"
        );
        assert_eq!(
            restored_line(done(2, 1, 0), &file),
            "Imported 3 counters, 1 replaced. Read from b.json"
        );
        assert_eq!(
            restored_line(done(2, 0, 4), &file),
            "Imported 2 counters, kept 4 of yours. Read from b.json"
        );
    }

    #[test]
    fn each_pick_sets_its_own_preference_and_nothing_else() {
        let before = Preferences::default();
        let cases = [
            (
                Pick::Mark(Logo::Scadoshi),
                Preferences {
                    logo: Logo::Scadoshi,
                    ..before
                },
            ),
            (
                Pick::Font(Font::IosevkaAile),
                Preferences {
                    font: Font::IosevkaAile,
                    ..before
                },
            ),
            (
                Pick::DayStarts(4),
                Preferences {
                    rollover_hour: 4,
                    ..before
                },
            ),
            (
                Pick::WeekStarts(Weekday::Sun),
                Preferences {
                    week_start: Weekday::Sun,
                    ..before
                },
            ),
            (
                Pick::Sort(CounterOrder::Name),
                Preferences {
                    counter_order: CounterOrder::Name,
                    ..before
                },
            ),
            (
                Pick::Animation(Celebration::Off),
                Preferences {
                    celebration: Celebration::Off,
                    ..before
                },
            ),
            (
                Pick::ConfirmMinus(true),
                Preferences {
                    confirm_minus: true,
                    ..before
                },
            ),
        ];
        for (pick, want) in cases {
            assert_eq!(picked(before, pick), want, "{pick:?}");
        }
    }

    #[test]
    fn a_rest_day_flips_and_leaves_the_others() {
        let sat = picked(Preferences::default(), Pick::RestDay(Weekday::Sat));
        let both = picked(sat, Pick::RestDay(Weekday::Sun));
        assert!(preferences::rest_mask_has(both.rest_days, Weekday::Sat));
        assert!(preferences::rest_mask_has(both.rest_days, Weekday::Sun));
        let back = picked(both, Pick::RestDay(Weekday::Sat));
        assert!(
            !preferences::rest_mask_has(back.rest_days, Weekday::Sat),
            "a second tap clears it"
        );
        assert!(preferences::rest_mask_has(back.rest_days, Weekday::Sun));
    }

    #[test]
    fn a_file_action_clears_the_last_note_as_it_starts() {
        let mut state = State::default();
        state.update(Action::Exported(Err("read-only".to_owned())));
        state.update(Action::Import);
        assert_eq!(
            note(&state, DataRow::Export),
            None,
            "Import, then Cancel, leaves no stale note"
        );
        state.update(Action::BackupSaved(Ok(PathBuf::from("/e/b.json"))));
        state.update(Action::ExportCsv);
        assert_eq!(note(&state, DataRow::Backup), None);
        state.update(Action::Exported(Ok((1, PathBuf::from("/e")))));
        state.update(Action::SaveBackup);
        assert_eq!(note(&state, DataRow::Export), None);
    }

    #[test]
    fn a_topic_is_held() {
        let mut state = State::default();
        assert!(state.update(Action::Topic(Topic::Font)).is_empty());
        assert_eq!(state.topic(), Some(Topic::Font));
    }

    #[test]
    fn a_csv_export_says_how_many_and_where_under_its_own_row() {
        let mut state = State::default();
        assert!(matches!(
            state.update(Action::ExportCsv)[..],
            [Effect::ExportCsv]
        ));
        assert!(
            state
                .update(Action::Exported(Ok((2, PathBuf::from("/exports")))))
                .is_empty(),
            "no toast: the note says it"
        );
        assert_eq!(
            note(&state, DataRow::Export),
            Some(("2 files written to exports", false))
        );
        assert_eq!(note(&state, DataRow::Backup), None, "only under its row");
        state.update(Action::Exported(Ok((1, PathBuf::from("/e")))));
        assert_eq!(
            note(&state, DataRow::Export),
            Some(("1 file written to e", false))
        );
        state.update(Action::Exported(Err("the folder is read-only".to_owned())));
        assert_eq!(
            note(&state, DataRow::Export),
            Some(("Couldn't export CSV: the folder is read-only", true))
        );
    }

    #[test]
    fn a_backup_says_where_it_went_and_moves_the_note_to_its_row() {
        let mut state = State::default();
        state.update(Action::Exported(Ok((1, PathBuf::from("/e")))));
        assert!(matches!(
            state.update(Action::SaveBackup)[..],
            [Effect::SaveBackup]
        ));
        assert!(
            state
                .update(Action::BackupSaved(Ok(PathBuf::from("/exports/b.json"))))
                .is_empty()
        );
        assert_eq!(
            note(&state, DataRow::Backup),
            Some(("Written to b.json", false))
        );
        assert_eq!(note(&state, DataRow::Export), None, "one note at a time");
        state.update(Action::BackupSaved(Err("no folder".to_owned())));
        assert_eq!(
            note(&state, DataRow::Backup),
            Some(("Couldn't save the backup: no folder", true))
        );
    }

    #[test]
    fn an_import_with_nothing_in_common_restores_at_once() {
        let mut state = State::default();
        assert!(matches!(
            state.update(Action::Import)[..],
            [Effect::ReadBackup]
        ));
        let effects = state.update(Action::BackupRead(Ok(pending(&[]))));
        assert!(
            matches!(&effects[..], [Effect::Restore(_, OnConflict::Keep)]),
            "{effects:?}"
        );
        assert!(state.pending().is_none(), "taken by the restore");
    }

    #[test]
    fn an_import_with_names_in_common_asks_first() {
        let mut state = State::default();
        let effects = state.update(Action::BackupRead(Ok(pending(&["Pushups"]))));
        assert!(matches!(&effects[..], [Effect::AskConflict]), "{effects:?}");
        assert_eq!(state.pending().map(|p| p.conflicts.len()), Some(1));
        let effects = state.update(Action::Restore(OnConflict::Replace));
        assert!(
            matches!(&effects[..], [Effect::Restore(_, OnConflict::Replace)]),
            "{effects:?}"
        );
        assert!(
            state.update(Action::Restore(OnConflict::Keep)).is_empty(),
            "nothing is pending"
        );
    }

    #[test]
    fn a_restore_tells_the_app_and_says_what_it_imported() {
        let mut state = State::default();
        state.update(Action::BackupRead(Ok(pending(&[]))));
        let done = Restored {
            added: 2,
            replaced: 0,
            kept: 0,
        };
        let effects = state.update(Action::Restored(Ok(done)));
        assert!(
            matches!(&effects[..], [Effect::StoreChanged]),
            "{effects:?}"
        );
        assert_eq!(
            note(&state, DataRow::Backup),
            Some(("Imported 2 counters. Read from cairn-backup.json", false))
        );
    }

    #[test]
    fn a_failed_restore_or_read_says_nothing_changed() {
        let mut state = State::default();
        state.update(Action::BackupRead(Ok(pending(&[]))));
        assert!(
            state
                .update(Action::Restored(Err("bad counter".to_owned())))
                .is_empty()
        );
        assert_eq!(
            note(&state, DataRow::Backup),
            Some(("Couldn't import: bad counter. Nothing was changed", true))
        );
        state.update(Action::BackupRead(Err("No backup in /exports".to_owned())));
        assert_eq!(
            note(&state, DataRow::Backup),
            Some(("Couldn't import: No backup in /exports", true))
        );
    }
}
