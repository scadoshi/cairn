//! One counter as a feed: the lifetime figure, the periods and today's step
//! buttons, then a section each for every day, this year, the goal, trends,
//! bests, the habit and the years, and Delete in its Danger zone. Edit is the
//! dock's pencil.

use std::collections::VecDeque;

use chrono::Datelike;
use dioxus::prelude::*;
use dioxus::router::Navigator;
use dioxus_primitives::toast::{Toasts, use_toast};
use orangui::icons::EditIcon;
use orangui::{
    ActionDock, HintBullet, HintBullets, HintDialog, HintKey, HintLine, use_screen_hint,
};

use crate::domain::counter::stats::{Pace, Summary};
use crate::domain::counter::{
    self, CounterId, DayCount, Event, Goal, Step, StoreError, format, series,
};
use crate::inbound::ui::components::celebration::{self, CelebrationHost};
use crate::inbound::ui::components::choice::Opt;
use crate::inbound::ui::components::confirm_dialog::ConfirmDialog;
use crate::inbound::ui::components::counter_form::EditDrawer;
use crate::inbound::ui::components::counter_hints::{CounterHint, CounterHintDialog, SectionHints};
use crate::inbound::ui::components::goal_chips::GoalChips;
use crate::inbound::ui::components::heatmap::Heatmap;
use crate::inbound::ui::components::help::Help;
use crate::inbound::ui::components::line_chart::{LineChart, Point};
use crate::inbound::ui::components::reveal::Reveal;
use crate::inbound::ui::components::skeleton::CounterScreenSkeleton;
use crate::inbound::ui::components::stat_rows::{self, Num, Stat, StatRows};
use crate::inbound::ui::components::steps::Steps;
use crate::inbound::ui::router::Route;
use crate::inbound::ui::{self, SharedStore, use_date_format, use_prefs, use_store};
use crate::screens::counter::{Action, Best, Effect, Loaded, State, Trend};
use crate::screens::tap::Outcome;
use crate::screens::trend_series::{self, Series};

/// A section of the feed: its heading with the `?` for `hint` after it, then
/// what it shows.
#[component]
fn FeedSection(title: String, hint: CounterHint, children: Element) -> Element {
    let slot = use_context::<SectionHints>();
    rsx! {
        Reveal { class: "item",
            div { class: "h",
                h2 { "{title}" }
                Help {
                    about: title,
                    onclick: move |()| {
                        let mut hints = slot;
                        hints.which.set(Some(hint));
                        hints.open.set(true);
                    },
                }
            }
            {children}
        }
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
                    ui::raise(self.toasts, &toast);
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
                self.nav.push(Route::Home {});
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
    let date_format = use_date_format();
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

    // Read once, the guard dropped before drawing.
    let (loading, counter, entries, events, notice, trend, best) = {
        let model = driver.state.read();
        (
            model.is_loading(),
            model.counter().cloned(),
            model.entries().to_vec(),
            model.events().to_vec(),
            model.notice().map(str::to_owned),
            model.trend(),
            model.best(),
        )
    };
    #[cfg(test)]
    tests::SHOWN.with(|shown| shown.set(counter.as_ref().map(|c| c.id)));

    if loading {
        return rsx! {
            div { class: "screen-content", CounterScreenSkeleton {} }
        };
    }
    let Some(c) = counter else {
        return rsx! {
            div { class: "screen-content",
                p { class: "item muted", "No counter with id {id}." }
            }
        };
    };
    let step = i64::from(c.step.get());
    let big = c.big_step.map(|b| i64::from(b.get()));
    let now = ui::shown_day();
    let prefs = tap_prefs();
    let summary = counter::stats::summarize_with(&entries, c.goal, now, &prefs);
    let week_total: u32 = series::this_week(&entries, now, &prefs)
        .iter()
        .flatten()
        .sum();
    let last_week_total = series::window_total(
        &entries,
        {
            let start = series::week_start(now, &prefs);
            start.pred_opt().unwrap_or(start)
        },
        7,
    );
    let week_delta = match week_total.cmp(&last_week_total) {
        std::cmp::Ordering::Greater => format!(
            "up {} on last week",
            format::thousands(week_total.abs_diff(last_week_total))
        ),
        std::cmp::Ordering::Less => format!(
            "down {} on last week",
            format::thousands(last_week_total.abs_diff(week_total))
        ),
        std::cmp::Ordering::Equal => "level with last week".to_string(),
    };

    let odometer = if summary.lifetime >= 10_000_000 {
        "odometer xl"
    } else if summary.lifetime >= 100_000 {
        "odometer l"
    } else {
        "odometer"
    };

    rsx! {
        div { class: "screen-content",
            div { class: "feed content-enter",
                if let Some(n) = notice {
                    p { class: "item muted", "{n}" }
                }
                Reveal { class: "item",
                    div { class: odometer,
                        b { Num { text: format::thousands(summary.lifetime) } }
                        // A counter made today could only count since today.
                        if c.created_on == now {
                            span { class: "small muted", "lifetime" }
                        } else {
                            span { class: "small muted", "lifetime since {date_format().date(c.created_on)}" }
                        }
                    }
                    StatRows {
                        rows: vec![
                            Stat::new("this month", format::compact(summary.this_month)),
                            Stat::new("this week", format::compact(week_total)).with_extra(week_delta),
                            Stat::new("today", format::compact(summary.today)),
                        ],
                    }
                    Steps {
                        name: c.name.to_string(),
                        step,
                        big,
                        confirm_minus: prefs.confirm_minus,
                        on_tap: adjust,
                    }
                }
                FeedSection { title: "Every day", hint: CounterHint::Days,
                    Heatmap { entries: entries.clone() }
                }
                YearSection { summary: summary.clone() }
                if let Some(g) = c.goal {
                    GoalSection { summary: summary.clone(), goal: g }
                }
                TrendsSection {
                    entries: entries.clone(),
                    events,
                    trend,
                    on_pick: move |t: Trend| dispatch.call(Action::PickTrend(t)),
                }
                BestsSection {
                    entries: entries.clone(),
                    summary: summary.clone(),
                    best,
                    on_pick: move |b: Best| dispatch.call(Action::PickBest(b)),
                }
                HabitSection { summary: summary.clone() }
                FeedSection { title: "By year", hint: CounterHint::ByYear,
                    table { class: "year-table",
                        thead { tr { th { "Year" } th { "Total" } th { "Per day" } th { "Active" } } }
                        tbody {
                            for y in summary.years.iter() {
                                tr {
                                    td { "{y.year}" }
                                    td { Num { text: format::thousands(y.total) } }
                                    td { Num { text: stat_rows::rate(y.per_day) } }
                                    td { Num { text: y.active_days.to_string() } " / " Num { text: y.days_elapsed.to_string() } }
                                }
                            }
                        }
                    }
                }
                Reveal { class: "item",
                    h2 { "Danger zone" }
                    div { class: "danger-row",
                        p { class: "muted", "Delete this counter and all {entries.len()} of its logged days" }
                        button {
                            class: "fill sq danger-btn",
                            r#type: "button",
                            onclick: move |_| confirm_delete.set(true),
                            "Delete"
                        }
                    }
                }
            }
        }
        // Edit as the action dock's pencil, pinned bottom right.
        ActionDock {
            // A button, not a DockAction: the pencil is EditIcon, not an icons path.
            button {
                class: "action-dock-btn",
                aria_label: "Edit",
                onclick: move |_| rename_open.set(true),
                EditIcon {}
            }
        }
        CounterHintDialog { open: hints.open, which: (hints.which)() }
        HintDialog { open: hint_open, title: "One counter",
            HintLine { "The big number is everything you have ever logged here" }
            HintBullets {
                HintBullet { "Tap a section's " HintKey { color: "--palette-6", "?" } " for what it shows" }
                HintBullet { "Subtracting stops at zero" }
                HintBullet { HintKey { EditIcon {} } " at the bottom right edits the counter" }
                HintBullet { HintKey { color: "--color-error", "Delete" } " at the bottom takes the whole history with it" }
            }
        }
        EditDrawer {
            open: rename_open,
            id,
            current_name: c.name.to_string(),
            current_goal: c.goal,
            current_step: c.step.get(),
            current_big_step: c.big_step.map(Step::get),
            current_celebration: c.celebration,
            on_saved: move |()| dispatch.call(Action::Load),
        }
        ConfirmDialog {
            open: confirm_delete,
            title: format!("Delete {}?", c.name),
            body: format!(
                "This removes the counter and all {} of its logged days. There is no undo.",
                entries.len()
            ),
            confirm_label: "Delete",
            on_confirm: move |()| dispatch.call(Action::Delete),
        }
    }
}

/// The trend chart with buttons to pick the series.
#[component]
fn TrendsSection(
    entries: Vec<DayCount>,
    events: Vec<Event>,
    trend: Trend,
    on_pick: EventHandler<Trend>,
) -> Element {
    let now = ui::shown_day();
    let df = use_date_format()();
    let mut prefs = use_prefs();
    let p = prefs();

    let Series {
        points,
        overlay,
        note,
        over_time,
        label_every,
    } = trend_series::series(trend, &entries, &events, now, &p, df);
    let points: Vec<Point> = points
        .into_iter()
        .map(|(label, value)| Point { label, value })
        .collect();
    let values: Vec<Option<f64>> = points.iter().map(|p| p.value).collect();
    let shape = series::shape(&values);
    let legend = trend_series::legend(trend, shape.as_ref(), over_time);

    let views = [
        (Trend::ThisWeek, "This week"),
        (Trend::Daily, "60 days"),
        (Trend::Weekly, "Weeks"),
        (Trend::Monthly, "Months"),
        (Trend::Weekday, "Weekday"),
        (Trend::Hourly, "Hour"),
    ];

    rsx! {
        FeedSection { title: "Trends", hint: CounterHint::Trends,
            div { class: "opts",
                for (view, label) in views {
                    Opt { key: "{label}", label, on: trend == view, onclick: move |()| on_pick.call(view) }
                }
            }
            if trend == Trend::Hourly {
                div { class: "opts",
                    Opt { label: "Active days", on: !p.hourly_all_days, onclick: move |()| prefs.with_mut(|q| q.hourly_all_days = false) }
                    Opt { label: "All days", on: p.hourly_all_days, onclick: move |()| prefs.with_mut(|q| q.hourly_all_days = true) }
                }
            }
            // Weeks and Months are the two that hold a period's worth of
            // days, so they are the two where the total and the average say
            // different things.
            if matches!(trend, Trend::Weekly | Trend::Monthly) {
                div { class: "opts",
                    Opt { label: "Total", on: !p.trend_per_day, onclick: move |()| prefs.with_mut(|q| q.trend_per_day = false) }
                    Opt { label: "Per day", on: p.trend_per_day, onclick: move |()| prefs.with_mut(|q| q.trend_per_day = true) }
                }
            }
            p { class: "small muted chart-note", "{note}" }
            LineChart { points, overlay, unit: String::new(), shape, trend: over_time, label_every }
            if !legend.is_empty() {
                p { class: "small muted chart-legend", "{legend}" }
            }
        }
    }
}

/// This year: total, per day, and where that lands by December.
#[component]
fn YearSection(summary: Summary) -> Element {
    let y = &summary.this_year;
    rsx! {
        FeedSection { title: "{y.year}, day {y.days_elapsed}", hint: CounterHint::Year,
            StatRows {
                rows: vec![
                    Stat::new("total", format::compact(y.total)),
                    Stat::new("per day", stat_rows::rate(y.per_day)),
                    Stat::new("projected", format::compact(summary.projected_year_end))
                        .with_extra("by year end at this pace".into()),
                ],
            }
        }
    }
}

/// The remaining row's label and value: what is left of the goal, or how
/// far past it the year is.
fn remaining_row(pace: &Pace) -> (&'static str, String) {
    match pace.past() {
        0 => ("remaining", format::compact(pace.left())),
        past => ("past goal", format!("+{}", format::compact(past))),
    }
}

/// The needed per day row's value and qualifier: the rate that lands on the
/// goal, or the goal met once the year has reached it, where a rate would
/// be negative and mean nothing.
/// The pace row: how far ahead of or behind the goal's line the year is, in
/// plain numbers with the direction after them; on the line, "on pace".
fn pace_row(pace: &Pace) -> Stat {
    let extra = match pace.delta.cmp(&0) {
        std::cmp::Ordering::Greater => "ahead",
        std::cmp::Ordering::Less => "behind",
        std::cmp::Ordering::Equal => "on pace",
    };
    Stat::new("pace", format::compact_i64(pace.delta.saturating_abs())).with_extra(extra.into())
}

fn needed_row(pace: &Pace) -> (String, Option<String>) {
    if pace.is_met() {
        ("goal met".to_owned(), None)
    } else {
        (
            stat_rows::rate(pace.needed_per_day),
            Some("to land on it".to_owned()),
        )
    }
}

/// Standing against the goal. Past it, the remaining row counts how far
/// past, and the needed per day row says the goal is met.
#[component]
fn GoalSection(summary: Summary, goal: Goal) -> Element {
    let Some(p) = summary.this_year.pace else {
        return rsx! {};
    };
    let year_len = summary.this_year.days_in_year;
    let (remaining_label, remaining_value) = remaining_row(&p);
    let (needed_value, needed_hint) = needed_row(&p);
    let mut needed = Stat::new("needed per day", needed_value);
    if let Some(h) = needed_hint {
        needed = needed.with_extra(h);
    }
    rsx! {
        FeedSection { title: "Goal", hint: CounterHint::Goal,
            GoalChips { goal, days: year_len }
            StatRows {
                rows: vec![
                    Stat::new(remaining_label, remaining_value),
                    Stat::new("day goal", format::compact(goal.daily_target(year_len)))
                        .with_extra("every day".into()),
                    Stat::new(
                        "today to pace",
                        format::compact(counter::stats::pace_remaining_today(&p, summary.today)),
                    )
                    .with_extra("given where you are".into()),
                    needed,
                    pace_row(&p),
                ],
            }
        }
    }
}

/// The best day, week, or month, picked by its buttons: how much, the rate, when.
#[component]
fn BestsSection(
    entries: Vec<DayCount>,
    summary: Summary,
    best: Best,
    on_pick: EventHandler<Best>,
) -> Element {
    let now = ui::shown_day();
    let df = use_date_format()();
    // Read before the match: a hook inside one arm runs only for that pick,
    // and a hook count that changes between renders is fatal.
    let prefs = use_prefs()();
    let months = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let figures = match best {
        Best::Day => summary
            .best_day
            .map(|b| (format::thousands(b.count), None, df.date(b.day))),
        Best::Week => series::weekly_totals(&entries, now.year(), &prefs)
            .into_iter()
            .max_by_key(|(_, t)| *t)
            .map(|(monday, total)| {
                (
                    format::thousands(total),
                    Some(stat_rows::rate(f64::from(total) / 7.0)),
                    format!("w/c {}", df.short(monday)),
                )
            }),
        Best::Month => series::monthly_totals(&entries, now.year())
            .iter()
            .enumerate()
            .filter_map(|(i, v)| v.map(|(t, n)| (i, t, n)))
            .max_by_key(|(_, t, _)| *t)
            .map(|(i, total, active)| {
                (
                    format::thousands(total),
                    Some(stat_rows::rate(f64::from(total) / f64::from(active))),
                    months.get(i).copied().unwrap_or("").to_string(),
                )
            }),
    };
    let periods = [
        (Best::Day, "Day"),
        (Best::Week, "Week"),
        (Best::Month, "Month"),
    ];
    rsx! {
        FeedSection { title: "Bests", hint: CounterHint::Bests,
            div { class: "opts",
                for (period, label) in periods {
                    Opt { key: "{label}", label, on: best == period, onclick: move |()| on_pick.call(period) }
                }
            }
            if let Some((total, per_day, when)) = figures {
                StatRows {
                    rows: [Some(Stat::new("total", total)), per_day.map(|r| Stat::new("per day", r)), Some(Stat::new("when", when))]
                        .into_iter()
                        .flatten()
                        .collect::<Vec<_>>(),
                }
            } else {
                p { class: "muted empty-line", "Nothing logged this year yet." }
            }
        }
    }
}

/// How regular the habit is.
#[component]
fn HabitSection(summary: Summary) -> Element {
    let last = summary.days_since_last.map(|d| match d {
        0 => "today".to_string(),
        1 => "yesterday".to_string(),
        n => format!("{n} days ago"),
    });
    let mut rows = vec![
        Stat::new("streak", format::compact(summary.streak)).with_extra("days".into()),
        Stat::new("longest streak", format::compact(summary.longest_streak))
            .with_extra("days".into()),
        Stat::new(
            "consistency",
            format!("{:.0}%", summary.consistency * 100.0),
        )
        .with_extra(format!(
            "{} of {} days this year",
            summary.this_year.active_days, summary.this_year.days_elapsed
        )),
    ];
    if let Some(l) = last {
        rows.push(Stat::new("last logged", l));
    }
    rsx! {
        FeedSection { title: "Habit", hint: CounterHint::Habit,
            StatRows { rows }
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
    use crate::domain::counter::{CounterName, CounterStore, Step};
    use crate::inbound::ui::App;
    use crate::outbound::sqlite::SqliteStore;

    thread_local! {
        /// The counter the screen last drew.
        pub(super) static SHOWN: Cell<Option<CounterId>> = const { Cell::new(None) };
    }

    /// Renders until the effects a render queued have run and drawn.
    fn settle(dom: &mut VirtualDom) {
        for _ in 0..4 {
            dom.render_immediate_to_vec();
        }
    }

    fn pace_at(total: u32) -> Pace {
        let goal = Goal::per_year(1000).unwrap();
        counter::stats::pace(goal, total, NaiveDate::from_ymd_opt(2026, 6, 1).unwrap())
    }

    #[test]
    fn past_the_goal_the_remaining_row_counts_how_far_past() {
        assert_eq!(
            remaining_row(&pace_at(1494)),
            ("past goal", "+494".to_owned())
        );
        assert_eq!(remaining_row(&pace_at(1000)), ("remaining", "0".to_owned()));
        assert_eq!(
            remaining_row(&pace_at(400)),
            ("remaining", "600".to_owned())
        );
    }

    #[test]
    fn the_pace_row_says_which_side_of_the_line_and_how_far() {
        let row = |delta| {
            let mut p = pace_at(500);
            p.delta = delta;
            let r = pace_row(&p);
            (r.value, r.extra.unwrap_or_default())
        };
        assert_eq!(row(-3969), ("3,969".to_owned(), "behind".to_owned()));
        assert_eq!(row(120), ("120".to_owned(), "ahead".to_owned()));
        assert_eq!(row(0), ("0".to_owned(), "on pace".to_owned()));
    }

    #[test]
    fn once_the_goal_is_met_the_needed_row_says_so() {
        assert_eq!(needed_row(&pace_at(1494)), ("goal met".to_owned(), None));
        assert_eq!(needed_row(&pace_at(1000)), ("goal met".to_owned(), None));
        let short = pace_at(400);
        assert_eq!(
            needed_row(&short),
            (
                stat_rows::rate(short.needed_per_day),
                Some("to land on it".to_owned())
            )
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
}
