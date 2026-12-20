//! Feed plus floating chrome: content sits flat on the page, and only what floats over it casts the
//! kit's three-layer shadow, all from one rule; the kit's dialogs and dock buttons cast their own.
//! Buttons cast the kit's control shadow, and only buttons do. A celebration's sparks glow, which
//! is light, not depth.

mod common;

use common::{rules, value};

/// What Cairn floats over the page itself; the dock's buttons float by the kit's own rule.
const FLOATING: [&str; 1] = [".sheet-form-drawer > .bottom-sheet"];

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
            value(&r.body, "box-shadow").is_some_and(|v| {
                !matches!(
                    v.as_str(),
                    "var(--shadow-md)"
                        | "none"
                        | "var(--shadow-control)"
                        | "var(--shadow-control-hover)"
                )
            })
        })
        .map(|r| r.selector)
        .collect();
    assert!(
        shadowed.is_empty(),
        "content sits flat:\n{}",
        shadowed.join("\n")
    );
}

#[test]
fn only_buttons_cast_the_control_shadow() {
    let lifted: Vec<String> = rules()
        .into_iter()
        .filter(|r| {
            value(&r.body, "box-shadow").is_some_and(|v| v.starts_with("var(--shadow-control"))
        })
        .map(|r| r.selector)
        .collect();
    assert!(
        !lifted.is_empty(),
        "Cairn's buttons cast the control shadow"
    );
    for selector in lifted {
        assert!(
            selector.starts_with("button.fill"),
            "{selector} is not a button"
        );
    }
}
