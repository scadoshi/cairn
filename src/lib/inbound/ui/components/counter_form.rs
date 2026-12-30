//! The counter form: name, goal with its period, the steps and the goal
//! animation, in the drawer Create and Edit share. Home's + and every
//! counter's pencil open it, so the two never drift. The host owns the
//! signals and does the saving.

use chrono::{Datelike, NaiveDate};
use dioxus::prelude::*;
use orangui::{
    ActionDock, BottomSheet, DockAction, DockPlace, FieldLabel, HintDialog, HintKey, HintLine,
    SheetFrame, SheetWide, TextInput, icons,
};

use crate::domain::counter::{Counter, CounterName, Step, stats};
use crate::domain::preferences::Celebration;
use crate::inbound::ui::components::choice::choices;
use crate::inbound::ui::components::test_button::TestButton;
use crate::inbound::ui::{self, SharedStore, use_prefs, use_store};
use crate::screens::counter_form::{
    Fields, FormErrors, GoalUnit, Mode, ValidCounter, Write, amount_typed,
};

/// The form's state, owned by the drawer.
#[derive(Clone, Copy, PartialEq)]
pub struct CounterFormState {
    /// Counter name as typed.
    pub name: Signal<String>,
    /// Goal amount as typed; blank means no goal.
    pub amount: Signal<String>,
    /// Which period the amount is for.
    pub unit: Signal<GoalUnit>,
    /// Step, one of `Step::ALLOWED`.
    pub step: Signal<u32>,
    /// A second, larger step. Zero means none, which keeps the counter's
    /// bar at three buttons.
    pub big_step: Signal<u32>,
    /// This counter's celebration. `None` follows the app-wide setting.
    pub celebration: Signal<Option<Celebration>>,
    /// What the last validation or save found wrong.
    pub errors: Signal<FormErrors>,
}

impl std::fmt::Debug for CounterFormState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CounterFormState").finish_non_exhaustive()
    }
}

impl Default for CounterFormState {
    /// Fresh state for a new counter.
    fn default() -> Self {
        Self {
            name: Signal::new(String::new()),
            amount: Signal::new(String::new()),
            unit: Signal::new(GoalUnit::Day),
            step: Signal::new(1),
            big_step: Signal::new(0),
            celebration: Signal::new(None),
            errors: Signal::new(FormErrors::default()),
        }
    }
}

impl CounterFormState {
    /// Loads an existing counter's values.
    pub fn load(&mut self, counter: &Counter) {
        let Counter {
            name,
            goal,
            step,
            big_step,
            celebration,
            ..
        } = counter;
        self.set(&Fields::of(
            name.as_str(),
            *goal,
            step.get(),
            big_step.map(Step::get),
            *celebration,
        ));
    }

    /// Clears the form for a new counter.
    pub fn clear(&mut self) {
        self.set(&Fields::blank());
    }

    fn set(&mut self, fields: &Fields) {
        self.name.set(fields.name.clone());
        self.amount.set(fields.amount.clone());
        self.unit.set(fields.unit);
        self.step.set(fields.step);
        self.big_step.set(fields.big_step);
        self.celebration.set(fields.celebration);
        self.errors.set(FormErrors::default());
    }

    /// What the form holds now.
    pub fn fields(&self) -> Fields {
        Fields {
            name: (self.name)(),
            amount: (self.amount)(),
            unit: (self.unit)(),
            step: (self.step)(),
            big_step: (self.big_step)(),
            celebration: (self.celebration)(),
        }
    }

    /// Records `message` at the bottom of the form, under every field.
    pub fn fail(&mut self, message: String) {
        self.errors.set(FormErrors::failed(message));
    }

    /// Checks the fields into domain values, or marks every field that is
    /// wrong.
    pub fn validate(&mut self) -> Option<ValidCounter> {
        let checked = self.fields().validate();
        let errors = checked.as_ref().err().cloned().unwrap_or_default();
        self.errors.set(errors);
        checked.ok()
    }
}

/// Saves the form in `mode`: checks it and writes it, and on success tells
/// the app the store changed, which draws the change in place. Returns
/// whether it saved; a failed write leaves its message at the bottom of the
/// form. A new counter starts on `today`.
fn save_form(
    form: &mut CounterFormState,
    mode: Mode,
    store: &SharedStore,
    today: NaiveDate,
) -> bool {
    let Some(valid) = form.validate() else {
        return false;
    };
    let written = match mode.write(valid) {
        Write::Create(v) => store
            .create_counter(&v.name, v.goal, v.step, v.big_step, v.celebration, today)
            .map(|_| ()),
        Write::Update(id, v) => {
            store.update_counter(id, &v.name, v.goal, v.step, v.big_step, v.celebration)
        }
    };
    match written {
        Ok(()) => {
            ui::bump_store_version();
            true
        }
        Err(e) => {
            form.fail(e.to_string());
            false
        }
    }
}

/// Save, from the check or Enter: writes the form in `mode` and, when it
/// saved, tells `on_saved` and closes the drawer through `open`.
fn submit(
    form: &mut CounterFormState,
    mode: Mode,
    store: &SharedStore,
    today: NaiveDate,
    on_saved: EventHandler<()>,
    mut open: Signal<bool>,
) {
    if save_form(form, mode, store, today) {
        on_saved.call(());
        open.set(false);
    }
}

/// Checks the messages showing again on every edit, so a field's message
/// goes the moment the field is right; see [`FormErrors::revalidated`].
fn use_revalidate_on_edit(state: CounterFormState) {
    let mut errors = state.errors;
    use_effect(move || {
        // Reading the fields here is what reruns this on every edit.
        let fields = state.fields();
        let next = errors.peek().clone().revalidated(&fields);
        if *errors.peek() != next {
            errors.set(next);
        }
    });
}

/// Keeps the caret in a form field through its hints and the play button: a
/// press on a `?`, on play or anywhere over an open hint leaves focus where it
/// is, unless it lands on another field.
pub(crate) const KEEP_FIELD_JS: &str = r#"
if (!window.__cairnKeepField) {
    window.__cairnKeepField = true;
    document.addEventListener('mousedown', (e) => {
        const field = document.activeElement;
        if (!field || !field.matches('.counter-form input')) return;
        const keeps = e.target.closest('.counter-form .info-button, .counter-form .btn-test, .hint-popover');
        const hint = document.querySelector('.hint-popover[data-state="open"]');
        if (keeps || (hint && !e.target.closest('input'))) e.preventDefault();
    }, true);
}
"#;

/// A field of the form, as its `?` names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    /// The name.
    Name,
    /// The goal amount and its period.
    Goal,
    /// The step.
    Step,
    /// The big step.
    BigStep,
    /// The goal animation.
    Animation,
}

/// The form body: each label and its `?` over its field, single choices as an
/// even grid of option buttons, the derived rates under the period. Enter in a
/// field calls `on_enter`, as the Save check does, and a `?` calls `on_hint`.
/// The play button beside Goal animation plays the pick, or `app_animation`
/// for Default.
#[component]
pub fn CounterForm(
    state: CounterFormState,
    on_enter: EventHandler<()>,
    #[props(default)] on_hint: EventHandler<Field>,
    #[props(default)] app_animation: Celebration,
) -> Element {
    let CounterFormState {
        name,
        amount,
        mut unit,
        mut step,
        mut big_step,
        mut celebration,
        errors,
    } = state;
    use_revalidate_on_edit(state);
    // Create's drawer and Edit's can both be on the page, and a label focuses
    // the first box with its id, so each form's boxes have ids of their own.
    let (name_id, goal_id) = use_hook(|| {
        let ScopeId(form) = dioxus::core::current_scope_id();
        (
            format!("counter_name_{form}"),
            format!("counter_goal_{form}"),
        )
    });
    let days = stats::days_in_year(ui::shown_day().year());
    // Only what the preview and the big steps need, so typing the name does
    // not re-render the form.
    let shown = Fields {
        amount: amount(),
        unit: unit(),
        step: step(),
        ..Fields::blank()
    };
    let preview = shown.preview(days);
    // Zero is "none", and it comes first so the default reads as the absence
    // of a second button rather than a size.
    let big_steps: Vec<u32> = std::iter::once(0).chain(shown.big_steps()).collect();
    // Default first: most counters follow the app-wide setting rather than
    // each carrying its own.
    let animations = std::iter::once(None).chain(Celebration::ALL.map(Some));
    let errors = errors();
    let field_error = |message: &Option<String>| message.as_deref().map(ui::sentence_case);

    // Enter in a text field saves. The labels sit outside, so Enter on a `?`
    // opens its hint.
    let enter = move |e: KeyboardEvent| {
        if e.key() == Key::Enter {
            e.prevent_default();
            on_enter.call(());
        }
    };
    let info = move |field: Field| EventHandler::new(move |_: MouseEvent| on_hint.call(field));
    let played = celebration().unwrap_or(app_animation);

    rsx! {
        form { class: "counter-form", onsubmit: move |e| e.prevent_default(),
            FieldLabel { label: "Name", for_id: name_id.clone(), on_info: info(Field::Name) }
            div { class: "fields", onkeydown: enter,
                TextInput {
                    value: name,
                    id: name_id,
                    maxlength: CounterName::MAX_LEN,
                    error: field_error(&errors.name),
                }
            }
            FieldLabel { label: "Goal", for_id: goal_id.clone(), on_info: info(Field::Goal) }
            // A text field, not type=number: iOS WebKit drops keystrokes when a
            // number input's value is rewritten mid-typing, which a bound value
            // does on every key. inputmode still brings up the number pad.
            div { class: "fields", onkeydown: enter,
                TextInput {
                    value: amount,
                    id: goal_id,
                    inputmode: "numeric",
                    filter: move |typed: String| amount_typed(&typed),
                    error: field_error(&errors.goal),
                }
            }
            {choices("opts", [GoalUnit::Day, GoalUnit::Week, GoalUnit::Year], |u| u == unit(), |u| u.label().to_owned(), move |u| unit.set(u))}
            if let Some(parts) = preview {
                div { class: "chips",
                    // The same info chips the counter shows, the typed one
                    // and the two worked out from it alike.
                    for (text, _) in parts {
                        span { class: "stat-chip stat-chip-info", "{text}" }
                    }
                }
            }
            FieldLabel { label: "Step", on_info: info(Field::Step) }
            {choices("opts five", Step::ALLOWED, |n| n == step(), |n| n.to_string(), move |n| step.set(n))}
            if let Some(e) = field_error(&errors.step) {
                p { class: "form-error", "{e}" }
            }
            FieldLabel { label: "Big step", on_info: info(Field::BigStep) }
            {choices("opts five", big_steps, |n| n == big_step(), |n| if n == 0 { "None".to_owned() } else { n.to_string() }, move |n| big_step.set(n))}
            if let Some(e) = field_error(&errors.big_step) {
                p { class: "form-error", "{e}" }
            }
            div { class: "label-line",
                FieldLabel { label: "Goal animation", on_info: info(Field::Animation) }
                TestButton { picked: played }
            }
            {choices("opts four", animations, |c| c == celebration(), |c| c.map_or("Default", Celebration::label).to_owned(), move |c| celebration.set(c))}
            if let Some(e) = field_error(&errors.form) {
                p { class: "form-error", "{e}" }
            }
        }
    }
}

/// The hint of one field's `?`.
#[component]
fn FieldHint(open: Signal<bool>, which: Option<Field>) -> Element {
    let Some(which) = which else {
        return rsx! {};
    };
    match which {
        Field::Name => rsx! {
            HintDialog { open, title: "Name",
                HintLine { "Name: what the counter is called, here and in its CSV export" }
            }
        },
        Field::Goal => rsx! {
            HintDialog { open, title: "Goal",
                HintLine { "Goal is optional. Changing it leaves logged days alone" }
                HintLine { HintKey { "Per day" } " " HintKey { "Per week" } " " HintKey { "Per year" } " say what the goal counts; today's share follows from it" }
            }
        },
        Field::Step => rsx! {
            HintDialog { open, title: "Step",
                HintLine { "Step is how much one tap adds, and minus takes off" }
            }
        },
        Field::BigStep => rsx! {
            HintDialog { open, title: "Big step",
                HintLine { "Big step adds a second pair of buttons, and has to be larger than the step" }
            }
        },
        Field::Animation => rsx! {
            HintDialog { open, title: "Goal animation",
                HintLine { "Goal animation plays when this counter finishes its day. " HintKey { "Default" } " follows Settings" }
            }
        },
    }
}

/// The drawer Create and Edit share: the form in `mode` under its title, one
/// hint for whichever field's `?` was pressed, and Save as the check at its foot. Save, or
/// Enter in a field, checks and writes the counter, then calls `on_saved`
/// and closes.
#[component]
fn CounterDrawer(
    open: Signal<bool>,
    mode: Mode,
    form: CounterFormState,
    on_saved: EventHandler<()>,
) -> Element {
    let mut hint = use_signal(|| false);
    let mut which = use_signal(|| None);
    let store = use_store();
    let prefs = use_prefs();
    let mut form = form;
    let save = use_callback(move |()| {
        let today = ui::today(&prefs.peek());
        submit(&mut form, mode, &store, today, on_saved, open);
    });
    rsx! {
        SheetFrame { wide: SheetWide::Drawer,
            BottomSheet { open, title: mode.title(), closable: true,
                CounterForm {
                    state: form,
                    on_enter: move |()| save.call(()),
                    on_hint: move |field| {
                        which.set(Some(field));
                        hint.set(true);
                    },
                    app_animation: prefs().celebration,
                }
                ActionDock { place: DockPlace::Sheet,
                    SaveAction { name: form.name, save }
                }
            }
        }
        FieldHint { open: hint, which: which() }
    }
}

/// The drawer's Save check, disabled until the name holds text. Its own
/// component, so typing the name re-renders only the check, not the form.
#[component]
fn SaveAction(name: Signal<String>, save: Callback<()>) -> Element {
    let blank = name.read().trim().is_empty();
    rsx! {
        DockAction { label: "Save", icon: icons::CHECK, disabled: blank, onclick: move |()| save.call(()) }
    }
}

/// The drawer for a new counter, blank each time it opens.
#[component]
pub fn CreateDrawer(open: Signal<bool>, on_saved: EventHandler<()>) -> Element {
    let mut form = use_hook(CounterFormState::default);
    use_effect(move || {
        if open() {
            form.clear();
        }
    });
    rsx! {
        CounterDrawer { open, mode: Mode::Create, form, on_saved }
    }
}

/// The drawer over an existing counter, loaded with its values each time it
/// opens. Home's cards and the counter screen both open it.
#[component]
pub fn EditDrawer(open: Signal<bool>, counter: Counter, on_saved: EventHandler<()>) -> Element {
    let mut form = use_hook(CounterFormState::default);
    let id = counter.id;
    use_effect(move || {
        if open() {
            form.load(&counter);
        }
    });
    rsx! {
        CounterDrawer { open, mode: Mode::Edit(id), form, on_saved }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::counter::Goal;

    #[test]
    fn validate_marks_every_wrong_field_at_once() {
        let mut dom = VirtualDom::new(|| rsx! {});
        dom.rebuild_in_place();
        dom.in_scope(ScopeId::APP, || {
            let mut state = CounterFormState::default();
            state.name.set("   ".to_string());
            state.step.set(10);
            state.big_step.set(5);
            assert!(state.validate().is_none());
            let errors = (state.errors)();
            assert!(errors.name.is_some(), "{errors:?}");
            assert!(errors.big_step.is_some(), "{errors:?}");
            assert!(errors.goal.is_none(), "{errors:?}");
            assert!(errors.step.is_none(), "{errors:?}");
        });
    }

    #[test]
    fn a_blank_form_goes_back_to_per_day() {
        let mut dom = VirtualDom::new(|| rsx! {});
        dom.rebuild_in_place();
        dom.in_scope(ScopeId::APP, || {
            let per_year = Fields::of("Pushups", Some(Goal::PerYear(365)), 1, None, None);
            let no_goal = Fields::of("Water", None, 1, None, None);
            let mut state = CounterFormState::default();
            state.set(&per_year);
            assert_eq!((state.unit)(), GoalUnit::Year, "a goal per year loads");
            state.clear();
            assert_eq!((state.unit)(), GoalUnit::Day, "after a clear");
            state.set(&per_year);
            state.set(&no_goal);
            assert_eq!((state.unit)(), GoalUnit::Day, "after no goal");
        });
    }

    fn render(app: fn() -> Element) -> String {
        let mut dom = VirtualDom::new(app);
        dom.rebuild_in_place();
        dioxus_ssr::render(&dom)
    }

    #[test]
    fn the_drawer_lays_out_each_choice_as_a_grid_with_the_defaults_lit() {
        fn app() -> Element {
            use_context_provider(|| -> SharedStore {
                std::sync::Arc::new(crate::outbound::sqlite::SqliteStore::in_memory().unwrap())
            });
            use_context_provider(
                || Signal::new(crate::domain::preferences::Preferences::default()),
            );
            let open = use_signal(|| true);
            rsx! { CreateDrawer { open, on_saved: |()| {} } }
        }
        let html = render(app);
        assert!(
            html.contains("sheet-form-drawer"),
            "a drawer, not a bottom sheet: {html}"
        );
        assert!(html.contains("Create counter"), "{html}");
        assert_eq!(
            html.matches("page-header-corner").count(),
            0,
            "no ? in the header: {html}"
        );
        assert_eq!(
            html.matches(r#"class="info-button""#).count(),
            5,
            "one ? per field: {html}"
        );
        assert_eq!(
            html.matches(r#"class="opts five""#).count(),
            2,
            "Step and Big step: {html}"
        );
        assert_eq!(html.matches(r#"class="opts four""#).count(), 1, "{html}");
        let lit: Vec<&str> = html
            .split(r#"aria-pressed="true">"#)
            .skip(1)
            .filter_map(|rest| rest.split('<').next())
            .collect();
        assert_eq!(lit, ["Per day", "1", "None", "Default"], "{html}");
        assert!(html.contains(r#"aria-label="Save""#), "{html}");
    }

    #[test]
    fn save_writes_the_counter_tells_the_host_and_closes() {
        let mut dom = VirtualDom::new(|| {
            provide_context(ui::StoreVersion(Signal::new(0)));
            rsx! {}
        });
        dom.rebuild_in_place();
        dom.in_scope(ScopeId::APP, || {
            let store: SharedStore =
                std::sync::Arc::new(crate::outbound::sqlite::SqliteStore::in_memory().unwrap());
            let mut form = CounterFormState::default();
            form.name.set("Squats".to_owned());
            form.amount.set("12,000".to_owned());
            let open = Signal::new(true);
            let saved = Signal::new(false);
            let on_saved = EventHandler::new(move |()| {
                let mut saved = saved;
                saved.set(true);
            });
            let today = chrono::NaiveDate::from_ymd_opt(2026, 12, 8).unwrap();
            submit(&mut form, Mode::Create, &store, today, on_saved, open);
            let counters = store.list_counters().unwrap();
            assert_eq!(counters.len(), 1);
            assert_eq!(counters[0].name.as_str(), "Squats");
            assert_eq!(counters[0].goal, Some(Goal::PerDay(12_000)));
            assert!(saved(), "the host hears it");
            assert!(!open(), "the drawer closes");

            let mut blank = CounterFormState::default();
            let open = Signal::new(true);
            submit(&mut blank, Mode::Create, &store, today, on_saved, open);
            assert!(open(), "a form that fails its check stays open");
            assert_eq!(store.list_counters().unwrap().len(), 1);
        });
    }

    #[test]
    fn a_field_s_error_sits_right_under_it() {
        fn app() -> Element {
            let state = use_hook(|| {
                let mut state = CounterFormState::default();
                state.errors.set(FormErrors {
                    big_step: Some("the big step must be larger than the step".to_owned()),
                    ..FormErrors::default()
                });
                state
            });
            rsx! { CounterForm { state, on_enter: |()| {} } }
        }
        let html = render(app);
        let big = html.find(">Big step<").unwrap();
        let error = html.find("The big step must be larger").unwrap();
        let animation = html.find(">Goal animation<").unwrap();
        assert!(big < error && error < animation, "{html}");
    }

    #[test]
    fn two_forms_on_the_page_never_share_a_box_s_id() {
        fn app() -> Element {
            let create = use_hook(CounterFormState::default);
            let edit = use_hook(CounterFormState::default);
            rsx! {
                CounterForm { state: create, on_enter: |()| {} }
                CounterForm { state: edit, on_enter: |()| {} }
            }
        }
        let html = render(app);
        let after = |mark: &str| -> Vec<String> {
            html.split(mark)
                .skip(1)
                .filter_map(|rest| rest.split('"').next())
                .filter(|id| id.starts_with("counter_"))
                .map(str::to_owned)
                .collect()
        };
        let (boxes, labels) = (after(" id=\""), after(" for=\""));
        assert_eq!(boxes.len(), 4, "a name and a goal in each form: {html}");
        assert_eq!(labels, boxes, "each label is for its own form's box");
        let one_of_each: std::collections::BTreeSet<&String> = boxes.iter().collect();
        assert_eq!(one_of_each.len(), 4, "{boxes:?}");
    }

    thread_local! {
        static FORM: std::cell::Cell<Option<CounterFormState>> = const { std::cell::Cell::new(None) };
    }

    #[component]
    fn Probe() -> Element {
        let state = use_hook(CounterFormState::default);
        use_revalidate_on_edit(state);
        FORM.with(|f| f.set(Some(state)));
        rsx! {}
    }

    #[test]
    fn a_message_follows_its_field_as_it_is_typed() {
        let mut dom = VirtualDom::new(Probe);
        dom.rebuild_in_place();
        let settle = |dom: &mut VirtualDom| dom.render_immediate(&mut dioxus::core::NoOpMutations);
        settle(&mut dom);
        let mut state = FORM.with(std::cell::Cell::get).unwrap();
        dom.in_scope(ScopeId::APP, || {
            state.name.set("   ".to_string());
            state.amount.set("0".to_string());
        });
        settle(&mut dom);
        dom.in_scope(ScopeId::APP, || {
            assert_eq!(
                (state.errors)(),
                FormErrors::default(),
                "nothing shows before a Save"
            );
            assert!(state.validate().is_none());
        });
        settle(&mut dom);
        dom.in_scope(ScopeId::APP, || state.name.set("  x".to_string()));
        settle(&mut dom);
        dom.in_scope(ScopeId::APP, || {
            let errors = (state.errors)();
            assert_eq!(errors.name, None, "the name is right now");
            assert!(errors.goal.is_some(), "the goal is still wrong: {errors:?}");
            state.amount.set("00".to_string());
        });
        settle(&mut dom);
        dom.in_scope(ScopeId::APP, || {
            assert!(
                (state.errors)().goal.is_some(),
                "still wrong, still showing"
            );
            state.amount.set("10".to_string());
        });
        settle(&mut dom);
        dom.in_scope(ScopeId::APP, || {
            assert_eq!((state.errors)(), FormErrors::default());
        });
    }
}
