//! A `?` lights in the accent while its hint is open: the kit's `.hint-lit` paints it, so no rule
//! of Cairn's paints a `?`'s background or color over it.

mod common;

use common::{rules, value};

#[test]
fn no_cairn_rule_paints_over_a_lit_question_mark() {
    for r in rules() {
        if !(r.selector.contains(".page-header-corner") || r.selector.contains(".info-button")) {
            continue;
        }
        if r.selector.contains(":not(.hint-lit)") {
            continue;
        }
        for property in ["background", "background-color"] {
            assert!(
                value(&r.body, property).is_none(),
                "{} sets {property}",
                r.selector
            );
        }
        assert!(
            value(&r.body, "color").is_none(),
            "{} sets color",
            r.selector
        );
    }
}
