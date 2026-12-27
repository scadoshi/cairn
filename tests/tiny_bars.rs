//! A bar with anything in it is at least as wide as it is tall, so the ends the Ring shape setting
//! picks always have room to draw.

mod common;

use common::{rule, rules, value};

#[test]
fn a_fill_and_its_ghost_are_never_narrower_than_the_bar_is_tall() {
    let meter = rule(".meter").expect("the bar's rule");
    assert_eq!(value(&meter.body, "height").as_deref(), Some("var(--tall)"));
    let both = rule(".meter-fill, .meter-ghost").expect("the fill and ghost's rule");
    assert_eq!(
        value(&both.body, "min-width").as_deref(),
        Some("min(var(--tall), 100%)"),
        "and never past the track"
    );
}

#[test]
fn an_empty_fill_has_no_width() {
    let empty = rule(".meter-fill.meter-empty").expect("the empty fill's rule");
    assert_eq!(value(&empty.body, "min-width").as_deref(), Some("0"));
}

#[test]
fn the_first_of_anything_grows_in() {
    let empty = rule(".meter-fill.meter-empty").expect("the empty fill's rule");
    assert_eq!(value(&empty.body, "opacity").as_deref(), Some("0"));
    let fill = rule(".meter-fill").expect("the fill's rule");
    let eased = value(&fill.body, "transition").expect("the fill's transition");
    for part in ["width", "opacity", "transform"] {
        assert!(eased.contains(part), "{part} eases: {eased}");
    }
}

#[test]
fn no_layer_squares_off_a_short_squircle_bar() {
    let layers = rules()
        .into_iter()
        .find_map(|r| value(&r.body, "--bar-ends-size"))
        .expect("the mask's sizes");
    assert_eq!(
        layers, "5px 100%, 5px 100%, calc(100% - 9px) 100%",
        "two caps and the run between them"
    );
}
