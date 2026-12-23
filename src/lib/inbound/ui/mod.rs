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
const ENTRANCE_JS: Asset = asset!("/assets/entrance.js");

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

/// Root component. The binary opens the store and provides it through launch
/// context, so this crate never decides where the database lives.
#[component]
pub fn App() -> Element {
    let store = use_store();
    let saved = store.theme().ok().flatten();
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
    let saved_prefs = store.preferences().unwrap_or_default();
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
    // entries from the events so history follows the new day boundary.
    let prefs_store = Arc::clone(&store);
    let mut last_rollover = use_signal(move || saved_prefs.rollover_hour);
    let mut save_error = use_context_provider(|| SaveError(Signal::new(None))).0;
    use_effect(move || {
        let current = prefs();
        let mut failed = prefs_store
            .set_preferences(&current)
            .err()
            .map(|e| format!("Couldn't save your settings: {e}"));
        if current.rollover_hour != last_rollover() {
            last_rollover.set(current.rollover_hour);
            if let Err(e) = prefs_store.rebuild_entries(&current) {
                failed = Some(format!(
                    "Couldn't re-sort past taps to the new day start: {e}"
                ));
            }
        }
        save_error.set(failed);
    });
    let saved_format = store.date_format().unwrap_or_default();
    let date_format = use_signal(move || saved_format);
    use_context_provider(|| date_format);
    let format_store = Arc::clone(&store);
    use_effect(move || {
        let _ = format_store.set_date_format(date_format());
    });
    let overlays = orangui::use_overlay_back_stack();
    use_context_provider(|| overlays);
    let dialogs = use_dialog_host();
    use_context_provider(|| dialogs);
    orangui::use_screen_hint_slot();
    components::navigation::screen_menu::use_screen_menu_slot();
    let celebrations = components::celebration::CelebrationHost(use_signal(Vec::new));
    use_context_provider(|| celebrations);

    // Persist every theme change. Runs once at mount too, which is harmless:
    // it writes back whatever was just loaded.
    let persist_store = Arc::clone(&store);
    use_effect(move || {
        let cfg = theme.read().clone();
        let _ = persist_store.set_theme(&cfg);
    });
    // Whatever sets the theme (Config's live preview, its Save or Back), the
    // app wipes over to it; the shell draws this one, not `theme`.
    let follow = orangui::use_theme_follow(theme, ".theme-root");
    use_context_provider(|| follow);

    rsx! {
        // user-scalable=no kills the double-tap zoom. This is an app, not a
        // page: pinch and double-tap zoom just leave the layout stranded
        // off-center with no way back.
        document::Meta {
            name: "viewport",
            content: "width=device-width, initial-scale=1, maximum-scale=1, user-scalable=no, viewport-fit=cover",
        }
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
        // Slides the header away as the content scrolls down and back on a scroll up.
        document::Script { {orangui::HEADER_HIDE_JS} }
        // Lifts the action docks over the keyboard.
        document::Script { {orangui::KEYBOARD_INSET_JS} }
        // Drives the edge fades on sideways scrollers where CSS scroll
        // timelines are missing (the WKWebView), as the kit animates them elsewhere.
        document::Script { {orangui::SCROLL_FADE_JS} }
        // Keeps the counter form's caret through its hints.
        document::Script { {components::counter_form::KEEP_FIELD_JS} }
        // One Escape closes an open hint alone, and one tap moves it to another ?.
        document::Script { {components::counter_hints::HINT_LAYER_JS} }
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

/// The element that carries the shown theme's class. The class sits here as
/// well as on the screen, so the toast container, which mounts above the
/// router, resolves the same palette instead of falling through to unset
/// variables. Reading the theme here, not in [`App`], keeps a theme change
/// from re-rendering the root and its head elements.
#[component]
fn ThemeRoot(children: Element) -> Element {
    let follow = use_context::<orangui::ThemeFollow>();
    let class = follow.shown.read().css_class();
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
    let theme = use_context::<orangui::ThemeFollow>().shown;
    let css_class = theme.read().css_class();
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
        div { class: "screen {css_class}",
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
    use super::*;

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
