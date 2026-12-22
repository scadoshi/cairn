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

/// Degree of the superellipse the innermost squircle ring is drawn on. The
/// outer rings are its parallels, which round off as they grow, so it starts
/// squarer than the legend's mark.
const INNERMOST: i32 = 5;

/// Points on a ring's path. iOS `WebKit` ignores the dashes of a path with
/// segments much shorter than these, and draws every ring full.
const RING_STEPS: u32 = 184;

/// Points on the legend mark's path, which is never dashed, so it takes twice
/// a ring's and stays smooth.
const MARK_STEPS: u32 = 368;

/// Degree of the legend mark's superellipse, the kit's squircle corner.
const MARK_DEGREE: i32 = 4;

/// A closed path about (`c`, `c`), from twelve o'clock clockwise: the
/// superellipse of half-width `r` and the given degree, moved out along its
/// normals by `grow`. Paths that differ only in `grow` are parallel, the same
/// distance apart all the way round.
fn squircle(c: f64, r: f64, degree: i32, grow: f64) -> String {
    squircle_in(MARK_STEPS, c, r, degree, grow)
}

/// [`squircle`] drawn through `steps` points.
fn squircle_in(steps: u32, c: f64, r: f64, degree: i32, grow: f64) -> String {
    let mut d = String::new();
    for i in 0..steps {
        let (sin, cos) = (TAU * f64::from(i) / f64::from(steps)).sin_cos();
        let reach =
            r / (sin.abs().powi(degree) + cos.abs().powi(degree)).powf(f64::from(degree).recip());
        let across = sin.abs().powi(degree.saturating_sub(1)).copysign(sin);
        let up = cos.abs().powi(degree.saturating_sub(1)).copysign(cos);
        let length = across.hypot(up);
        let command = if i == 0 { 'M' } else { 'L' };
        // Writing into a `String` cannot fail.
        let _ = write!(
            d,
            "{command}{:.2} {:.2}",
            c + reach * sin + grow * across / length,
            c - reach * cos - grow * up / length
        );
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
                path { d: squircle(1.0, 1.0, MARK_DEGREE, 0.0) }
            }
        }
    }
}

/// The rings, innermost first in `rings`.
#[component]
pub fn ProgressRings(rings: Vec<Ring>, shape: RingShape) -> Element {
    let (stroke, gap) = stroke_and_gap(rings.len());
    let half = BOX / 2.0;
    #[expect(
        clippy::as_conversions,
        clippy::cast_precision_loss,
        reason = "at most four rings, so the count is exact as an f64"
    )]
    let inside = rings.len().saturating_sub(1) as f64;
    let innermost = half - stroke / 2.0 - inside * (stroke + gap);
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
                        d: squircle_in(RING_STEPS, half, innermost, INNERMOST, radius - innermost),
                        stroke_width: "{stroke}",
                    }
                    path {
                        class: "{fill}",
                        d: squircle_in(RING_STEPS, half, innermost, INNERMOST, radius - innermost),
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

    fn points(d: &str) -> Vec<(f64, f64)> {
        d.trim_end_matches('Z')
            .split(['M', 'L'])
            .filter_map(|p| p.split_once(' '))
            .map(|(x, y)| (x.parse().unwrap(), y.parse().unwrap()))
            .collect()
    }

    /// Distance from `p` to the closed line through `line`.
    fn distance(p: (f64, f64), line: &[(f64, f64)]) -> f64 {
        line.iter()
            .zip(line.iter().cycle().skip(1))
            .map(|(a, b)| {
                let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                let t =
                    (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
                (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
            })
            .fold(f64::MAX, f64::min)
    }

    #[test]
    fn a_squircle_starts_at_twelve_and_cuts_wider_than_a_circle() {
        let d = squircle(50.0, 40.0, 4, 0.0);
        assert!(d.starts_with("M50.00 10.00"), "{d}");
        assert!(d.ends_with('Z'), "{d}");
        // At 45 degrees a circle of the same size is 28.28 from the middle each way.
        assert!(d.contains("L83.64 16.36"), "{d}");
    }

    #[test]
    fn neighboring_squircle_rings_are_as_far_apart_in_the_corners_as_on_the_sides() {
        let (stroke, gap) = stroke_and_gap(3);
        let step = stroke + gap;
        let innermost = 50.0 - stroke / 2.0 - 2.0 * step;
        let rings =
            [0.0, step, 2.0 * step].map(|grow| points(&squircle(50.0, innermost, INNERMOST, grow)));
        for (inner, outer) in rings.iter().zip(rings.iter().skip(1)) {
            // Twelve o'clock, then 45 degrees: the first point and the 46th of 368.
            for at in [0, 46] {
                let between = distance(*outer.get(at).unwrap(), inner) - stroke;
                assert!((between - gap).abs() < 0.05, "point {at}: gap {between}");
            }
        }
    }
}
