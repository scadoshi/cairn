//! The line chart's labels are SVG text in a 320-unit viewBox stretched to the screen's width, so
//! they need a size of their own: without one they take the page's 16px and draw at twice the
//! chart's scale.

mod common;

use common::{rule, value};

#[test]
fn the_chart_ticks_carry_their_own_size() {
    let tick = rule(".chart-tick").map_or_else(String::new, |r| r.body);
    assert_eq!(value(&tick, "font-size").as_deref(), Some("8px"), "{tick}");
}
