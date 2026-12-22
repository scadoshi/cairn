//! A counter's count toast keeps its whole run through celebrations and other counters' toasts.
//!
//! The kit's stack shows three toasts and pushes the oldest out to make room. Celebrations share
//! one slot, so a goal crossed while two counters are counting fits beside both count toasts; and a
//! count toast pushed out anyway (more counters than room) comes back on its next tap with the run
//! it would have shown.
#![expect(
    clippy::arithmetic_side_effects,
    reason = "a test: offsets into rendered HTML and instants a few seconds apart"
)]

use std::cell::Cell;
use std::time::{Duration, Instant};

use cairn::inbound::ui::{self, TallyRun};
use cairn::screens::tally::{Runs, Tally};
use cairn::screens::toast::Toast;
use dioxus::dioxus_core::{NoOpMutations, current_scope_id};
use dioxus::prelude::*;
use dioxus_primitives::toast::{Toasts, use_toast};
use orangui::ToastStack;

thread_local! {
    static PROBE: Cell<Option<(Toasts, ScopeId)>> = const { Cell::new(None) };
}

/// Hands the test the toaster and a scope under the stack, where the app's drivers note taps.
#[component]
fn Grab() -> Element {
    let toasts = use_toast();
    let scope = current_scope_id();
    PROBE.with(|p| p.set(Some((toasts, scope))));
    rsx! {}
}

fn app() -> Element {
    use_context_provider(TallyRun::new);
    rsx! {
        ToastStack { Grab {} }
    }
}

fn settle(dom: &mut VirtualDom) {
    for _ in 0..8 {
        dom.process_events();
        dom.render_immediate(&mut NoOpMutations);
    }
}

fn tap(dom: &mut VirtualDom, name: &str) {
    let (toasts, scope) = PROBE.with(Cell::get).expect("the stack is mounted");
    let tally = Tally::new(name, 1).expect("a tap that changed something");
    dom.in_scope(scope, || ui::note(toasts, tally));
    settle(dom);
}

fn celebrate(dom: &mut VirtualDom, saying: &str) {
    let (toasts, scope) = PROBE.with(Cell::get).expect("the stack is mounted");
    dom.in_scope(scope, || ui::celebrate(toasts, &Toast::success(saying)));
    settle(dom);
}

/// The page's text with the tags gone and an updated title's fading old rest left out, as the
/// toasts read once their crossfades end.
fn reads(dom: &VirtualDom) -> String {
    let html = dioxus_ssr::render(dom);
    let mut text = String::new();
    let mut rest = html.as_str();
    while let Some(start) = rest.find('<') {
        text.push_str(rest.get(..start).unwrap_or_default());
        let tag_end = rest
            .get(start..)
            .and_then(|t| t.find('>'))
            .map_or(rest.len(), |e| start + e + 1);
        let tag = rest.get(start..tag_end).unwrap_or_default();
        rest = rest.get(tag_end..).unwrap_or_default();
        if tag.contains("live-old") {
            let close = rest.find("</").unwrap_or(rest.len());
            rest = rest.get(close..).unwrap_or_default();
        }
        if tag.starts_with("</") {
            text.push(' ');
        }
    }
    text.push_str(rest);
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn run(steps: impl FnOnce(&mut VirtualDom)) {
    let tokio = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .expect("a runtime");
    let _inside = tokio.enter();
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    settle(&mut dom);
    steps(&mut dom);
}

#[test]
fn two_counters_keep_their_toasts_and_totals_across_a_goal_and_a_milestone() {
    run(|dom| {
        tap(dom, "Made today");
        tap(dom, "Mid-year");
        tap(dom, "Made today");
        celebrate(dom, "Mood follows action");
        tap(dom, "Mid-year");
        tap(dom, "Made today");
        celebrate(dom, "10% of the year");
        tap(dom, "Mid-year");
        let shown = reads(dom);
        assert!(shown.contains("Made today +3"), "{shown}");
        assert!(shown.contains("Mid-year +3"), "{shown}");
        assert!(shown.contains("10% of the year"), "{shown}");
        assert!(
            !shown.contains("Mood follows action"),
            "the older celebration gave way: {shown}"
        );
    });
}

#[test]
fn a_long_run_survives_a_goal_and_another_counter() {
    run(|dom| {
        for nth in 0..12 {
            tap(dom, "MMMMMMMMMMMMMMMMMMMMMMMM");
            if nth == 7 {
                celebrate(dom, "Keep hammering");
            }
            if nth == 9 {
                celebrate(dom, "10% of the year");
            }
        }
        tap(dom, "Mid-year");
        let shown = reads(dom);
        assert!(shown.contains("MMMMMMMMMMMMMMMMMMMMMMMM +12"), "{shown}");
        assert!(shown.contains("Mid-year +1"), "{shown}");
    });
}

#[test]
fn a_count_toast_pushed_out_comes_back_with_its_whole_run() {
    run(|dom| {
        tap(dom, "Made today");
        tap(dom, "Made today");
        tap(dom, "Mid-year");
        celebrate(dom, "Mood follows action");
        tap(dom, "Water");
        assert!(
            !reads(dom).contains("Made today"),
            "the full stack pushed the oldest out"
        );
        tap(dom, "Made today");
        let shown = reads(dom);
        assert!(shown.contains("Made today +3"), "{shown}");
    });
}

#[test]
fn a_run_lasts_its_toast_s_stay_whether_or_not_the_toast_still_shows() {
    let life = Duration::from_secs(10);
    let start = Instant::now();
    let at = |secs: u64| start + Duration::from_secs(secs);
    let one = || Tally::new("Pushups", 1).expect("a tap that changed something");
    let mut runs = Runs::default();
    assert_eq!(runs.tap(one(), false, at(0), life).text(), "Pushups +1");
    assert_eq!(
        runs.tap(one(), false, at(9), life).text(),
        "Pushups +2",
        "pushed out, still running"
    );
    assert_eq!(
        runs.tap(one(), false, at(18), life).text(),
        "Pushups +3",
        "each tap restarts the stay"
    );
    assert_eq!(
        runs.tap(one(), false, at(29), life).text(),
        "Pushups +1",
        "its stay ran out"
    );
    assert_eq!(
        runs.tap(one(), true, at(45), life).text(),
        "Pushups +2",
        "still showing, held up"
    );
}
