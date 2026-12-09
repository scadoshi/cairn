//! No joined groups: buttons that sit in a row are separate squircles 8px apart, the dock's and the
//! menu's icons included.

mod common;

use common::{rule, value};

#[test]
fn every_row_of_buttons_is_8px_apart() {
    for selector in [
        ".action-dock",
        ".menu-icons",
        ".steps",
        ".opts",
        ".alert-dialog-actions",
    ] {
        let gap = rule(selector).and_then(|r| value(&r.body, "gap"));
        assert_eq!(gap.as_deref(), Some("8px"), "{selector}");
    }
}

#[test]
fn a_confirm_shares_its_row_in_equal_parts() {
    let actions = rule(".alert-dialog-actions").map_or_else(String::new, |r| r.body);
    assert_eq!(
        value(&actions, "display").as_deref(),
        Some("grid"),
        "{actions}"
    );
    assert_eq!(
        value(&actions, "grid-auto-columns").as_deref(),
        Some("minmax(0, 1fr)"),
        "{actions}"
    );
}
