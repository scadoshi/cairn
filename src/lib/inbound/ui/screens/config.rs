//! Settings: every preference as a row in four groups, its label, its `?`
//! and then its control, all from the left. Short pickers sit in the row as
//! separate buttons, the current one lit; a set too long for the line drops
//! under the label. App icon opens its drawer. The Data rows'
//! results are a note under the row that made them.

use std::path::{Path, PathBuf};

use chrono::{Local, Weekday};
use dioxus::prelude::*;
use orangui::icons::{self, EditIcon};
use orangui::{
    ActionButton, AlertDialog, Button, ButtonVariant, DialogAction, HintBullet, HintBullets,
    HintDialog, HintKey, HintLine, IconButton, InfoButton, use_screen_hint,
};

use crate::domain::counter::backup::{self, Backup, OnConflict};
use crate::domain::counter::{CounterStore, csv};
use crate::domain::date_format::DateFormat;
use crate::domain::preferences::{
    self, AppIcon, Celebration, CounterOrder, Logo, Preferences, RingShape,
};
#[cfg(test)]
use crate::inbound::ui::components::celebration::CelebrationHost;
use crate::inbound::ui::components::choice::choices;
use crate::inbound::ui::components::counter_hints::TextHint;
use crate::inbound::ui::components::icon_drawer::{IconDrawer, IconHint};
use crate::inbound::ui::components::ring_preview::RingPreview;
use crate::inbound::ui::components::test_button::TestButton;
use crate::inbound::ui::{
    self, SaveError, SharedStore, bump_store_version, use_date_format, use_prefs, use_store,
};
use crate::outbound::{app_icon, paths};
use crate::screens::config::{
    Action, CONFLICT_BODY, DataRow, Effect, Notice, PendingImport, Pick, State, Topic,
    conflict_names, conflict_title, file_error, no_backup, picked, rollover_label,
};

/// The weekdays in the order the Rest days row lists them.
const WEEK: [Weekday; 7] = [
    Weekday::Mon,
    Weekday::Tue,
    Weekday::Wed,
    Weekday::Thu,
    Weekday::Fri,
    Weekday::Sat,
    Weekday::Sun,
];

/// A weekday's full English name.
fn weekday_name(day: Weekday) -> &'static str {
    match day {
        Weekday::Mon => "Monday",
        Weekday::Tue => "Tuesday",
        Weekday::Wed => "Wednesday",
        Weekday::Thu => "Thursday",
        Weekday::Fri => "Friday",
        Weekday::Sat => "Saturday",
        Weekday::Sun => "Sunday",
    }
}

/// The config screen.
#[component]
pub fn Config() -> Element {
    let store = use_store();
    let mut date_format = use_date_format();
    let mut prefs = use_prefs();
    let mut icon_open = use_signal(|| false);
    let icon = use_signal(app_icon::current);
    let mut hint_open = use_signal(|| false);
    let screen_hint_open = use_signal(|| false);
    use_screen_hint(screen_hint_open);
    let conflict_open = use_signal(|| false);
    let driver = Driver {
        state: use_signal(State::default),
        store: use_hook(|| CopyValue::new(store)),
        conflict_open,
    };
    let help = EventHandler::new(move |topic: Topic| {
        driver.dispatch(Action::Topic(topic));
        hint_open.set(true);
    });
    let (topic, conflicts, backup_note, export_note) = {
        let model = driver.state.read();
        (
            model.topic(),
            model.pending().map_or_default(|p| p.conflicts.clone()),
            model.notice(DataRow::Backup).cloned(),
            model.notice(DataRow::Export).cloned(),
        )
    };
    let p = prefs();
    // The prefs are read in a statement of their own, so no read guard is
    // alive when the write lands.
    let mut pick = move |which: Pick| {
        let next = picked(*prefs.peek(), which);
        prefs.set(next);
    };
    let icon_name = if p.app_icon == AppIcon::MatchesTheme {
        "Match theme".to_owned()
    } else {
        orangui::display_theme_name(&icon().name)
    };

    rsx! {
        div { class: "screen-content",
            div { class: "feed content-enter",
                SaveErrorLine {}
                Group { title: "Appearance",
                    Row { label: "App icon", topic: Topic::AppIcon, help,
                        control: rsx! { Value { text: icon_name, label: "Change app icon", onclick: move |()| icon_open.set(true) } },
                    }
                    Row { label: "Mark", topic: Topic::Mark, help,
                        control: choices("chs", Logo::ALL, |l| l == p.logo, |l| l.label().to_owned(), move |l| pick(Pick::Mark(l))),
                    }
                    Row { label: "Font", topic: Topic::Font, help,
                        control: rsx! { orangui::FontChoice { font: p.font, on_pick: move |f| pick(Pick::Font(f)) } },
                    }
                    Row { label: "Ring shape", topic: Topic::RingShape, help,
                        control: choices("chs", RingShape::ALL, |s| s == p.ring_shape, |s| s.label().to_owned(), move |s| pick(Pick::RingShape(s))),
                        under: rsx! { RingPreview { shape: p.ring_shape } },
                    }
                    Row { label: "Dates", topic: Topic::Dates, help,
                        control: choices("chs", DateFormat::ALL, |d| d == date_format(), |d| d.label().to_owned(), move |d| date_format.set(d)),
                    }
                }
                Group { title: "Calendar",
                    Row { label: "Day starts", topic: Topic::DayStarts, help,
                        control: choices("chs", Preferences::ROLLOVER_HOURS, |h| h == p.rollover_hour, rollover_label, move |h| pick(Pick::DayStarts(h))),
                    }
                    Row { label: "Week starts", topic: Topic::WeekStarts, help,
                        control: choices("chs", [Weekday::Mon, Weekday::Sun], |d| d == p.week_start, |d| weekday_name(d).to_owned(), move |d| pick(Pick::WeekStarts(d))),
                    }
                    Row { label: "Rest days", topic: Topic::RestDays, help,
                        control: choices("chs", WEEK, |d| preferences::rest_mask_has(p.rest_days, d), |d| weekday_name(d).get(..3).unwrap_or_default().to_owned(), move |d| pick(Pick::RestDay(d))),
                    }
                }
                Group { title: "Counters",
                    Row { label: "Sort", topic: Topic::SortCounters, help,
                        control: choices("chs", CounterOrder::ALL, |o| o == p.counter_order, |o| o.label().to_owned(), move |o| pick(Pick::Sort(o))),
                    }
                    Row { label: "Goal animation", topic: Topic::Celebration, help,
                        control: rsx! { TestButton { picked: p.celebration } },
                        under: choices("chs", Celebration::ALL, |c| c == p.celebration, |c| c.label().to_owned(), move |c| pick(Pick::Animation(c))),
                    }
                    Row { label: "Confirm minus", topic: Topic::ConfirmMinus, help,
                        control: choices("chs", [false, true], |on| on == p.confirm_minus, |on| if on { "On" } else { "Off" }.to_owned(), move |on| pick(Pick::ConfirmMinus(on))),
                    }
                }
                Group { title: "Data",
                    Row { label: "Backup", topic: Topic::Backup, help, note: backup_note,
                        control: rsx! {
                            Button { variant: ButtonVariant::Action, onclick: move |_| driver.dispatch(Action::SaveBackup), "Export" }
                            Button { variant: ButtonVariant::Action, onclick: move |_| driver.dispatch(Action::Import), "Import" }
                        },
                    }
                    Row { label: "Spreadsheet", topic: Topic::Export, help, note: export_note,
                        control: rsx! {
                            Button { variant: ButtonVariant::Action, onclick: move |_| driver.dispatch(Action::ExportCsv), "Export CSV" }
                        },
                    }
                }
            }
        }
        IconDrawer { open: icon_open, icon }
        ConfigHintDialog { open: hint_open, which: topic }
        AlertDialog {
            open: conflict_open,
            title: conflict_title(conflicts.len()),
            actions: vec![
                DialogAction::Dismiss("Cancel".into()),
                ActionButton::new("Keep mine")
                    .neutral()
                    .on_click(move || driver.dispatch(Action::Restore(OnConflict::Keep)))
                    .into(),
                DialogAction::Confirm {
                    label: "Replace".into(),
                    danger: true,
                    on_confirm: Callback::new(move |()| driver.dispatch(Action::Restore(OnConflict::Replace))),
                },
            ],
            p { {conflict_names(&conflicts)} }
            p { {CONFLICT_BODY} }
        }
        HintDialog { open: screen_hint_open, title: "Settings",
            HintLine { "Nothing here edits your counts" }
        }
    }
}

/// Why the last preference change didn't stick, at the top of Settings;
/// nothing once a save works.
#[component]
fn SaveErrorLine() -> Element {
    let Some(e) = use_context::<SaveError>().0() else {
        return rsx! {};
    };
    rsx! {
        p { class: "item form-error", "{e}" }
    }
}

/// A group of rows under its bold heading.
#[component]
fn Group(title: &'static str, children: Element) -> Element {
    rsx! {
        section { class: "item grp",
            h2 { "{title}" }
            div { class: "list", {children} }
        }
    }
}

/// One setting: its label, its `?` and then `control`, all from the left
/// (`control` wraps whole to a second line only when it does not fit beside
/// the label), `under` on a line of its own below, and `note` under that.
#[component]
fn Row(
    label: &'static str,
    topic: Topic,
    help: EventHandler<Topic>,
    control: Option<Element>,
    under: Option<Element>,
    note: Option<Notice>,
) -> Element {
    rsx! {
        div { class: "srow",
            div { class: "line",
                span { class: "lab", "{label}" }
                InfoButton { label: "About {label}", onclick: move |_| help.call(topic) }
                if let Some(control) = control {
                    span { class: "ctl", {control} }
                }
            }
            if let Some(under) = under {
                div { class: "under", {under} }
            }
            if let Some(note) = note {
                p { class: if note.failed { "note small err" } else { "note small muted" }, "{note.text}" }
            }
        }
    }
}

/// A value and the pencil that opens its drawer.
#[component]
fn Value(text: String, label: &'static str, onclick: EventHandler<()>) -> Element {
    rsx! {
        span { class: "val", "{text}" }
        IconButton { label, path: icons::PENCIL, onclick: move |_| onclick.call(()) }
    }
}

/// Performs what Settings' model asks: the files, the store's restore and
/// the conflict dialog.
#[derive(Clone, Copy)]
struct Driver {
    state: Signal<State>,
    store: CopyValue<SharedStore>,
    conflict_open: Signal<bool>,
}

impl Driver {
    /// Runs `action` and every action its effects answer with.
    fn dispatch(self, action: Action) {
        ui::dispatch(self.state, action, State::update, |e| self.perform(e));
    }

    /// Performs one effect, returning the answer when it has one.
    fn perform(self, effect: Effect) -> Option<Action> {
        let mut conflict_open = self.conflict_open;
        match effect {
            Effect::ExportCsv => Some(Action::Exported(export_csv(&**self.store.read()))),
            Effect::SaveBackup => Some(Action::BackupSaved(write_backup(&**self.store.read()))),
            Effect::ReadBackup => Some(Action::BackupRead(read_backup(&**self.store.read()))),
            Effect::AskConflict => {
                conflict_open.set(true);
                None
            }
            Effect::Restore(backup, on_conflict) => Some(Action::Restored(
                self.store
                    .read()
                    .restore(&backup, on_conflict)
                    .map_err(|e| e.to_string()),
            )),
            Effect::StoreChanged => {
                bump_store_version();
                None
            }
        }
    }
}

/// Writes one CSV per counter, day and count, into the export folder, and
/// returns how many and the folder, or says what failed.
fn export_csv(store: &(impl CounterStore + ?Sized)) -> Result<(usize, PathBuf), String> {
    let dir = paths::exports().map_err(|e| format!("export folder: {e}"))?;
    let written = write_csvs(store, &dir)?;
    Ok((written, dir))
}

/// Writes one CSV per counter into `dir`, each to its own file, and returns
/// how many.
fn write_csvs(store: &(impl CounterStore + ?Sized), dir: &Path) -> Result<usize, String> {
    let counters = store.list_counters().map_err(|e| e.to_string())?;
    let mut written = 0usize;
    let names = csv::file_names(counters.iter().map(|c| &c.name));
    for (c, name) in counters.iter().zip(names) {
        let entries = store.entries(c.id).map_err(|e| e.to_string())?;
        let path = dir.join(name);
        std::fs::write(&path, csv::render(&entries)).map_err(|e| file_error(&path, &e))?;
        written = written.saturating_add(1);
    }
    Ok(written)
}

/// Writes the full backup into the export folder and returns its path, or
/// says what failed.
fn write_backup(store: &(impl CounterStore + ?Sized)) -> Result<PathBuf, String> {
    let text = Backup::from_store(store)
        .map_err(|e| e.to_string())?
        .to_json()
        .map_err(|e| e.to_string())?;
    let dir = paths::exports().map_err(|e| format!("export folder: {e}"))?;
    let path = paths::backup_file(&dir, Local::now().date_naive());
    std::fs::write(&path, text).map_err(|e| file_error(&path, &e))?;
    Ok(path)
}

/// Finds the newest backup in the export folder, reads and checks it, and
/// lists the names it shares with the store. Writes nothing.
fn read_backup(store: &(impl CounterStore + ?Sized)) -> Result<PendingImport, String> {
    let dir = paths::exports().map_err(|e| format!("export folder: {e}"))?;
    let file = paths::latest_backup(&dir)
        .map_err(|e| file_error(&dir, &e))?
        .ok_or_else(|| no_backup(&dir))?;
    let text = std::fs::read_to_string(&file).map_err(|e| file_error(&file, &e))?;
    let backup = backup::parse(&text).map_err(|e| e.to_string())?;
    let existing = store.list_counters().map_err(|e| e.to_string())?;
    let conflicts = backup.conflicts(&existing);
    Ok(PendingImport {
        backup,
        conflicts,
        file,
    })
}

/// One dialog for the whole screen, its content picked by `which`.
#[component]
fn ConfigHintDialog(open: Signal<bool>, which: Option<Topic>) -> Element {
    let Some(which) = which else {
        return rsx! {};
    };
    match which {
        Topic::AppIcon => rsx! { IconHint { open } },
        Topic::Mark => {
            rsx! { TextHint { open, title: "Mark", lines: &["Which letter sits at the top of the home screen"] } }
        }
        Topic::Font => {
            rsx! { TextHint { open, title: "Font", lines: &["The mark keeps its own, since it is drawn from that font's blocks"] } }
        }
        Topic::RingShape => {
            rsx! { TextHint { open, title: "Ring shape", lines: &["The outline of each counter's goal rings on Home and on its own screen, and of the marks beside their figures"] } }
        }
        Topic::Celebration => rsx! {
            HintDialog { open, title: "Goal animation",
                HintLine { "What plays when a counter finishes its day, clears the whole day, or passes another tenth of its year" }
                HintLine { "A counter can pick its own from its " HintKey { EditIcon {} } " drawer" }
            }
        },
        Topic::Dates => {
            rsx! { TextHint { open, title: "Dates", lines: &[], keys: &[("MM/DD/YY", "month first"), ("DD/MM/YY", "day first")] } }
        }
        Topic::DayStarts => {
            rsx! { TextHint { open, title: "Day starts", lines: &["When a new day begins. Taps after midnight but before this hour count for the day before", "Changing it re-sorts past taps. Totals don't move"] } }
        }
        Topic::WeekStarts => {
            rsx! { TextHint { open, title: "Week starts", lines: &["Which day opens the week: this week's chart, weekly totals, and the week number"], keys: &[("Monday", "is ISO"), ("Sunday", "is the US calendar")] } }
        }
        Topic::RestDays => {
            rsx! { TextHint { open, title: "Rest days", lines: &["Days you don't train. They don't count against consistency, and a streak steps over them", "Logging on one still counts"] } }
        }
        Topic::SortCounters => {
            rsx! { TextHint { open, title: "Sort", lines: &[], keys: &[("Created", "oldest first"), ("Name", "A to Z"), ("Most active", "this year's total"), ("Lifetime", "all-time total")] } }
        }
        Topic::ConfirmMinus => {
            rsx! { TextHint { open, title: "Confirm minus", lines: &["Every minus button asks first", "Minus only touches today and never goes below zero"] } }
        }
        Topic::Backup => rsx! {
            HintDialog { open, title: "Backup",
                HintLine { HintKey { "Export" } " saves every counter, its settings and every tap in one file" }
                HintLine { HintKey { "Import" } " reads the newest backup there. If a counter's name is already here, it asks to keep yours or replace it" }
                HintBullets {
                    HintBullet { "iPhone: Files app, On My iPhone, Cairn" }
                    HintBullet { "Desktop: Downloads" }
                    HintBullet { "One file a day; the same day overwrites" }
                }
            }
        },
        Topic::Export => rsx! {
            HintDialog { open, title: "Spreadsheet",
                HintLine { HintKey { "Export CSV" } " writes one file per counter: day and count" }
                HintBullets {
                    HintBullet { "iPhone: Files app, On My iPhone, Cairn" }
                    HintBullet { "Desktop: Downloads" }
                    HintBullet { "Same names overwrite" }
                }
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::counter::{CounterName, Step};
    use crate::outbound::sqlite::SqliteStore;

    fn render(app: fn() -> Element) -> String {
        let mut dom = VirtualDom::new(app);
        dom.rebuild_in_place();
        dioxus_ssr::render(&dom)
    }

    #[test]
    fn a_short_picker_sits_on_the_row_and_lights_the_current_value() {
        let html = render(|| {
            rsx! {
                Row { label: "Mark", topic: Topic::Mark, help: |_| {},
                    control: choices("chs", Logo::ALL, |l| l == Logo::Scadoshi, |l| l.label().to_owned(), |_| {}),
                }
            }
        });
        let line = html.find(r#"class="line""#).unwrap();
        let ctl = html.find(r#"class="ctl""#).unwrap();
        assert!(line < ctl && !html.contains("under"), "{html}");
        assert_eq!(html.matches(r#"class="chip"#).count(), 2, "{html}");
        assert!(html.contains(r#"aria-pressed="true">S<"#), "{html}");
        assert!(html.contains(r#"aria-label="About Mark""#), "{html}");
    }

    #[test]
    fn a_second_control_sits_under_and_a_note_says_what_failed() {
        let html = render(|| {
            rsx! {
                Row { label: "Export", topic: Topic::Export, help: |_| {},
                    under: choices("chs", [1u8, 2, 3], |n| n == 2, |n| n.to_string(), |_| {}),
                    note: Notice { row: DataRow::Export, text: "Couldn't export CSV: read-only".to_owned(), failed: true },
                }
            }
        });
        let under = html.find(r#"class="under""#).unwrap();
        let note = html.find(r#"class="note small err""#).unwrap();
        assert!(under < note && !html.contains(r#"class="ctl""#), "{html}");
        assert!(html.contains("export CSV: read-only"), "{html}");
    }

    #[test]
    fn test_is_off_while_the_animation_is_off() {
        fn app(picked: Celebration) -> Element {
            use_context_provider(|| CelebrationHost(Signal::new(Vec::new())));
            rsx! { TestButton { picked } }
        }
        let render_with = |picked: Celebration| {
            let mut dom = VirtualDom::new_with_props(
                |picked: Celebration| rsx! { orangui::ToastStack { Probe { picked } } },
                picked,
            );
            dom.rebuild_in_place();
            dioxus_ssr::render(&dom)
        };
        #[component]
        fn Probe(picked: Celebration) -> Element {
            app(picked)
        }
        assert!(
            render_with(Celebration::Off).contains("disabled"),
            "Off has nothing to play"
        );
        assert!(!render_with(Celebration::Confetti).contains("disabled"));
    }

    #[test]
    fn a_failed_save_shows_its_reason_and_a_good_one_shows_nothing() {
        let html = render(|| {
            provide_context(SaveError(Signal::new(Some(
                "Couldn't save your settings: disk full".to_owned(),
            ))));
            rsx! { SaveErrorLine {} }
        });
        assert!(
            html.contains(r#"class="item form-error""#) && html.contains("disk full"),
            "{html}"
        );
        let html = render(|| {
            provide_context(SaveError(Signal::new(None)));
            rsx! { SaveErrorLine {} }
        });
        assert!(html.is_empty(), "{html}");
    }

    #[test]
    fn rest_days_read_as_three_letters() {
        let short: Vec<&str> = WEEK
            .iter()
            .map(|d| weekday_name(*d).get(..3).unwrap())
            .collect();
        assert_eq!(short, ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]);
    }

    #[test]
    fn every_counter_exports_to_its_own_file() {
        let store = SqliteStore::in_memory().unwrap();
        let day = chrono::NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
        for (name, count) in [
            ("Push-ups", 1),
            ("Push ups", 2),
            ("\u{1f4aa}", 3),
            ("\u{1f3c3}", 4),
            ("Counter", 5),
        ] {
            let name = CounterName::new(name).unwrap();
            let c = store
                .create_counter(&name, None, Step::default(), None, None, day)
                .unwrap();
            store
                .adjust(c.id, day.and_hms_opt(9, 0, 0).unwrap(), day, count)
                .unwrap();
        }
        let dir = std::env::temp_dir().join(format!("cairn-export-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let written = write_csvs(&store, &dir).unwrap();
        let mut files: Vec<(String, String)> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|f| f.unwrap().path())
            .map(|p| {
                (
                    p.file_name().unwrap().to_string_lossy().into_owned(),
                    std::fs::read_to_string(&p).unwrap(),
                )
            })
            .collect();
        files.sort();
        std::fs::remove_dir_all(&dir).unwrap();

        assert_eq!(written, files.len(), "the note counts the files there");
        let mut counts: Vec<&str> = files
            .iter()
            .map(|(_, text)| text.trim_end().rsplit(',').next().unwrap())
            .collect();
        counts.sort_unstable();
        assert_eq!(counts, ["1", "2", "3", "4", "5"], "{files:?}");
        assert!(
            files.iter().all(|(name, _)| name != "count-.csv"),
            "{files:?}"
        );
    }
}
