//! The one screen you land on, a feed: the mark, today's date and the totals
//! across every counter at the top, a quote, then the counters.
//!
//! It is one screen rather than a landing page and a list. Tapping through to
//! reach the counters would cost a tap on the thing the app exists for, and a
//! landing page has nothing on it you can act on.
//!
//! Both drawers hang off the screen rather than off a section, so no scroll
//! container clips their fixed overlay.

use std::time::Duration;

use chrono::Datelike;
use dioxus::prelude::*;
use dioxus::router::Navigator;
use dioxus_primitives::toast::{Toasts, use_toast};
use orangui::icons::{self, DockIcon, EditIcon};
use orangui::{
    ActionDock, Button, ButtonVariant, Decode, DockAction, HintBullet, HintBullets, HintChip,
    HintDialog, HintKey, use_on_resume, use_screen_hint,
};

use crate::domain::counter::{Counter, CounterId, format};
use crate::domain::preferences::Logo;
use crate::inbound::ui::components::celebration::{self, CelebrationHost};
use crate::inbound::ui::components::counter_form::{CreateDrawer, EditDrawer};
use crate::inbound::ui::components::counter_list::CounterList;
use crate::inbound::ui::components::quote_card::QuoteCard;
use crate::inbound::ui::components::reveal::Reveal;
use crate::inbound::ui::components::skeleton::{CounterSkeleton, SkeletonFigures};
use crate::inbound::ui::components::stat_rows::{Num, Stat, StatFigures, Tone, days_word};
use crate::inbound::ui::router::Route;
use crate::inbound::ui::{self, SharedStore, use_date_format, use_prefs, use_store};
use crate::screens::home::{Action, Effect, Row, State};
use crate::screens::tap::Outcome;

/// The C, the app's own mark.
pub(crate) const LOGO_CAIRN: &str = include_str!("../../../../../assets/c.txt");
/// The S, the owner's dev mark. This started as a personal app and the
/// wordmark is his name, so it stays available behind a setting.
const LOGO_SCADOSHI: &str = include_str!("../../../../../assets/s.txt");

/// Performs what Home's model asks: the store's reads and writes, the
/// toasts and celebrations, the navigation and the drawers.
#[derive(Clone, Copy)]
struct Driver {
    state: Signal<State>,
    store: CopyValue<SharedStore>,
    nav: Navigator,
    toasts: Toasts,
    host: CelebrationHost,
    create_open: Signal<bool>,
    edit_open: Signal<bool>,
    editing: Signal<Option<Counter>>,
}

impl Driver {
    /// Runs `action` and every action its effects answer with.
    fn dispatch(self, action: Action) {
        ui::dispatch(self.state, action, State::update, |e| self.perform(e));
    }

    /// Performs one effect, returning the store's answer when it has one.
    fn perform(self, effect: Effect) -> Option<Action> {
        let Self {
            mut create_open,
            mut edit_open,
            mut editing,
            ..
        } = self;
        match effect {
            Effect::LoadCounters => Some(Action::Loaded(load(&self.store.read()))),
            Effect::Adjust { id, day, delta } => {
                let written = self.store.read().adjust(id, ui::now(), day, delta);
                if written.is_ok() {
                    let tally = self.state.peek().tally(id, delta);
                    if let Some(tally) = tally {
                        ui::note(self.toasts, tally);
                    }
                }
                Some(Action::Adjusted(
                    written.map(|_| ()).map_err(|e| e.to_string()),
                ))
            }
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
            Effect::Open(id) => {
                self.nav.push(Route::CounterScreen { id: id.0 });
                None
            }
            Effect::Edit(counter) => {
                // Mount the drawer closed, then open it a beat later. One
                // that mounts already open has no off-screen state to slide
                // in from, so it appears in place instead of sliding. The
                // wait has to outlast BottomSheet's own premount guard,
                // which drops `transition: none` after WebKit's first
                // post-insert paint.
                editing.set(Some(counter));
                spawn(async move {
                    tokio::time::sleep(Duration::from_millis(70)).await;
                    edit_open.set(true);
                });
                None
            }
            Effect::Create => {
                create_open.set(true);
                None
            }
        }
    }
}

/// Every counter with its entries, or why the list could not be read. A
/// counter whose entries fail to read shows as empty.
fn load(store: &SharedStore) -> Result<Vec<Row>, String> {
    let counters = store.list_counters().map_err(|e| e.to_string())?;
    Ok(counters
        .into_iter()
        .map(|c| {
            let entries = store.entries(c.id).unwrap_or_default();
            Row::new(c, entries)
        })
        .collect())
}

/// The landing screen, which is also the counter list.
#[component]
pub fn Home() -> Element {
    let store = use_store();
    let create_open = use_signal(|| false);
    let edit_open = use_signal(|| false);
    let editing = use_signal(|| None::<Counter>);
    let hint_open = use_signal(|| false);
    let mut logo_taps = use_signal(|| 0_u32);
    use_screen_hint(hint_open);

    let driver = Driver {
        state: use_signal(State::default),
        store: use_hook(|| CopyValue::new(store)),
        nav: use_navigator(),
        toasts: use_toast(),
        host: use_context::<CelebrationHost>(),
        create_open,
        edit_open,
        editing,
    };

    // Hooks, read once. `use_prefs` and friends are context hooks, so calling
    // them inside the loop below would run a different number of hooks on the
    // render before the counters load than on the one after, which Dioxus
    // treats as a fatal hook-order change.
    let prefs = use_prefs();
    let date_format = use_date_format();

    use_effect(move || driver.dispatch(Action::Load));
    // Back from the background, the list reads the store again: another
    // day's figures, or a change made while away.
    use_on_resume(move || driver.dispatch(Action::Load));
    let reload = move |()| driver.dispatch(Action::Load);

    let (logo, logo_label) = match prefs().logo {
        Logo::Cairn => (LOGO_CAIRN, "Cairn"),
        Logo::Scadoshi => (LOGO_SCADOSHI, "scadoshi"),
    };

    let now = ui::shown_day();

    // Read once, the guard dropped before drawing.
    let (loading, totals, empty, error, rows) = {
        let model = driver.state.read();
        let rows: Vec<Row> = model
            .rows(prefs().counter_order, now)
            .into_iter()
            .cloned()
            .collect();
        (
            model.is_loading(),
            model.totals(now, &prefs()),
            model.is_empty(),
            model.error().map(str::to_owned),
            rows,
        )
    };

    let has_counters = !rows.is_empty();
    let date = format!("{} {}", now.format("%a"), date_format().date(now));
    let day = now.ordinal();
    let week = prefs().week_number(now);

    rsx! {
        div { class: "screen-content",
            div { class: "feed content-enter",
                Reveal { class: "item",
                    div { class: "hero",
                        // The mark resolves from static as the screen opens.
                        // Keyed on the mark and the tap count, so a change in
                        // Settings or a tap on it decodes anew.
                        for mark in [logo_label] {
                            pre {
                                key: "{mark}-{logo_taps}",
                                class: "logo",
                                "aria-label": "{logo_label}",
                                onclick: move |_| logo_taps += 1,
                                Decode { text: logo }
                            }
                        }
                        div {
                            p { class: "hero-date", "{date}" }
                            div { class: "chips",
                                span { class: "stat-chip stat-chip-info", "day " Num { text: day.to_string() } }
                                span { class: "stat-chip stat-chip-info", "week " Num { text: week.to_string() } }
                            }
                        }
                    }
                    if loading {
                        SkeletonFigures { labels: vec!["logged today", "goals met", "lifetime", "streak"] }
                    } else if let Some(across) = totals {
                        StatFigures {
                            rows: vec![
                                Stat::new("logged today", format::brief(across.logged_today)),
                                if across.with_goals == 0 {
                                    Stat::new("goals met", "0".into()).with_extra("no goals set".into())
                                } else {
                                    {
                                        let met = Stat::new("goals met", across.goals_met.to_string())
                                            .over(across.with_goals);
                                        if across.goals_met >= across.with_goals { met.with_tone(Tone::Success) } else { met }
                                    }
                                },
                                Stat::new("lifetime", format::brief(across.lifetime)),
                                Stat::new("streak", format::brief(across.streak)).with_extra(days_word(across.streak).into()),
                            ],
                        }
                    } else if has_counters {
                        // The totals' room, held empty until something is
                        // logged so the first tap moves nothing.
                        div { class: "figures-reserved",
                            SkeletonFigures { labels: vec!["logged today", "goals met", "lifetime", "streak"] }
                        }
                    }
                }
                QuoteCard {}
                if empty {
                    section { class: "item empty-home",
                        h2 { "No counters yet" }
                        div { class: "empty-line",
                            Button {
                                variant: ButtonVariant::Action,
                                onclick: move |_| driver.dispatch(Action::Create),
                                "Create new counter"
                            }
                        }
                    }
                }
                if let Some(e) = error {
                    p { class: "item form-error", "{e}" }
                }
                if loading {
                    div { class: "counter-list",
                        CounterSkeleton { shape: prefs().ring_shape }
                        CounterSkeleton { shape: prefs().ring_shape }
                    }
                }
                CounterList {
                    rows,
                    on_tap: move |(id, delta): (CounterId, i64)| {
                        let prefs = *prefs.peek();
                        driver.dispatch(Action::Tap { id, delta, day: ui::today(&prefs), prefs });
                    },
                    on_open: move |id: i64| driver.dispatch(Action::Open(CounterId(id))),
                    on_edit: move |id: CounterId| driver.dispatch(Action::Edit(id)),
                }
            }
        }
        // Create as the action dock's plus, pinned bottom right.
        ActionDock {
            DockAction { label: "Create", icon: icons::PLUS, onclick: move |()| driver.dispatch(Action::Create) }
        }
        HintDialog { open: hint_open, title: "Counters",
            HintBullets {
                if empty {
                    HintBullet { HintKey { DockIcon { path: icons::PLUS } } " at the bottom right starts a counter" }
                    HintBullet { "Give it a goal and its rings fill as you count" }
                    HintBullet { "Up top adds every counter together once you log something" }
                } else {
                    HintBullet { HintKey { DockIcon { path: icons::ARROW_RIGHT } } " opens a counter" }
                    HintBullet { "Rings fill toward the goal for today, this month and this year" }
                    HintBullet {
                        HintChip { class: "stat-chip-progress", "40 to go" }
                        " is what today still owes, and turns into "
                        HintChip { class: "stat-chip-success", "goal met" }
                    }
                    HintBullet { HintKey { EditIcon {} } " after a name edits that counter" }
                    HintBullet { "Up top is every counter added together" }
                    HintBullet { HintKey { DockIcon { path: icons::PLUS } } " at the bottom right starts a counter" }
                }
            }
        }
        CreateDrawer { open: create_open, on_saved: reload }
        if let Some(c) = editing() {
            EditDrawer { key: "{c.id.0}", open: edit_open, counter: c, on_saved: reload }
        }
    }
}
