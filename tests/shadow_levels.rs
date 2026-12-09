//! Feed plus floating chrome: content sits flat on the page, and only what floats over it casts the
//! kit's three-layer shadow, all from one rule; the kit's dialogs cast their own. A celebration's sparks glow, which is light, not depth.

mod common;

use common::{rules, value};

/// What floats over the page.
const FLOATING: [&str; 3] = [
    ".bar.floating",
    ".action-dock-btn",
    ".sheet-form-drawer > .bottom-sheet",
];

#[test]
fn one_rule_floats_every_floating_surface() {
    let floating = rules()
        .into_iter()
        .find(|r| value(&r.body, "box-shadow").as_deref() == Some("var(--shadow-md)"))
        .map_or_else(String::new, |r| r.selector);
    for selector in FLOATING {
        assert!(floating.contains(selector), "{selector} floats: {floating}");
    }
}

#[test]
fn nothing_else_casts_a_shadow() {
    let shadowed: Vec<String> = rules()
        .into_iter()
        .filter(|r| r.selector != ".levelup-spark")
        .filter(|r| {
            value(&r.body, "box-shadow").is_some_and(|v| v != "var(--shadow-md)" && v != "none")
        })
        .map(|r| r.selector)
        .collect();
    assert!(
        shadowed.is_empty(),
        "content sits flat:\n{}",
        shadowed.join("\n")
    );
}
