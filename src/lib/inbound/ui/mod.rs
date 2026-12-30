//! The Dioxus app: theme signal, shared CSS, router.

pub mod components;
pub mod lifecycle;
pub mod rebuild;
pub mod router;
pub mod screens;

use std::collections::VecDeque;
use std::sync::Arc;
use std::time::{Duration, Instant};

use chrono::{Local, NaiveDate, NaiveDateTime};
use dioxus::prelude::*;
use dioxus_primitives::toast::{ToastOptions, ToastType, Toasts};
use orangui::{
    APP_CSS, COMPONENTS_CSS, DialogHostView, LiveToasts, MORE_MENU_CSS, THEMES_CSS, TOAST_CSS,
    ToastStack, use_dialog_host,
};
use router::Route;

use crate::domain::counter::{self, Counter, CounterId, DayCount, Store};
use crate::domain::date_format::DateFormat;
use crate::domain::preferences::{CounterOrder, Preferences, RingShape};
use crate::screens::home;
use crate::screens::tally::{Runs, Tally};
use crate::screens::toast::{Toast, ToastKind};

/// The crate version, which is the release version on the stores.
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

const MAIN_CSS: Asset = asset!("/assets/main.css");
/// Keeps the page hidden until it stands where it will stay. A function to
/// call with the font family and whether to wait for a status bar's room.
const LAUNCH_JS: &str = include_str!("../../../../assets/launch.js");
const ENTRANCE_JS: Asset = asset!("/assets/entrance.js");
/// Keeps focus and screen readers out of a shut drawer that stays painted.
const SHUT_DRAWERS_JS: Asset = asset!("/assets/shut-drawers.js");

/// The store as the UI holds it: one shared handle behind both ports.
pub type SharedStore = Arc<dyn Store + Send + Sync>;

/// The store from context. Provided once by [`App`].
pub fn use_store() -> SharedStore {
    use_context::<SharedStore>()
}

/// The date format preference, provided by [`App`].
pub fn use_date_format() -> Signal<DateFormat> {
    use_context::<Signal<DateFormat>>()
}

/// Why the last change to the preferences didn't stick, shown at the top of
/// Settings; `None` once a save works. Provided by [`App`].
#[derive(Debug, Clone, Copy)]
pub struct SaveError(pub Signal<Option<String>>);

/// The preferences, provided by [`App`].
pub fn use_prefs() -> Signal<Preferences> {
    use_context::<Signal<Preferences>>()
}

/// The day it is now: local time, shifted by the rollover hour, so a tap at
/// 00:30 after a late session still lands on the day before. Read at the UI
/// edge so the domain never touches the clock.
pub fn today(prefs: &Preferences) -> NaiveDate {
    prefs.day_of(Local::now().naive_local())
}

/// The day the app shows, kept by [`App`]: it moves at the rollover hour,
/// when the rollover hour changes and on each return to the foreground.
#[derive(Clone, Copy, Debug)]
pub struct Today(pub Signal<NaiveDate>);

/// The day the app shows, for a render: reading it subscribes the caller,
/// so the screen redraws when the day turns. Not a hook, so it is safe
/// after an early return.
pub fn shown_day() -> NaiveDate {
    try_consume_context::<Today>().map_or_else(|| today(&Preferences::default()), |t| (t.0)())
}

/// Keeps [`Today`] on the day it is: at each rollover, when the rollover
/// hour moves and when the app comes back to the foreground.
fn use_day_keeper(prefs: Signal<Preferences>) -> Today {
    let mut day = use_signal(|| today(&prefs.peek()));
    let mut catch_up = move || {
        let now = today(&prefs.peek());
        if now != *day.peek() {
            day.set(now);
        }
    };
    use_effect(move || {
        let _ = prefs.read();
        catch_up();
    });
    orangui::use_on_resume(catch_up);
    use_future(move || async move {
        loop {
            let now = Local::now().naive_local();
            let until = prefs.peek().next_day_start(now).signed_duration_since(now);
            // The clock this sleeps on stops while the device sleeps; a
            // return to the foreground catches the day up instead.
            let wait = until
                .to_std()
                .unwrap_or(DAY_CHECK)
                .clamp(Duration::from_secs(1), DAY_CHECK);
            tokio::time::sleep(wait).await;
            catch_up();
        }
    });
    Today(day)
}

/// The longest the day keeper sleeps between looks at the clock.
const DAY_CHECK: Duration = Duration::from_mins(15);

/// The current local wall-clock time, for recording a tap.
pub fn now() -> NaiveDateTime {
    Local::now().naive_local()
}

/// Re-exported so call sites keep importing it from `inbound::ui`.
pub use crate::screens::text::sentence_case;

/// Bumped after any write so screens that read the store outside their own
/// state (the shell's title, the home list) re-render. Provided by [`App`].
#[derive(Clone, Copy)]
pub struct StoreVersion(pub Signal<u32>);

impl std::fmt::Debug for StoreVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("StoreVersion").finish_non_exhaustive()
    }
}

/// How long a toast stays up, about 10s for every kind, shared with zwipe so
/// a toast does not linger longer in one app than the other. Re-exported at
/// this path so call sites keep importing from `inbound::ui`.
pub use orangui::TOAST_LIFE;

/// Shows a toast a screen model asked for, with its kind and duration.
pub fn raise(toasts: Toasts, toast: &Toast) {
    let options = ToastOptions::default().duration(toast.duration());
    let text = toast.text().to_owned();
    match toast.kind() {
        ToastKind::Info => toasts.info(text, options),
        ToastKind::Success => toasts.success(text, options),
        ToastKind::Error => toasts.error(text, options),
    }
}

/// Each counter's running change while its live toast is up or would still be, by toast key.
/// Provided by [`App`].
#[derive(Clone, Copy)]
pub struct TallyRun(Signal<Runs>);

impl TallyRun {
    /// No runs yet. Made inside a component, as its signal needs the runtime.
    pub fn new() -> Self {
        Self(Signal::new(Runs::default()))
    }
}

impl Default for TallyRun {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Debug for TallyRun {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("TallyRun").finish_non_exhaustive()
    }
}

/// The key every celebration's toast shows under. One slot for all of them: a newer celebration
/// takes the place of the one showing, so celebrations give way and never fill the stack and push
/// a counter's count toast out of it.
const CELEBRATION_KEY: &str = "celebration";

/// The library's type for a toast of `kind`.
fn toast_type(kind: ToastKind) -> ToastType {
    match kind {
        ToastKind::Info => ToastType::Info,
        ToastKind::Success => ToastType::Success,
        ToastKind::Error => ToastType::Error,
    }
}

/// Shows a celebration's toast in the celebrations' one slot, replacing any celebration showing.
pub fn celebrate(toasts: Toasts, toast: &Toast) {
    let Some(live) = try_consume_context::<LiveToasts>() else {
        raise(toasts, toast);
        return;
    };
    live.show(
        toasts,
        CELEBRATION_KEY,
        toast.text().to_owned(),
        toast_type(toast.kind()),
        ToastOptions::default().duration(toast.duration()),
    );
}

/// Notes a tap at once, in its counter's live toast: a tap while that toast is up adds to the
/// change it shows, its number crossfading, and keeps it up for another full stay. The run lasts
/// that stay even when the toast leaves early, pushed out of a full stack, so the next tap brings
/// it back with the whole change.
pub fn note(toasts: Toasts, tally: Tally) {
    let (Some(TallyRun(mut run)), Some(live)) = (
        try_consume_context::<TallyRun>(),
        try_consume_context::<LiveToasts>(),
    ) else {
        raise(toasts, &tally.toast());
        return;
    };
    let key = tally.key();
    let stay = tally.toast().duration();
    let shown = run
        .write()
        .tap(tally, live.is_showing(&key), Instant::now(), stay);
    let toast = shown.toast();
    live.show(
        toasts,
        &key,
        toast.text().to_owned(),
        toast_type(toast.kind()),
        ToastOptions::default().duration(toast.duration()),
    );
}

/// Whether every counter that has a goal has met it for `day`.
///
/// Read back from the store rather than from what is on screen, because it
/// is asked right after a tap has been written and before anything has
/// reloaded. False when nothing has a goal: there is no day to finish.
pub fn all_goals_met(store: &SharedStore, day: NaiveDate, prefs: &Preferences) -> bool {
    let Ok(counters) = store.list_counters() else {
        return false;
    };
    let loaded: Vec<(Counter, Vec<DayCount>)> = counters
        .into_iter()
        .map(|c| {
            let entries = store.entries(c.id).unwrap_or_default();
            (c, entries)
        })
        .collect();
    let across = counter::stats::across_counters_since(
        &loaded
            .iter()
            .map(|(c, entries)| {
                let days = counter::stats::CounterDays {
                    goal: c.goal,
                    entries,
                };
                (days, c.created_on)
            })
            .collect::<Vec<_>>(),
        day,
        prefs,
    );
    across.with_goals > 0 && across.goals_met == across.with_goals
}

/// `counters` in the preferred order, the one Home's list and the menu
/// share. Activity orders need each counter's figures, so they read the
/// store; created order is free.
pub fn ordered(
    counters: &[Counter],
    store: &SharedStore,
    order: CounterOrder,
    day: NaiveDate,
) -> Vec<Counter> {
    let mut list = counters.to_vec();
    match order {
        CounterOrder::Created => {}
        CounterOrder::Name => list.sort_by_key(|c| c.name.as_str().to_lowercase()),
        CounterOrder::MostActive | CounterOrder::Lifetime => {
            list.sort_by_key(|c| {
                let entries = store.entries(c.id).unwrap_or_default();
                std::cmp::Reverse(home::activity(order, c, &entries, day))
            });
        }
    }
    list
}

/// Marks the store as changed.
///
/// `consume_context`, not `use_context`: every caller is an event handler
/// rather than a component body, and a hook there is what `dx check` flags.
pub fn bump_store_version() {
    let mut v = consume_context::<StoreVersion>().0;
    v.with_mut(|n| *n = n.wrapping_add(1));
}

/// Runs `action` through the screen model in `state`, then each effect it
/// returns through `perform`, in order, feeding every answer back in until
/// none are left.
pub(crate) fn dispatch<S: 'static, A, E>(
    mut state: Signal<S>,
    action: A,
    update: fn(&mut S, A) -> Vec<E>,
    perform: impl Fn(E) -> Option<A>,
) {
    let mut queue = VecDeque::from([action]);
    while let Some(action) = queue.pop_front() {
        let effects = update(&mut state.write(), action);
        queue.extend(effects.into_iter().filter_map(&perform));
    }
}

/// Calls `save` with `value` as the app opens and on every change. When the saved value couldn't
/// be read, the first call is skipped, so the defaults never replace it unasked.
fn use_saved<T: Clone + 'static>(
    value: Signal<T>,
    read_failed: bool,
    mut save: impl FnMut(T) + 'static,
) {
    let mut skip = use_hook(|| CopyValue::new(read_failed));
    use_effect(move || {
        // Read even when the call is skipped, so the effect follows the value.
        let current = value();
        if !skip.replace(false) {
            save(current);
        }
    });
}

/// Root component. The binary opens the store and provides it through launch
/// context, so this crate never decides where the database lives.
#[component]
pub fn App() -> Element {
    let store = use_store();
    let read = store.theme();
    let theme_unread = read.is_err();
    let saved = read.ok().flatten();
    let theme = use_signal(move || saved.unwrap_or_default());
    use_context_provider(|| theme);
    // An icon a retired theme drew switches to its replacement, once a launch.
    use_hook(|| {
        let _ = crate::outbound::app_icon::replace_retired();
    });
    // Links open in the in-app browser instead of leaving for Safari.
    orangui::use_in_app_links();
    // The main menu's open state, above the router so it carries across
    // screens.
    use_context_provider(|| components::navigation::menu::MenuOpen(Signal::new(false)));
    use_context_provider(|| StoreVersion(Signal::new(0)));
    // Above the router, so a run of taps still adds up after the screen it
    // came from has gone.
    use_context_provider(TallyRun::new);
    // Made once, above the router, so the menu and Settings share it.
    let theme_drawer_open = components::theme_drawer::use_theme_drawer_open();
    // The kit's page keys on a keyboard: `t` opens the Themes drawer, `g` `g` and Shift+G go to
    // the top and bottom of the screen.
    let no_steps = use_signal(|| false);
    orangui::use_page_keys(
        orangui::PageKeys {
            themes: true,
            shortcuts: None,
            blocked_by: &[],
            scroller: Some(".screen-content"),
        },
        no_steps.into(),
    );
    let read = store.preferences();
    let prefs_unread = read.is_err();
    let saved_prefs = read.unwrap_or_default();
    let prefs = use_signal(move || saved_prefs);
    use_context_provider(|| prefs);
    // A page iOS killed comes back in a rebuilt window. It needs a real
    // window, so a test that mounts the app goes without it.
    #[cfg(not(test))]
    orangui::use_page_kill_recovery(
        "Cairn",
        components::navigation::back_handler::webview,
        rebuild::use_rebuild(),
    );
    // The app's lifecycle, before anything that reacts to a return.
    lifecycle::use_lifecycle_root();
    let day = use_day_keeper(prefs);
    use_context_provider(|| day);
    // Persist every change; when the rollover hour moves, rebuild the daily
    // entries from the events so history follows the new day boundary. A
    // rebuild that fails is tried again on the next change, and the hour the
    // entries still follow is the one saved.
    let prefs_store = Arc::clone(&store);
    let mut last_rollover = use_signal(move || saved_prefs.rollover_hour);
    let mut save_error = use_context_provider(|| SaveError(Signal::new(None))).0;
    use_saved(prefs, prefs_unread, move |current| {
        let mut to_save = current;
        let mut re_sort_failed = None;
        if current.rollover_hour != *last_rollover.peek() {
            match prefs_store.rebuild_entries(&current) {
                Ok(()) => last_rollover.set(current.rollover_hour),
                Err(e) => {
                    to_save.rollover_hour = *last_rollover.peek();
                    re_sort_failed = Some(format!(
                        "Couldn't re-sort past taps to the new day start: {e}"
                    ));
                }
            }
        }
        let unsaved = prefs_store
            .set_preferences(&to_save)
            .err()
            .map(|e| format!("Couldn't save your settings: {e}"));
        save_error.set(re_sort_failed.or(unsaved));
    });
    let read = store.date_format();
    let format_unread = read.is_err();
    let saved_format = read.unwrap_or_default();
    let date_format = use_signal(move || saved_format);
    use_context_provider(|| date_format);
    let format_store = Arc::clone(&store);
    use_saved(date_format, format_unread, move |format| {
        let _ = format_store.set_date_format(format);
    });
    let overlays = orangui::use_overlay_back_stack();
    use_context_provider(|| overlays);
    let dialogs = use_dialog_host();
    use_context_provider(|| dialogs);
    orangui::use_screen_hint_slot();
    components::navigation::screen_menu::use_screen_menu_slot();
    let celebrations = components::celebration::CelebrationHost(use_signal(Vec::new));
    use_context_provider(|| celebrations);

    // Persist every theme change. Runs once at mount too, unless the read
    // failed, which is harmless: it writes back whatever was just loaded.
    let persist_store = Arc::clone(&store);
    use_saved(theme, theme_unread, move |cfg| {
        let _ = persist_store.set_theme(&cfg);
    });
    // Whatever sets the theme, a change the reader made eases over the app.
    orangui::use_theme_ease(".theme-root");

    rsx! {
        document::Meta { name: "darkreader-lock" }
        // Both faces ship in the kit's bundle, @font-face and all.
        orangui::FontFaces {}
        // Order matters: themes -> components -> the more options menu ->
        // the shared app sheet -> cairn's, so later rules override earlier ones at equal specificity.
        document::Style { {THEMES_CSS} }
        document::Style { {COMPONENTS_CSS} }
        document::Style { {MORE_MENU_CSS} }
        document::Style { {APP_CSS} }
        document::Stylesheet { href: MAIN_CSS }
        document::Style { {TOAST_CSS} }
        // Reveals cards and rolls their figures from inside the page, where it
        // keeps running while the page scrolls.
        document::Script { src: ENTRANCE_JS, defer: true }
        document::Script { src: SHUT_DRAWERS_JS, defer: true }
        // Slides the header away as the content scrolls down and back on a scroll up.
        document::Script { {orangui::HEADER_HIDE_JS} }
        // Lifts the action docks over the keyboard.
        document::Script { {orangui::KEYBOARD_INSET_JS} }
        // Drives the edge fades on sideways scrollers where CSS scroll
        // timelines are missing (the WKWebView), as the kit animates them elsewhere.
        document::Script { {orangui::SCROLL_FADE_JS} }
        // Keeps the counter form's caret through its hints.
        document::Script { {components::counter_form::KEEP_FIELD_JS} }
        // Holds #main back until its typeface and the status bar's room are in too.
        document::Script {
            {format!("{LAUNCH_JS}({:?}, {});", saved_prefs.font.family(), cfg!(target_os = "ios"))}
        }
        // Last of the head elements: shows #main, which the launch config
        // hides, once every stylesheet above is in.
        orangui::BootReveal {}
        ThemeRoot {
            ToastStack {
                Router::<Route> {}
                // Dialogs draw here, beside the router, so no screen's scroll
                // container can trap their fixed overlay.
                DialogHostView {}
                // The Themes drawer, beside the dialogs for the same reason:
                // the folded menu would clip it.
                components::theme_drawer::ThemeDrawer { open: theme_drawer_open }
                // Same reason as the dialogs: a fixed overlay inside a
                // screen is clipped by the card or the scroll column.
                components::celebration::CelebrationHostView {}
            }
        }
    }
}

/// The element that carries the theme's class, above the router, so the
/// screens, the toasts and the dialogs all wear the one palette. Reading the
/// theme here, not in [`App`], keeps a theme change from re-rendering the root
/// and its head elements.
#[component]
fn ThemeRoot(children: Element) -> Element {
    let class = use_context::<Signal<orangui::ThemeConfig>>()
        .read()
        .css_class();
    let prefs = use_prefs()();
    let font = prefs.font.class();
    // The progress bars take their ends from the ring shape.
    let bars = match prefs.ring_shape {
        RingShape::Squircle => "bars-squircle",
        RingShape::Circle => "bars-circle",
        RingShape::Square => "bars-square",
    };
    rsx! {
        div { class: "theme-root {class} {font} {bars}", {children} }
    }
}

/// The app shell, laid out like zwiper's: the header naming the screen, with
/// the menu behind its hamburger, over whatever the screen renders.
#[component]
pub fn Shell() -> Element {
    let route = use_route::<Route>();
    let nav = use_navigator();
    let store = use_store();
    // Read so a rename re-renders the title.
    let _ = use_context::<StoreVersion>().0.read();

    // The counter screen is named after its counter, so the title needs a
    // lookup. The rest are static.
    let title = match &route {
        Route::Home {} => "Cairn".to_string(),
        Route::Config {} => "Settings".to_string(),
        Route::CounterScreen { id } => store
            .fetch_counter(CounterId(*id))
            .ok()
            .flatten()
            .map_or_else(|| "Counter".to_string(), |c| c.name.to_string()),
    };

    // Only screens that registered one get a "?", so the title stands alone
    // rather than offering a dialog with nothing in it.
    let hint = use_context::<orangui::ScreenHint>();
    let more = use_context::<components::navigation::screen_menu::ScreenMenu>();

    // Every screen below Home shows the back arrow: the previous screen, or
    // Home when the app opened here.
    let back = (route != Route::Home {}).then(|| {
        Callback::new(move |()| {
            if nav.can_go_back() {
                nav.go_back();
            } else {
                nav.push(Route::Home {});
            }
        })
    });

    rsx! {
        div { class: "screen",
            components::navigation::screen_header::ScreenHeader {
                title,
                hint: hint.opener(),
                more: more.items(),
                back,
            }
            Outlet::<Route> {}
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::rc::Rc;

    use dioxus::history::{History, MemoryHistory};
    use rusqlite::Connection;

    use super::*;
    use crate::domain::counter::{CounterName, Step};
    use crate::outbound::sqlite::SqliteStore;

    /// A database on disk, so a test can damage it behind the store's back.
    struct Disk {
        dir: PathBuf,
        store: SharedStore,
        raw: Connection,
    }

    impl Disk {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("cairn-ui-{name}"));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            let path = dir.join("cairn.db");
            let store: SharedStore = Arc::new(SqliteStore::open(&path).unwrap());
            let raw = Connection::open(&path).unwrap();
            Self { dir, store, raw }
        }

        /// Makes every saved setting fail to read. Writes still work.
        fn garble_settings(&self) {
            self.raw
                .execute("UPDATE settings SET value = CAST(value AS BLOB)", [])
                .unwrap();
        }

        /// The keys of the settings nothing has written since they were garbled.
        fn untouched(&self) -> Vec<String> {
            self.raw
                .prepare("SELECT key FROM settings WHERE typeof(value) = 'blob' ORDER BY key")
                .unwrap()
                .query_map([], |r| r.get(0))
                .unwrap()
                .collect::<Result<_, _>>()
                .unwrap()
        }

        /// Every saved setting's key and value, in key order.
        fn saved(&self) -> Vec<(String, String)> {
            self.raw
                .prepare("SELECT key, value FROM settings ORDER BY key")
                .unwrap()
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
                .unwrap()
                .collect::<Result<_, _>>()
                .unwrap()
        }

        /// The app on Home, settled.
        fn open_app(&self) -> VirtualDom {
            let history: Rc<dyn History> = Rc::new(MemoryHistory::with_initial_path("/"));
            let mut dom = VirtualDom::new(App)
                .with_root_context(Arc::clone(&self.store))
                .with_root_context(history);
            dom.rebuild_in_place();
            settle(&mut dom);
            dom
        }

        fn add_counter(&self, name: &str) -> CounterId {
            let name = CounterName::new(name).unwrap();
            let step = Step::new(1).unwrap();
            self.store
                .create_counter(&name, None, step, None, None, day(1))
                .unwrap()
                .id
        }
    }

    impl Drop for Disk {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    fn day(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 3, day).unwrap()
    }

    /// Renders until the effects a render queued have run and drawn.
    fn settle(dom: &mut VirtualDom) {
        for _ in 0..4 {
            dom.render_immediate_to_vec();
        }
    }

    /// Changes a setting the app holds, as the Settings screen does.
    fn change<T: 'static>(dom: &mut VirtualDom, edit: impl FnOnce(&mut T)) {
        dom.in_scope(ScopeId::APP, || {
            edit(&mut *consume_context::<Signal<T>>().write());
        });
        settle(dom);
    }

    fn save_error(dom: &VirtualDom) -> Option<String> {
        dom.in_scope(ScopeId::APP, || {
            consume_context::<SaveError>().0.peek().clone()
        })
    }

    #[tokio::test]
    async fn settings_that_fail_to_read_are_kept_until_the_reader_changes_one() {
        let disk = Disk::new("unread-settings");
        disk.store.set_preferences(&Preferences::default()).unwrap();
        disk.store.set_date_format(DateFormat::default()).unwrap();
        disk.store
            .set_theme(&orangui::ThemeConfig::default())
            .unwrap();
        disk.garble_settings();
        assert!(disk.store.preferences().is_err());
        assert!(disk.store.date_format().is_err());
        assert!(disk.store.theme().is_err());

        let mut dom = disk.open_app();
        assert_eq!(disk.untouched(), ["date_format", "prefs", "theme"]);

        change(&mut dom, |p: &mut Preferences| p.confirm_minus = true);
        assert_eq!(disk.untouched(), ["date_format", "theme"]);
        assert!(disk.store.preferences().unwrap().confirm_minus);
        change(&mut dom, |_: &mut DateFormat| {});
        assert_eq!(disk.untouched(), ["theme"]);
        change(&mut dom, |_: &mut orangui::ThemeConfig| {});
        assert_eq!(disk.untouched(), Vec::<String>::new());
    }

    #[tokio::test]
    async fn damaged_settings_are_kept_until_the_reader_changes_one() {
        let disk = Disk::new("damaged-settings");
        let damaged = [
            ("date_format", "ymd"),
            ("prefs", r#"{"week_start":"Someday"}"#),
            ("theme", "{"),
        ]
        .map(|(key, value)| (key.to_owned(), value.to_owned()));
        for (key, value) in &damaged {
            disk.raw
                .execute("INSERT INTO settings VALUES (?1, ?2)", [key, value])
                .unwrap();
        }
        let kept = || -> Vec<String> {
            let saved = disk.saved();
            let same = saved.into_iter().filter(|pair| damaged.contains(pair));
            same.map(|(key, _)| key).collect()
        };

        let mut dom = disk.open_app();
        assert_eq!(kept(), ["date_format", "prefs", "theme"]);
        change(&mut dom, |p: &mut Preferences| p.confirm_minus = true);
        assert_eq!(kept(), ["date_format", "theme"]);
        assert!(disk.store.preferences().unwrap().confirm_minus);
        change(&mut dom, |f: &mut DateFormat| *f = DateFormat::DayMonthYear);
        assert_eq!(kept(), ["theme"]);
        change(&mut dom, |t: &mut orangui::ThemeConfig| t.is_dark = false);
        assert_eq!(kept(), Vec::<String>::new());
    }

    #[tokio::test]
    async fn a_failed_re_sort_says_so_until_a_later_save_does_it() {
        let disk = Disk::new("failed-re-sort");
        let id = disk.add_counter("Pushups");
        let late = day(2).and_hms_opt(2, 0, 0).unwrap();
        disk.store.adjust(id, late, day(2), 1).unwrap();
        disk.raw
            .execute("INSERT INTO events VALUES (?1, 'nope', 1)", [id.0])
            .unwrap();
        let days = || -> Vec<NaiveDate> {
            let entries = disk.store.entries(id).unwrap();
            entries.iter().map(|e| e.day).collect()
        };

        let mut dom = disk.open_app();
        assert_eq!(save_error(&dom), None);
        change(&mut dom, |p: &mut Preferences| p.rollover_hour = 4);
        let said = save_error(&dom).expect("the failure is said");
        assert!(said.starts_with("Couldn't re-sort past taps"), "{said}");
        assert_eq!(days(), [day(2)]);
        change(&mut dom, |p: &mut Preferences| p.confirm_minus = true);
        assert_eq!(save_error(&dom), Some(said), "it failed again");

        disk.raw
            .execute("DELETE FROM events WHERE at = 'nope'", [])
            .unwrap();
        change(&mut dom, |p: &mut Preferences| p.confirm_minus = false);
        assert_eq!(save_error(&dom), None);
        assert_eq!(days(), [day(1)], "a 2 AM tap belongs to the day before");
    }

    #[tokio::test]
    async fn a_failed_re_sort_is_not_taken_as_done_at_the_next_open() {
        let disk = Disk::new("failed-re-sort-reopened");
        let id = disk.add_counter("Pushups");
        let late = day(2).and_hms_opt(2, 0, 0).unwrap();
        disk.store.adjust(id, late, day(2), 1).unwrap();
        disk.raw
            .execute("INSERT INTO events VALUES (?1, 'nope', 1)", [id.0])
            .unwrap();
        let old = Preferences::default().rollover_hour;
        assert_ne!(old, 4);

        let mut dom = disk.open_app();
        change(&mut dom, |p: &mut Preferences| {
            p.rollover_hour = 4;
            p.confirm_minus = true;
        });
        let saved = disk.store.preferences().unwrap();
        assert_eq!(saved.rollover_hour, old, "the hour the taps are sorted by");
        assert!(saved.confirm_minus, "the other settings are saved");
        drop(dom);

        disk.raw
            .execute("DELETE FROM events WHERE at = 'nope'", [])
            .unwrap();
        let mut dom = disk.open_app();
        change(&mut dom, |p: &mut Preferences| p.rollover_hour = 4);
        assert_eq!(save_error(&dom), None);
        assert_eq!(disk.store.preferences().unwrap().rollover_hour, 4);
        let entries = disk.store.entries(id).unwrap();
        let days: Vec<NaiveDate> = entries.iter().map(|e| e.day).collect();
        assert_eq!(days, [day(1)], "a 2 AM tap belongs to the day before");
    }

    #[tokio::test]
    async fn a_first_read_that_fails_says_why_and_not_no_counters() {
        for (table, broken) in [
            ("days", "UPDATE entries SET day = 'nope'"),
            ("list", "UPDATE counters SET created_on = 'nope'"),
        ] {
            let disk = Disk::new(&format!("unread-{table}"));
            let id = disk.add_counter("Pushups");
            let noon = day(2).and_hms_opt(12, 0, 0).unwrap();
            disk.store.adjust(id, noon, day(2), 1).unwrap();
            disk.raw.execute(broken, []).unwrap();

            let html = dioxus_ssr::render(&disk.open_app());
            assert!(html.contains("form-error"), "{table}: {html}");
            assert!(!html.contains("No counters yet"), "{table}: {html}");
            assert!(!html.contains("Create new counter"), "{table}: {html}");
        }
    }

    #[tokio::test]
    async fn a_counter_whose_days_fail_to_read_leaves_the_others_on_home() {
        let disk = Disk::new("one-unread");
        for (name, noon) in [("Zither scales", 12), ("Quince jars", 13)] {
            let id = disk.add_counter(name);
            let at = day(2).and_hms_opt(noon, 0, 0).unwrap();
            disk.store.adjust(id, at, day(2), 1).unwrap();
        }
        disk.raw
            .execute(
                "UPDATE entries SET day = 'nope' WHERE counter_id =
                 (SELECT id FROM counters WHERE name = 'Zither scales')",
                [],
            )
            .unwrap();

        let html = dioxus_ssr::render(&disk.open_app());
        // The menu names every counter, so only Home's own headings count.
        assert!(html.contains("<h2>Quince jars</h2>"), "{html}");
        assert!(!html.contains("<h2>Zither scales</h2>"), "{html}");
        assert!(html.contains("form-error"), "{html}");
    }

    #[test]
    fn sentence_case_uppercases_only_the_first_letter() {
        assert_eq!(
            sentence_case("counter name cannot be empty"),
            "Counter name cannot be empty"
        );
        assert_eq!(
            sentence_case("Goal must be at least 1"),
            "Goal must be at least 1"
        );
        assert_eq!(sentence_case(""), "");
    }
}
