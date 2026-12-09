//! Settings: every preference as a row in four groups, its label and `?` on
//! the left and its control on the right. Short pickers sit in the row as
//! separate buttons, the current one lit; a set too long for the line drops
//! under the label. Theme and App icon open their drawers. The Data rows'
//! results are a note under the row that made them.

use std::collections::VecDeque;
use std::path::PathBuf;

use chrono::{Local, Weekday};
use dioxus::prelude::*;
use dioxus_primitives::toast::{ToastOptions, use_toast};
use orangui::icons::{self, DockIcon, EditIcon};
use orangui::{
    AlertDialog, DialogAction, HintBullet, HintBullets, HintDialog, HintKey, HintLine, ThemeConfig,
    use_screen_hint,
};

use crate::domain::counter::backup::{self, Backup, OnConflict};
use crate::domain::counter::{CounterStore, csv};
use crate::domain::date_format::DateFormat;
use crate::domain::preferences::{
    self, AppIcon, Celebration, CounterOrder, Font, Logo, Preferences,
};
use crate::inbound::ui::components::celebration::{self, CelebrationHost};
use crate::inbound::ui::components::choice::Opt;
use crate::inbound::ui::components::help::Help;
use crate::inbound::ui::components::icon_drawer::{IconDrawer, IconHint};
use crate::inbound::ui::components::theme_drawer::{ThemeDrawerOpen, ThemeHint};
use crate::inbound::ui::{
    SaveError, SharedStore, TOAST_NORMAL, bump_store_version, use_date_format, use_prefs, use_store,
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

/// The CSS family a typeface option draws its own name in.
fn family(font: Font) -> &'static str {
    match font {
        Font::JetBrainsMono => "\"JetBrains Mono\", monospace",
        Font::IosevkaAile => "\"Iosevka Aile\", sans-serif",
    }
}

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
    let theme = use_context::<Signal<ThemeConfig>>();
    let store = use_store();
    let mut theme_open = use_context::<ThemeDrawerOpen>().0;
    let mut date_format = use_date_format();
    let mut prefs = use_prefs();
    let save_error = use_context::<SaveError>().0;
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
                if let Some(e) = save_error() {
                    p { class: "item form-error", "{e}" }
                }
                Group { title: "Appearance",
                    Row { label: "Theme", topic: Topic::Theme, help,
                        control: rsx! { Value { text: orangui::display_theme_name(&theme().name), label: "Change theme", onclick: move |()| theme_open.set(true) } },
                    }
                    Row { label: "App icon", topic: Topic::AppIcon, help,
                        control: rsx! { Value { text: icon_name, label: "Change app icon", onclick: move |()| icon_open.set(true) } },
                    }
                    Row { label: "Mark", topic: Topic::Mark, help,
                        control: choices(Logo::ALL, |l| l == p.logo, |l| l.label().to_owned(), move |l| pick(Pick::Mark(l))),
                    }
                    Row { label: "Font", topic: Topic::Font, help,
                        under: choices_in(Font::ALL, |f| f == p.font, |f| f.label().to_owned(), |f| Some(family(f)), move |f| pick(Pick::Font(f))),
                    }
                    Row { label: "Dates", topic: Topic::Dates, help,
                        control: choices(DateFormat::ALL, |d| d == date_format(), |d| d.label().to_owned(), move |d| date_format.set(d)),
                    }
                }
                Group { title: "When to count",
                    Row { label: "Day starts", topic: Topic::DayStarts, help,
                        under: choices(Preferences::ROLLOVER_HOURS, |h| h == p.rollover_hour, rollover_label, move |h| pick(Pick::DayStarts(h))),
                    }
                    Row { label: "Week starts", topic: Topic::WeekStarts, help,
                        control: choices([Weekday::Mon, Weekday::Sun], |d| d == p.week_start, |d| weekday_name(d).to_owned(), move |d| pick(Pick::WeekStarts(d))),
                    }
                    Row { label: "Rest days", topic: Topic::RestDays, help,
                        under: choices(WEEK, |d| preferences::rest_mask_has(p.rest_days, d), |d| weekday_name(d).get(..3).unwrap_or_default().to_owned(), move |d| pick(Pick::RestDay(d))),
                    }
                }
                Group { title: "Counter behavior",
                    Row { label: "Sort counters", topic: Topic::SortCounters, help,
                        under: choices(CounterOrder::ALL, |o| o == p.counter_order, |o| o.label().to_owned(), move |o| pick(Pick::Sort(o))),
                    }
                    Row { label: "Goal animation", topic: Topic::Celebration, help,
                        control: rsx! { TestButton { picked: p.celebration } },
                        under: choices(Celebration::ALL, |c| c == p.celebration, |c| c.label().to_owned(), move |c| pick(Pick::Animation(c))),
                    }
                    Row { label: "Confirm minus", topic: Topic::ConfirmMinus, help,
                        control: choices([false, true], |on| on == p.confirm_minus, |on| if on { "On" } else { "Off" }.to_owned(), move |on| pick(Pick::ConfirmMinus(on))),
                    }
                }
                Group { title: "Data",
                    Row { label: "Backup", topic: Topic::Backup, help, note: backup_note,
                        control: rsx! {
                            button { class: "act fill sq", r#type: "button", onclick: move |_| driver.dispatch(Action::SaveBackup), "Export" }
                            button { class: "act fill sq", r#type: "button", onclick: move |_| driver.dispatch(Action::Import), "Import" }
                        },
                    }
                    Row { label: "Export", topic: Topic::Export, help, note: export_note,
                        control: rsx! {
                            button { class: "act fill sq", r#type: "button", onclick: move |_| driver.dispatch(Action::ExportCsv), "CSV" }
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
                DialogAction::Confirm {
                    label: "Keep mine".into(),
                    danger: false,
                    on_confirm: Callback::new(move |()| driver.dispatch(Action::Restore(OnConflict::Keep))),
                },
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
            HintLine { "Settings only. Nothing here edits your counts" }
            HintLine { "Tap any row's " HintKey { color: "--palette-6", "?" } " to learn what it does" }
        }
    }
}

/// One option button per value in `all`, lit where `on` holds, each calling
/// `set` with its value.
fn choices<T: Copy + 'static>(
    all: impl IntoIterator<Item = T>,
    on: impl Fn(T) -> bool,
    label: impl Fn(T) -> String,
    set: impl FnMut(T) + Clone + 'static,
) -> Element {
    choices_in(all, on, label, |_| None, set)
}

/// [`choices`] with each label drawn in the CSS font family `font` gives it.
fn choices_in<T: Copy + 'static>(
    all: impl IntoIterator<Item = T>,
    on: impl Fn(T) -> bool,
    label: impl Fn(T) -> String,
    font: impl Fn(T) -> Option<&'static str>,
    set: impl FnMut(T) + Clone + 'static,
) -> Element {
    rsx! {
        span { class: "chs",
            for v in all {
                Opt {
                    label: label(v),
                    on: on(v),
                    font: font(v),
                    onclick: {
                        let mut set = set.clone();
                        move |()| set(v)
                    },
                }
            }
        }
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

/// One setting: its label and `?` on the left, `control` on the right,
/// `under` on a line of its own below, and `note` under that.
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
                Help { about: label, onclick: move |()| help.call(topic) }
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
        button {
            class: "pencil fill sq",
            r#type: "button",
            aria_label: label,
            onclick: move |_| onclick.call(()),
            EditIcon {}
        }
    }
}

/// Plays `picked` as a goal would, saying and all, so a pick can be seen
/// before a goal is met. Random steps through its rotation on each tap.
#[component]
fn TestButton(picked: Celebration) -> Element {
    let toast = use_toast();
    let host = use_context::<CelebrationHost>();
    rsx! {
        button {
            class: "act test fill sq",
            r#type: "button",
            disabled: picked == Celebration::Off,
            onclick: move |_| {
                if let Some(line) = celebration::celebrate(host, picked) {
                    toast.success(line, ToastOptions::default().duration(TOAST_NORMAL));
                }
            },
            DockIcon { path: icons::PLAY }
            span { "Test" }
        }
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
        let mut state = self.state;
        let mut queue = VecDeque::from([action]);
        while let Some(action) = queue.pop_front() {
            let effects = state.write().update(action);
            for effect in effects {
                if let Some(answer) = self.perform(effect) {
                    queue.push_back(answer);
                }
            }
        }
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
    let counters = store.list_counters().map_err(|e| e.to_string())?;
    let dir = paths::exports().map_err(|e| format!("export folder: {e}"))?;
    let mut written = 0usize;
    for c in counters {
        let entries = store.entries(c.id).map_err(|e| e.to_string())?;
        let path = dir.join(format!("count-{}.csv", c.name.slug()));
        std::fs::write(&path, csv::render(&entries)).map_err(|e| file_error(&path, &e))?;
        written = written.saturating_add(1);
    }
    Ok((written, dir))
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
        Topic::Theme => rsx! { ThemeHint { open } },
        Topic::AppIcon => rsx! { IconHint { open } },
        Topic::Mark => rsx! {
            HintDialog { open, title: "Mark",
                HintLine { "Which letter sits at the top of the home screen" }
                HintLine { "It changes nothing but the drawing" }
            }
        },
        Topic::Font => rsx! {
            HintDialog { open, title: "Font",
                HintLine { "The typeface every word is set in" }
                HintLine { "The mark keeps its own, since it is drawn from that font's blocks" }
            }
        },
        Topic::Celebration => rsx! {
            HintDialog { open, title: "Goal animation",
                HintLine { "What plays when a counter finishes its day, clears the whole day, or passes another tenth of its year" }
                HintLine { "A counter can pick its own from its " HintKey { EditIcon {} } " drawer" }
                HintLine { HintKey { DockIcon { path: icons::PLAY } } " plays the one picked" }
            }
        },
        Topic::Dates => rsx! {
            HintDialog { open, title: "Dates",
                HintLine { "How every date is written" }
                HintBullets {
                    HintBullet { HintKey { "MM/DD/YY" } " month first" }
                    HintBullet { HintKey { "DD/MM/YY" } " day first" }
                }
            }
        },
        Topic::DayStarts => rsx! {
            HintDialog { open, title: "Day starts",
                HintLine { "When a new day begins. Taps after midnight but before this hour count for the day before" }
                HintLine { "Changing it re-sorts past taps. Totals don't move" }
            }
        },
        Topic::WeekStarts => rsx! {
            HintDialog { open, title: "Week starts",
                HintLine { "Which day opens the week: this week's chart, weekly totals, and the week number" }
                HintBullets {
                    HintBullet { HintKey { "Monday" } " is ISO" }
                    HintBullet { HintKey { "Sunday" } " is the US calendar" }
                }
            }
        },
        Topic::RestDays => rsx! {
            HintDialog { open, title: "Rest days",
                HintLine { "Days you don't train. They don't count against consistency, and a streak steps over them" }
                HintLine { "Logging on one still counts" }
            }
        },
        Topic::SortCounters => rsx! {
            HintDialog { open, title: "Sort counters",
                HintBullets {
                    HintBullet { HintKey { "Created" } " oldest first" }
                    HintBullet { HintKey { "Name" } " A to Z" }
                    HintBullet { HintKey { "Most active" } " this year's total" }
                    HintBullet { HintKey { "Lifetime" } " all-time total" }
                }
            }
        },
        Topic::ConfirmMinus => rsx! {
            HintDialog { open, title: "Confirm minus",
                HintLine { "Every minus button asks first. Worth it when the step is big" }
                HintLine { "Minus only touches today and never goes below zero" }
            }
        },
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
            HintDialog { open, title: "Export",
                HintLine { HintKey { "CSV" } " writes one file per counter: day and count" }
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
                    control: choices(Logo::ALL, |l| l == Logo::Scadoshi, |l| l.label().to_owned(), |_| {}),
                }
            }
        });
        let line = html.find(r#"class="line""#).unwrap();
        let ctl = html.find(r#"class="ctl""#).unwrap();
        assert!(line < ctl && !html.contains("under"), "{html}");
        assert_eq!(html.matches("opt fill sq").count(), 2, "{html}");
        assert!(html.contains(r#"aria-pressed="true">S<"#), "{html}");
        assert!(html.contains(r#"aria-label="About Mark""#), "{html}");
    }

    #[test]
    fn a_long_picker_drops_under_and_a_note_says_what_failed() {
        let html = render(|| {
            rsx! {
                Row { label: "Export", topic: Topic::Export, help: |_| {},
                    under: choices([1u8, 2, 3], |n| n == 2, |n| n.to_string(), |_| {}),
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
    fn each_typeface_option_names_a_family_and_rest_days_read_as_three_letters() {
        assert!(family(Font::JetBrainsMono).starts_with("\"JetBrains Mono\""));
        assert!(family(Font::IosevkaAile).starts_with("\"Iosevka Aile\""));
        let short: Vec<&str> = WEEK
            .iter()
            .map(|d| weekday_name(*d).get(..3).unwrap())
            .collect();
        assert_eq!(short, ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]);
    }
}
