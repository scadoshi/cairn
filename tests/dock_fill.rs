//! Dock buttons are every button's gray, 12% of the text color over the page and 18% under a
//! pointer, as the kit draws them; Cairn's sheet only casts their shadow.

mod common;

use common::{rules, value};

/// The kit's rule for `selector`, its declarations up to the closing brace.
fn kit_body(selector: &str) -> &'static str {
    orangui::COMPONENTS_CSS
        .split_once(selector)
        .and_then(|(_, rest)| rest.split_once('}'))
        .map_or("", |(body, _)| body)
}

#[test]
fn cairn_leaves_the_dock_button_fill_to_the_kit() {
    let painted: Vec<String> = rules()
        .into_iter()
        .filter(|r| {
            r.selector
                .split(',')
                .any(|s| s.trim() == ".action-dock-btn")
        })
        .filter(|r| {
            value(&r.body, "background").is_some() || value(&r.body, "background-color").is_some()
        })
        .map(|r| r.selector)
        .collect();
    assert!(
        painted.is_empty(),
        "the kit's fill stands:\n{}",
        painted.join("\n")
    );
}

#[test]
fn the_kit_fills_a_dock_button_with_every_button_s_gray() {
    let steps = kit_body("\n:root {\n    --gray-rest:");
    assert!(
        steps.starts_with(" 12%;") && steps.contains("--gray-hover: 18%;"),
        "{steps}"
    );
    let rest = kit_body("\n.action-dock-btn {");
    assert!(
        rest.contains(
            "background: color-mix(in srgb, var(--text-primary) var(--gray-rest), var(--bg-primary));"
        ),
        "{rest}"
    );
    let hover = kit_body(
        ".action-dock-btn:not(:disabled, [aria-disabled=\"true\"], .action-dock-on):hover {",
    );
    assert!(
        hover.contains(
            "background: color-mix(in srgb, var(--text-primary) var(--gray-hover), var(--bg-primary));"
        ),
        "{hover}"
    );
}
