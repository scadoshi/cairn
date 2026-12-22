//! Concentric progress rings, one per period, day innermost: each a faint
//! track with the period's share filled over it from twelve o'clock,
//! clockwise. A ring that reaches its target turns to the success color.
//! The fill eases to a new value, so a tap grows the ring rather than
//! jumping it.

use dioxus::prelude::*;

use crate::domain::counter::rings::Ring;

/// Width of the drawing's coordinate box; the CSS sets its size on screen.
const BOX: f64 = 100.0;

/// Stroke and gap, in box units, for a set of `n` rings: thinner as there are
/// more, so the innermost keeps a hole in the middle.
fn stroke_and_gap(n: usize) -> (f64, f64) {
    if n >= 4 { (8.5, 2.5) } else { (10.5, 3.0) }
}

/// How much of a 100-long ring stays undrawn.
fn offset(ring: &Ring) -> f64 {
    100.0 - ring.fraction() * 100.0
}

/// The rings, innermost first in `rings`.
#[component]
pub fn ProgressRings(rings: Vec<Ring>) -> Element {
    let (stroke, gap) = stroke_and_gap(rings.len());
    let half = BOX / 2.0;
    // Outermost first in the drawing, so the outer ring's radius is fixed.
    let drawn = rings.iter().rev().enumerate().map(|(i, r)| {
        #[expect(
            clippy::as_conversions,
            clippy::cast_precision_loss,
            reason = "at most four rings, so the index is exact as an f64"
        )]
        let step = i as f64;
        let key = r.period.key();
        let state = if r.is_met() {
            " ring-met"
        } else if r.count == 0 {
            " ring-empty"
        } else {
            ""
        };
        let class = format!("ring-fill ring-{key}{state}");
        (half - stroke / 2.0 - step * (stroke + gap), *r, class)
    });
    rsx! {
        svg {
            class: "rings rings-{rings.len()}",
            view_box: "0 0 {BOX} {BOX}",
            "aria-hidden": "true",
            for (radius, ring, fill) in drawn {
                circle {
                    class: "ring-track ring-{ring.period.key()}",
                    cx: "{half}",
                    cy: "{half}",
                    r: "{radius}",
                    stroke_width: "{stroke}",
                }
                circle {
                    class: "{fill}",
                    cx: "{half}",
                    cy: "{half}",
                    r: "{radius}",
                    stroke_width: "{stroke}",
                    "pathLength": "100",
                    transform: "rotate(-90 {half} {half})",
                    style: "stroke-dashoffset: {offset(&ring):.2}",
                }
            }
        }
    }
}
