//! No joined groups: buttons that sit in a row are separate squircles 8px apart, the dock's and the
//! menu's rows included; icon squares sit 2px apart, as the kit sets them.

mod common;

use common::{rule, value};

#[test]
fn every_row_of_buttons_is_8px_apart() {
    for selector in [".action-dock", ".steps", ".opts"] {
        let gap = rule(selector).and_then(|r| value(&r.body, "gap"));
        assert_eq!(gap.as_deref(), Some("8px"), "{selector}");
    }
    // The menu's rows and icon squares are the kit's: rows a --space-2 (8px) apart, the icon
    // squares 2px, as every row of icon squares is.
    for (selector, gap) in [
        (":where(.menu-icons) {", "gap: 2px;"),
        (":where(.menu-rows) {", "gap: var(--space-2);"),
    ] {
        let body = orangui::COMPONENTS_CSS
            .split_once(selector)
            .and_then(|(_, rest)| rest.split_once('}'))
            .map_or("", |(body, _)| body);
        assert!(body.contains(gap), "{selector}");
    }
}
