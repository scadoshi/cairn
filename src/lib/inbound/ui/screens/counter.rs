//! One counter as a feed: the lifetime figure, the rings and today's step
//! buttons, then a section each for every day, this year, trends, bests and,
//! from the second year on, the years. Edit is the dock's pencil; Delete sits
//! in the header's dots menu beside the counter's name.

use dioxus::prelude::*;
use dioxus::router::Navigator;
use dioxus_primitives::toast::{Toasts, use_toast};
use orangui::icons::{self, DockIcon, EditIcon};
use orangui::{
    ActionDock, Button, ButtonVariant, DockAction, HintBullet, HintBullets, HintDialog, HintKey,
    MORE_DOTS, MoreMenuItem, use_screen_hint,
};

use crate::domain::counter::{self, CounterId, StoreError};
use crate::inbound::ui::components::celebration::{self, CelebrationHost};
use crate::inbound::ui::components::confirm_dialog::ConfirmDialog;
use crate::inbound::ui::components::counter_charts::{BestsSection, TrendsSection};
use crate::inbound::ui::components::counter_form::EditDrawer;
use crate::inbound::ui::components::counter_hints::{CounterHint, CounterHintDialog, SectionHints};
use crate::inbound::ui::components::counter_sections::{
    ByYearSection, DaysSection, FeedSection, TopSection, YearSection,
};
use crate::inbound::ui::components::navigation::screen_menu::use_screen_menu;
use crate::inbound::ui::components::skeleton::CounterScreenSkeleton;
use crate::inbound::ui::components::stat_rows::NothingLogged;
use crate::inbound::ui::router::Route;
use crate::inbound::ui::{self, SharedStore, use_prefs, use_store};
use crate::screens::counter::{Action, Effect, Loaded, State, Trend};
use crate::screens::tap::Outcome;

/// Deleting a counter takes its whole history, so the confirm waits this
/// long after the dialog opens.
const DELETE_WAIT_SECS: u8 = 3;

/// The delete confirm's body, naming the logged days only when there are
/// some.
fn delete_body(days: usize) -> String {
    if days == 0 {
        "This removes the counter. There is no undo.".to_owned()
    } else {
        format!("This removes the counter and all {days} of its logged days. There is no undo.")
    }
}

/// Performs what the counter screen's model asks: the store's reads and
/// writes, the toasts and celebrations, and the way back to Home.
#[derive(Clone, Copy)]
struct Driver {
    id: CounterId,
    state: Signal<State>,
    store: CopyValue<SharedStore>,
    nav: Navigator,
    toasts: Toasts,
    host: CelebrationHost,
}

impl Driver {
    /// Runs `action` and every action its effects answer with.
    fn dispatch(self, action: Action) {
        ui::dispatch(self.state, action, State::update, |e| self.perform(e));
    }

    /// Performs one effect, returning the store's answer when it has one.
    fn perform(self, effect: Effect) -> Option<Action> {
        let text = |e: StoreError| e.to_string();
        match effect {
            Effect::LoadCounter => Some(Action::Loaded(Loaded {
                counter: self.store.read().fetch_counter(self.id).map_err(text),
                entries: self.store.read().entries(self.id).map_err(text),
                events: self.store.read().events(self.id).map_err(text),
            })),
            Effect::Adjust { day, delta } => {
                let written = self.store.read().adjust(self.id, ui::now(), day, delta);
                if written.is_ok() {
                    let tally = self.state.peek().tally(delta);
                    if let Some(tally) = tally {
                        ui::note(self.toasts, tally);
                    }
                }
                Some(Action::Adjusted(written.map(|_| ()).map_err(text)))
            }
            Effect::AskAllMet { day, prefs } => Some(Action::AllMet(ui::all_goals_met(
                &self.store.read(),
                day,
                &prefs,
            ))),
            Effect::Toast(toast) => {
                ui::raise(self.toasts, &toast);
                None
            }
            Effect::Celebrate { how, saying } => {
                if let Some(toast) =
                    celebration::play(self.host, Outcome::Celebrate { how, saying })
                {
                    ui::celebrate(self.toasts, &toast);
                }
                None
            }
            Effect::DeleteCounter => Some(Action::Deleted(
                self.store.read().delete_counter(self.id).map_err(text),
            )),
            Effect::StoreChanged => {
                ui::bump_store_version();
                None
            }
            Effect::GoHome => {
                // Back must not reach the deleted counter, so nothing goes on top of it.
                if self.nav.can_go_back() {
                    self.nav.go_back();
                } else {
                    self.nav.replace(Route::Home {});
                }
                None
            }
        }
    }
}

/// One counter's detail screen.
#[component]
pub fn CounterScreen(id: i64) -> Element {
    let store = use_store();
    let id = CounterId(id);
    let hints = use_context_provider(|| SectionHints {
        which: Signal::new(None),
        open: Signal::new(false),
    });
    let driver = Driver {
        id,
        state: use_signal(State::default),
        store: use_hook(|| CopyValue::new(store)),
        nav: use_navigator(),
        toasts: use_toast(),
        host: use_context::<CelebrationHost>(),
    };

    // Through a callback, which always holds the latest render's driver:
    // the menu moves between counters by re-rendering this screen with a
    // new `id`, not by mounting a new one.
    let dispatch = use_callback(move |action: Action| driver.dispatch(action));
    // Opens on the mount and again on each new `id`.
    use_effect(use_reactive((&id,), move |_| dispatch.call(Action::Open)));
    // Back from the background, the screen reads the store again.
    orangui::use_on_resume(move || dispatch.call(Action::Load));

    let tap_prefs = use_prefs();
    let adjust = use_callback(move |delta: i64| {
        let prefs = *tap_prefs.peek();
        dispatch.call(Action::Tap {
            delta,
            day: ui::today(&prefs),
            prefs,
        });
    });

    // Every hook runs before the early returns below, so their order holds
    // across loading, missing and loaded renders; the screen's ? shows from
    // the first frame.
    let mut confirm_delete = use_signal(|| false);
    let mut rename_open = use_signal(|| false);
    let hint_open = use_signal(|| false);
    use_screen_hint(hint_open);
    let ask_delete = use_callback(move |()| confirm_delete.set(true));

    // Read once, the guard dropped before drawing.
    let (loading, counter, entries, events, notice, unread, trend) = {
        let model = driver.state.read();
        (
            model.is_loading(),
            model.counter().cloned(),
            model.entries().to_vec(),
            model.events().to_vec(),
            model.notice().map(str::to_owned),
            model.unread().map(str::to_owned),
            model.trend(),
        )
    };
    #[cfg(test)]
    tests::SHOWN.with(|shown| shown.set(counter.as_ref().map(|c| c.id)));
    #[cfg(test)]
    tests::SEND.with(|send| send.set(Some(dispatch)));
    // Delete waits in the header's dots from the first frame; a missing
    // counter has nothing to delete, so its header has no dots. One whose
    // days can't be read has none either, since the confirm counts them.
    let missing = !loading && counter.is_none();
    let more = if missing || unread.is_some() {
        Vec::new()
    } else {
        vec![MoreMenuItem::danger("Delete counter", ask_delete)]
    };
    use_screen_menu(&more);

    if loading {
        return rsx! {
            div { class: "screen-content", CounterScreenSkeleton {} }
        };
    }
    let screen_hint = rsx! {
        HintDialog { open: hint_open, title: "One counter",
            HintBullets {
                HintBullet { "Subtracting stops at zero" }
                HintBullet { HintKey { EditIcon {} } " at the bottom right edits the counter" }
                HintBullet { HintKey { DockIcon { path: MORE_DOTS } } " beside the name deletes the counter and its whole history" }
            }
        }
    };
    if let Some(e) = unread {
        return rsx! {
            div { class: "screen-content",
                div { class: "feed content-enter",
                    section { class: "item empty-home",
                        p { class: "form-error", "{e}" }
                        div { class: "empty-line",
                            Button {
                                variant: ButtonVariant::Action,
                                onclick: move |_| dispatch.call(Action::Load),
                                "Retry"
                            }
                        }
                    }
                }
            }
            {screen_hint}
        };
    }
    let Some(c) = counter else {
        return rsx! {
            div { class: "screen-content",
                p { class: "item muted", "Counter not found" }
            }
        };
    };
    let now = ui::shown_day();
    let prefs = tap_prefs();
    let summary = counter::stats::summarize_since(&entries, c.goal, c.created_on, now, &prefs);

    rsx! {
        div { class: "screen-content",
            div { class: "feed content-enter",
                if let Some(n) = notice {
                    p { class: "item muted", "{n}" }
                }
                TopSection {
                    counter: c.clone(),
                    entries: entries.clone(),
                    summary: summary.clone(),
                    on_tap: adjust,
                }
                DaysSection { entries: entries.clone(), summary: summary.clone() }
                YearSection { summary: summary.clone() }
                if summary.has_logged() {
                    TrendsSection {
                        entries: entries.clone(),
                        events,
                        trend,
                        on_pick: move |t: Trend| dispatch.call(Action::PickTrend(t)),
                    }
                } else {
                    FeedSection { title: "Trends", hint: CounterHint::Trends, NothingLogged {} }
                }
                BestsSection { entries: entries.clone(), summary: summary.clone() }
                ByYearSection { summary }
            }
        }
        // Edit as the action dock's pencil, pinned bottom right.
        ActionDock {
            DockAction { label: "Edit", icon: icons::PENCIL, onclick: move |()| rename_open.set(true) }
        }
        CounterHintDialog { open: hints.open, which: (hints.which)() }
        {screen_hint}
        EditDrawer { open: rename_open, counter: c.clone(), on_saved: move |()| dispatch.call(Action::Load) }
        ConfirmDialog {
            open: confirm_delete,
            title: format!("Delete {}?", c.name),
            body: delete_body(entries.len()),
            confirm_label: "Delete",
            on_confirm: move |()| dispatch.call(Action::Delete),
            wait_secs: DELETE_WAIT_SECS,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;
    use std::sync::Arc;

    use chrono::NaiveDate;
    use dioxus::history::{History, MemoryHistory};

    use super::*;
    use crate::domain::counter::{CounterName, CounterStore, Goal, Step};
    use crate::inbound::ui::App;
    use crate::outbound::sqlite::SqliteStore;

    thread_local! {
        /// The counter the screen last drew.
        pub(super) static SHOWN: Cell<Option<CounterId>> = const { Cell::new(None) };
        /// The last drawn screen's way in for an action, since a delete's confirm waits.
        pub(super) static SEND: Cell<Option<Callback<Action>>> = const { Cell::new(None) };
    }

    /// Renders until the effects a render queued have run and drawn.
    fn settle(dom: &mut VirtualDom) {
        for _ in 0..4 {
            dom.render_immediate_to_vec();
        }
    }

    /// The app at `path` over `store`, settled and drawn as HTML.
    fn draw_at(store: &SharedStore, path: &str) -> String {
        let history: Rc<dyn History> = Rc::new(MemoryHistory::with_initial_path(path));
        let mut dom = VirtualDom::new(App)
            .with_root_context(Arc::clone(store))
            .with_root_context(history);
        dom.rebuild_in_place();
        settle(&mut dom);
        dioxus_ssr::render(&dom)
    }

    /// The HTML of the section whose heading is `title`, up to the next one.
    fn section<'html>(html: &'html str, title: &str) -> &'html str {
        let from = html
            .split_once(&format!("<h2>{title}</h2>"))
            .map_or("", |(_, rest)| rest);
        from.split_once("<h2>").map_or(from, |(this, _)| this)
    }

    #[tokio::test]
    async fn a_new_counter_says_nothing_is_logged_instead_of_rows_of_zeros() {
        let store = SqliteStore::in_memory().unwrap();
        let today = ui::today(&crate::domain::preferences::Preferences::default());
        let name = CounterName::new("Pushups").unwrap();
        let c = store
            .create_counter(&name, None, Step::new(1).unwrap(), None, None, today)
            .unwrap();
        let store: SharedStore = Arc::new(store);
        let screen = format!("/counters/{}", c.id.0);
        let line = crate::inbound::ui::components::stat_rows::NOTHING_LOGGED;

        let home = draw_at(&store, "/");
        let pushups = section(&home, "Pushups");
        assert!(pushups.contains(line), "{pushups}");
        assert!(
            !pushups.contains(r#"class="stats""#),
            "no zero rows: {pushups}"
        );
        assert!(!home.contains("logged today"), "no Home totals: {home}");

        let html = draw_at(&store, &screen);
        assert!(html.contains("odometer"), "the big 0 stays: {html}");
        assert!(!html.contains("this month"), "no zero rows up top: {html}");
        for title in ["Every day", "Trends", "Bests"] {
            let part = section(&html, title);
            assert!(part.contains(line), "{title}: {part}");
        }
        assert!(!html.contains("per day"), "no zero rates: {html}");
        assert!(!html.contains("logged, 0 of"), "no zero caption: {html}");
        assert_eq!(
            html.matches(line).count(),
            4,
            "every day, year, trends, bests: {html}"
        );
        assert!(html.contains(">Delete counter<"), "{html}");

        store
            .adjust(c.id, today.and_hms_opt(9, 0, 0).unwrap(), today, 1)
            .unwrap();
        let home = draw_at(&store, "/");
        assert!(!home.contains(line), "{home}");
        assert!(home.contains("logged today"), "{home}");
        let html = draw_at(&store, &screen);
        assert!(!html.contains(line), "{html}");
        assert!(
            html.contains("month") && html.contains("/day so far"),
            "{html}"
        );
    }

    #[tokio::test]
    async fn a_new_counter_with_a_goal_shows_its_chips_on_home_from_day_one() {
        let store = SqliteStore::in_memory().unwrap();
        let today = ui::today(&crate::domain::preferences::Preferences::default());
        let name = CounterName::new("Pushups").unwrap();
        let goal = Goal::per_day(10).unwrap();
        store
            .create_counter(&name, Some(goal), Step::new(1).unwrap(), None, None, today)
            .unwrap();
        let store: SharedStore = Arc::new(store);
        let line = crate::inbound::ui::components::stat_rows::NOTHING_LOGGED;

        let home = draw_at(&store, "/");
        let pushups = section(&home, "Pushups");
        assert!(pushups.contains("10/day"), "the goal chip: {pushups}");
        assert!(
            pushups.contains(">10</span> to go"),
            "the day's share: {pushups}"
        );
        assert!(pushups.contains(line), "the stats line stays: {pushups}");
        assert!(
            !pushups.contains(r#"class="stats""#),
            "no zero rows: {pushups}"
        );
    }

    // The app's screens start their timers on tokio.
    #[tokio::test]
    async fn moving_from_one_counter_to_another_draws_the_new_one() {
        let store = SqliteStore::in_memory().unwrap();
        let day = NaiveDate::from_ymd_opt(2026, 11, 8).unwrap();
        let make = |name: &str| {
            let name = CounterName::new(name).unwrap();
            store
                .create_counter(&name, None, Step::new(1).unwrap(), None, None, day)
                .unwrap()
        };
        let (first, second) = (make("Pushups"), make("Squats"));
        let store: SharedStore = Arc::new(store);
        let start = format!("/counters/{}", first.id.0);
        let history: Rc<dyn History> = Rc::new(MemoryHistory::with_initial_path(&start));

        let mut dom = VirtualDom::new(App)
            .with_root_context(store)
            .with_root_context(history);
        dom.rebuild_in_place();
        settle(&mut dom);
        assert_eq!(
            SHOWN.with(Cell::get),
            Some(first.id),
            "the first counter loads"
        );

        // What the menu does: the same screen, another id.
        dom.in_scope(ScopeId::APP, || {
            dioxus::router::root_router()
                .unwrap()
                .push(Route::CounterScreen { id: second.id.0 });
        });
        dom.mark_all_dirty();
        settle(&mut dom);
        assert_eq!(
            SHOWN.with(Cell::get),
            Some(second.id),
            "the screen draws the counter it moved to"
        );
    }

    #[tokio::test]
    async fn deleting_a_counter_takes_it_out_of_back_s_reach() {
        for (from, lands) in [
            (Some("/"), "/"),
            (Some("/counters/1"), "/counters/1"),
            (None, "/"),
        ] {
            let store = SqliteStore::in_memory().unwrap();
            let today = ui::today(&crate::domain::preferences::Preferences::default());
            let make = |name| {
                let name = CounterName::new(name).unwrap();
                store
                    .create_counter(&name, None, Step::new(1).unwrap(), None, None, today)
                    .unwrap()
            };
            let (kept, gone) = (make("Pushups"), make("Squats"));
            assert_eq!(kept.id, CounterId(1));
            let store: SharedStore = Arc::new(store);
            let screen = format!("/counters/{}", gone.id.0);
            let history = Rc::new(MemoryHistory::with_initial_path(from.unwrap_or(&screen)));
            if from.is_some() {
                history.push(screen);
            }
            let shared: Rc<dyn History> = Rc::<MemoryHistory>::clone(&history);

            let mut dom = VirtualDom::new(App)
                .with_root_context(Arc::clone(&store))
                .with_root_context(shared);
            dom.rebuild_in_place();
            settle(&mut dom);
            assert_eq!(SHOWN.with(Cell::get), Some(gone.id), "from {from:?}");

            dom.in_scope(ScopeId::APP, || {
                SEND.with(Cell::get).unwrap().call(Action::Delete);
            });
            dom.mark_all_dirty();
            settle(&mut dom);
            assert_eq!(store.fetch_counter(gone.id).unwrap(), None);
            assert_eq!(history.current_route(), lands, "from {from:?}");
            assert!(!history.can_go_back(), "nothing behind, from {from:?}");
        }
    }

    /// A store holding counters 1 to `count`.
    fn store_with(count: i64) -> SharedStore {
        let store = SqliteStore::in_memory().unwrap();
        let today = ui::today(&crate::domain::preferences::Preferences::default());
        for id in 1..=count {
            let name = CounterName::new(&format!("Counter {id}")).unwrap();
            let made = store
                .create_counter(&name, None, Step::new(1).unwrap(), None, None, today)
                .unwrap();
            assert_eq!(made.id, CounterId(id));
        }
        Arc::new(store)
    }

    /// The app on the last of `ids`, with Home and the others behind it.
    fn open_through(store: &SharedStore, ids: &[i64]) -> (VirtualDom, Rc<MemoryHistory>) {
        let history = Rc::new(MemoryHistory::with_initial_path("/"));
        for id in ids {
            history.push(format!("/counters/{id}"));
        }
        let shared: Rc<dyn History> = Rc::<MemoryHistory>::clone(&history);
        let mut dom = VirtualDom::new(App)
            .with_root_context(Arc::clone(store))
            .with_root_context(shared);
        dom.rebuild_in_place();
        settle(&mut dom);
        (dom, history)
    }

    /// Goes back once, then runs the app as its event loop does, so a screen
    /// that leaves on its own is followed to where it lands.
    async fn go_back(dom: &mut VirtualDom) {
        dom.in_scope(ScopeId::APP, || {
            dioxus::router::root_router().unwrap().go_back();
        });
        let wait = std::time::Duration::from_millis(20);
        for _ in 0..10 {
            let _ = tokio::time::timeout(wait, dom.wait_for_work()).await;
            settle(dom);
        }
    }

    #[tokio::test]
    async fn back_never_opens_a_deleted_counter() {
        let store = store_with(2);
        let (mut dom, history) = open_through(&store, &[1, 2, 1]);
        dom.in_scope(ScopeId::APP, || {
            SEND.with(Cell::get).unwrap().call(Action::Delete);
        });
        dom.mark_all_dirty();
        settle(&mut dom);
        assert_eq!(history.current_route(), "/counters/2");

        go_back(&mut dom).await;
        assert_eq!(history.current_route(), "/");
    }

    #[tokio::test]
    async fn back_passes_every_deleted_counter_in_a_row() {
        let store = store_with(3);
        let (mut dom, history) = open_through(&store, &[1, 2, 3]);
        for id in [1, 2] {
            store.delete_counter(CounterId(id)).unwrap();
        }

        go_back(&mut dom).await;
        assert_eq!(history.current_route(), "/");
    }

    #[tokio::test]
    async fn a_counter_whose_days_cannot_be_read_shows_why_and_a_retry_alone() {
        let dir = std::env::temp_dir().join("cairn-ui-unread-counter");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("cairn.db");
        let store: SharedStore = Arc::new(SqliteStore::open(&path).unwrap());
        let raw = rusqlite::Connection::open(&path).unwrap();
        let day = NaiveDate::from_ymd_opt(2026, 3, 2).unwrap();
        let name = CounterName::new("Pushups").unwrap();
        let id = store
            .create_counter(&name, None, Step::new(1).unwrap(), None, None, day)
            .unwrap()
            .id;
        let noon = day.and_hms_opt(12, 0, 0).unwrap();
        store.adjust(id, noon, day, 7).unwrap();
        raw.execute("UPDATE entries SET day = 'nope'", []).unwrap();

        let shared: Rc<dyn History> = Rc::new(MemoryHistory::with_initial_path(format!(
            "/counters/{}",
            id.0
        )));
        let mut dom = VirtualDom::new(App)
            .with_root_context(Arc::clone(&store))
            .with_root_context(shared);
        dom.rebuild_in_place();
        settle(&mut dom);
        let figures = [
            "odometer",
            "Nothing logged yet",
            "Every day",
            r#"class="steps""#,
            r#"aria-label="Edit""#,
        ];

        let html = dioxus_ssr::render(&dom);
        assert!(html.contains("form-error"), "{html}");
        assert!(html.contains("Retry"), "{html}");
        for figure in figures {
            assert!(!html.contains(figure), "{figure}: {html}");
        }

        raw.execute("UPDATE entries SET day = '2026-03-02'", [])
            .unwrap();
        dom.in_scope(ScopeId::APP, || {
            SEND.with(Cell::get).unwrap().call(Action::Load);
        });
        settle(&mut dom);
        let html = dioxus_ssr::render(&dom);
        assert!(!html.contains("Retry"), "{html}");
        for figure in figures.into_iter().filter(|f| *f != "Nothing logged yet") {
            assert!(html.contains(figure), "{figure}: {html}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod delete_body_tests {
    use super::delete_body;

    #[test]
    fn the_confirm_names_the_logged_days_only_when_there_are_some() {
        assert_eq!(
            delete_body(0),
            "This removes the counter. There is no undo."
        );
        assert_eq!(
            delete_body(1),
            "This removes the counter and all 1 of its logged days. There is no undo."
        );
        assert_eq!(
            delete_body(42),
            "This removes the counter and all 42 of its logged days. There is no undo."
        );
    }
}
