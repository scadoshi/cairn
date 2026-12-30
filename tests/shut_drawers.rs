//! Create and Edit stay painted while they are shut, so nothing in a shut one may be reached.

const MAIN: &str = include_str!("../assets/main.css");
const SCRIPT: &str = include_str!("../assets/shut-drawers.js");
const UI: &str = include_str!("../src/lib/inbound/ui/mod.rs");

/// What the one rule in the stylesheet headed `selector` sets.
fn body(selector: &str) -> &'static str {
    MAIN.split_once(&format!("\n{selector} {{"))
        .and_then(|(_, rest)| rest.split_once('}'))
        .unwrap_or_else(|| panic!("no rule for {selector}"))
        .0
}

#[test]
fn a_shut_painted_drawer_takes_no_press_and_hides_its_text_fields() {
    let shut = body(".sheet-form-drawer > .bottom-sheet:not(.show):has(.counter-form)");
    assert!(shut.contains("visibility: visible;"), "{shut}");
    assert!(shut.contains("clip-path: inset(0 0 0 1px);"), "{shut}");
    assert!(shut.contains("pointer-events: none;"), "{shut}");
    let fields =
        body(".sheet-form-drawer > .bottom-sheet:not(.show) .counter-form :is(input, textarea)");
    assert!(fields.contains("visibility: hidden;"), "{fields}");
}

#[test]
fn a_shut_painted_drawer_is_out_of_the_tab_order_and_hidden_from_voiceover() {
    assert!(UI.contains("document::Script { src: SHUT_DRAWERS_JS, defer: true }"));
    assert!(SCRIPT.contains(".bottom-sheet:has(.counter-form)"));
    assert!(SCRIPT.contains(r#"var CONTROL = "button, a[href], [tabindex]";"#));
    assert!(SCRIPT.contains(r#"drawer.setAttribute("aria-hidden", "true");"#));
    assert!(SCRIPT.contains(r#"el.setAttribute("tabindex", "-1");"#));
    // `inert` coming off repaints the drawer, which stalls the opening.
    assert!(!SCRIPT.contains(r#"setAttribute("inert""#) && !SCRIPT.contains(".inert ="));
}

#[test]
fn a_closing_drawer_keeps_its_shadow_until_it_is_away() {
    let one = |body: &'static str, property: &str| {
        body.split(';')
            .find_map(|line| line.trim().strip_prefix(property)?.strip_prefix(": "))
    };
    let away = body(".sheet-form-drawer > .bottom-sheet:has(.counter-form)");
    let moves = one(away, "transition").expect("the slide away");
    let slide = moves
        .strip_prefix("translate ")
        .and_then(|rest| rest.split(' ').next())
        .expect("the slide's length");
    assert!(
        moves.ends_with(&format!(", clip-path 0s linear {slide}")),
        "the clip waits out the {slide} slide: {moves}"
    );

    // The clip only waits between two shapes, and the open one leaves the shadow alone.
    let open = body(".sheet-form-drawer > .bottom-sheet.show:has(.counter-form)");
    let clip = one(open, "clip-path");
    assert_eq!(clip, Some("inset(-4rem)"), "{open}");
    let opening = one(open, "transition").expect("the slide in");
    assert!(!opening.contains("clip-path"), "opens unclipped: {opening}");

    let shut = body(".sheet-form-drawer > .bottom-sheet:not(.show):has(.counter-form)");
    assert_eq!(one(shut, "transition"), None, "it would undo the wait");
}
