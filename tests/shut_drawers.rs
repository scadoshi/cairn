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
