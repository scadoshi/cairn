//! Concentric progress rings, one per period, day innermost: each a faint
//! track with the period's share filled over it from twelve o'clock,
//! clockwise. A ring that reaches its target turns to the success color.
//! The fill eases to a new value, so a tap grows the ring rather than
//! jumping it. The rings are squircles or circles, as set; squircles are
//! drawn as paths, since iOS `WebKit` has no `corner-shape`.

use std::f64::consts::TAU;
use std::fmt::Write as _;

use dioxus::prelude::*;

use crate::domain::counter::rings::Ring;
use crate::domain::preferences::RingShape;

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

/// A squircle of half-width `r` about (`c`, `c`), the superellipse of degree
/// four, drawn from twelve o'clock clockwise.
fn squircle(c: f64, r: f64) -> String {
    const STEPS: u32 = 184;
    let mut d = String::new();
    for i in 0..STEPS {
        let (sin, cos) = (TAU * f64::from(i) / f64::from(STEPS)).sin_cos();
        let reach = r / (sin.powi(4) + cos.powi(4)).sqrt().sqrt();
        let command = if i == 0 { 'M' } else { 'L' };
        // Writing into a `String` cannot fail.
        let _ = write!(d, "{command}{:.2} {:.2}", c + reach * sin, c - reach * cos);
    }
    d.push('Z');
    d
}

/// The legend mark before a ring's figure: a small solid squircle or dot, as
/// the rings are set.
#[component]
pub fn RingKey(class: String, shape: RingShape) -> Element {
    rsx! {
        svg { class, view_box: "0 0 2 2", "aria-hidden": "true",
            if shape == RingShape::Circle {
                circle { cx: "1", cy: "1", r: "1" }
            } else {
                path { d: squircle(1.0, 1.0) }
            }
        }
    }
}

/// The rings, innermost first in `rings`.
#[component]
pub fn ProgressRings(rings: Vec<Ring>, shape: RingShape) -> Element {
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
                if shape == RingShape::Circle {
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
                } else {
                    path {
                        class: "ring-track ring-{ring.period.key()}",
                        d: squircle(half, radius),
                        stroke_width: "{stroke}",
                    }
                    path {
                        class: "{fill}",
                        d: squircle(half, radius),
                        stroke_width: "{stroke}",
                        "pathLength": "100",
                        style: "stroke-dashoffset: {offset(&ring):.2}",
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_squircle_starts_at_twelve_and_cuts_wider_than_a_circle() {
        let d = squircle(50.0, 40.0);
        assert!(d.starts_with("M50.00 10.00"), "{d}");
        assert!(d.ends_with('Z'), "{d}");
        // At 45 degrees a circle of the same size is 28.28 from the middle each way.
        assert!(d.contains("L83.64 16.36"), "{d}");
    }
}
