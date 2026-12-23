//! Concentric progress rings, one per period, day innermost: each a faint
//! track with the period's share filled over it from twelve o'clock,
//! clockwise. A ring that reaches its target turns to the success color.
//! The fill eases to a new value, so a tap grows the ring rather than
//! jumping it. The fill's ends follow the rings' shape: flat on squares, round
//! on circles, squircle ends between. The rings are squircles, circles or
//! squares, as set; squircles are drawn as paths, since iOS `WebKit` has no
//! `corner-shape`, and so are squares, so that all three fill from twelve
//! o'clock.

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

/// The shortest dash, on a 100-long ring: a sliver count still draws its two
/// caps, or a thin flat bar where the ends have none.
const SLIVER: f64 = 0.5;

/// The dash, on a 100-long ring, that fills `fraction` of a ring `length` long.
///
/// The two caps add `caps` to the dash, a stroke's width when round, so the
/// dash is that much short of the share. A ring short of its target also stays
/// `gap` open, and a full one is dashed all the way round.
fn dash(fraction: f64, caps: f64, gap: f64, length: f64) -> f64 {
    if fraction >= 1.0 {
        return 100.0;
    }
    if fraction <= 0.0 {
        return 0.0;
    }
    let percent = 100.0 / length;
    let drawn = (fraction * 100.0).min(100.0 - gap * percent);
    (drawn - caps * percent).max(SLIVER)
}

/// Degree of the superellipse a squircle ring's fill ends in, the straight
/// bars' `--bar-ends`.
const END_DEGREE: f64 = 4.0;

/// Points on each half of a cap's curve.
const CAP_STEPS: u32 = 12;

/// How far a cap runs back under the dash it closes, in box units, so no seam
/// shows between them. Chromium sets a cap up to 0.35 off the dash's end.
const CAP_LAP: f64 = 1.0;

/// The shape of a fill's two ends: half a superellipse, as wide as the ring.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Ends {
    /// Degree of the superellipse: two is round, more is squarer.
    degree: f64,
    /// How far it runs past the dash, as a share of half the ring's width.
    depth: f64,
}

impl Ends {
    /// The ends of a fill on a ring of `shape`.
    pub(crate) fn of(shape: RingShape) -> Self {
        let (degree, depth) = match shape {
            RingShape::Squircle => (END_DEGREE, 1.0),
            RingShape::Circle => (2.0, 1.0),
            RingShape::Square => (END_DEGREE, 0.0),
        };
        Self { degree, depth }
    }

    /// The ends `share` of the way from these to `to`.
    pub(crate) fn blend(self, to: Self, share: f64) -> Self {
        Self {
            degree: self.degree + (to.degree - self.degree) * share,
            depth: self.depth + (to.depth - self.depth) * share,
        }
    }

    /// The outline of the cap for a ring `stroke` wide, pointing right from
    /// the end of a dash at the origin.
    fn cap(self, stroke: f64) -> Vec<(f64, f64)> {
        let half = stroke / 2.0;
        let bend = |part: f64| part.abs().powf(2.0 / self.degree).copysign(part) * half;
        let curve = (0..=2 * CAP_STEPS).map(|i| {
            let turn = f64::from(i) / f64::from(CAP_STEPS) - 1.0;
            let (sin, cos) = (turn * TAU / 4.0).sin_cos();
            (bend(cos.max(0.0)) * self.depth, bend(sin))
        });
        std::iter::once((-CAP_LAP, -half))
            .chain(curve)
            .chain([(-CAP_LAP, half)])
            .collect()
    }
}

/// One of the lines a square fill is drawn with.
#[derive(Debug, Clone, PartialEq)]
struct Stroke {
    /// The line it follows.
    line: Vec<(f64, f64)>,
    /// How long the line counts as, on a 100-long ring.
    path_length: f64,
    /// How much of its 100-long dash is shifted out of sight.
    offset: f64,
}

/// How far neighboring lines of a square fill overlap, in box units, so no
/// seam shows between them.
const OVERLAP: f64 = 0.5;

/// The strokes that fill `fraction` of a square ring of half-width `r`, flat
/// at both ends wherever it stops.
///
/// Each side is a line of its own, and the first to reach a corner fills it.
/// One line round the corner would leave a notch in an end that stops just
/// past it. All are dashed by the ring's whole length, so the fill eases from
/// one to the next.
fn square_strokes(r: f64, stroke: f64, gap: f64, fraction: f64) -> Vec<Stroke> {
    let (half, middle) = (stroke / 2.0, BOX / 2.0);
    let percent = 100.0 / (8.0 * r);
    let dashed = if fraction >= 1.0 {
        100.0 + OVERLAP * percent
    } else {
        dash(fraction, 0.0, gap, 8.0 * r)
    };
    let (near, far) = (middle - r, middle + r);
    let early = half - OVERLAP;
    [
        ((middle, near), (far + half, near)),
        ((far, near + early), (far, far + half)),
        ((far - early, far), (near - half, far)),
        ((near, far - early), (near, near - half)),
        ((near + early, near), (middle + OVERLAP, near)),
    ]
    .into_iter()
    .zip([0.0, 1.0, 3.0, 5.0, 7.0])
    .map(|(line, sides)| {
        let line = vec![line.0, line.1];
        // Each line after the first starts just short of the corner's end.
        let start = if sides > 0.0 { sides * r + early } else { 0.0 };
        Stroke {
            path_length: span(&line) * percent,
            line,
            // Below nothing, the dash would start late.
            offset: (100.0 - dashed + start * percent).max(0.0),
        }
    })
    .collect()
}

/// Degree of the superellipse the innermost squircle ring is drawn on. The
/// outer rings are its parallels, which round off as they grow, so it starts
/// squarer than the legend's mark.
const INNERMOST: i32 = 5;

/// Points on a ring's path. iOS `WebKit` ignores the dashes of a path with
/// segments much shorter than these, and draws every ring full.
const RING_STEPS: u32 = 184;

/// How many of a ring's points each piece of its [`curve_d`] spans.
const CURVE_STRIDE: u8 = 8;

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
    path_d(squircle_points(steps, c, r, degree, grow))
}

/// The closed path through `points`, in order.
fn path_d(points: impl Iterator<Item = (f64, f64)>) -> String {
    let mut d = line_d(points);
    d.push('Z');
    d
}

/// The open path through `points`, in order.
fn line_d(points: impl Iterator<Item = (f64, f64)>) -> String {
    let mut d = String::new();
    for (i, (x, y)) in points.enumerate() {
        let command = if i == 0 { 'M' } else { 'L' };
        // Writing into a `String` cannot fail.
        let _ = write!(d, "{command}{x:.2} {y:.2}");
    }
    d
}

/// The closed path through `points` as smooth curves, one for each
/// [`CURVE_STRIDE`] of them: a quarter of the markup of [`path_d`]. Only for
/// points that run smoothly, with no corner.
fn curve_d(points: &[(f64, f64)]) -> String {
    let stride = usize::from(CURVE_STRIDE);
    // A curve's handle is a third of the way its points run at that end, and
    // the points either side of it are two steps apart.
    let reach = f64::from(CURVE_STRIDE) / 6.0;
    let around = || points.iter().cycle();
    let mut knots = around()
        .skip(points.len().saturating_sub(1))
        .zip(around())
        .zip(around().skip(1))
        .step_by(stride)
        .take(points.len().div_ceil(stride).saturating_add(1))
        .map(|((before, at), after)| {
            let handle = ((after.0 - before.0) * reach, (after.1 - before.1) * reach);
            (*at, handle)
        });
    let Some(((x, y), (dx, dy))) = knots.next() else {
        return String::new();
    };
    let mut d = format!("M{x:.2} {y:.2}C{:.2} {:.2}", x + dx, y + dy);
    for (i, ((x, y), (dx, dy))) in knots.enumerate() {
        // `S` mirrors the handle before it, so only the first is written out.
        let command = if i == 0 { ' ' } else { 'S' };
        // Writing into a `String` cannot fail.
        let _ = write!(d, "{command}{:.2} {:.2} {x:.2} {y:.2}", x - dx, y - dy);
    }
    d.push('Z');
    d
}

/// The `steps` points of a [`squircle`], in order.
fn squircle_points(
    steps: u32,
    c: f64,
    r: f64,
    degree: i32,
    grow: f64,
) -> impl Iterator<Item = (f64, f64)> {
    (0..steps).map(move |i| squircle_at(TAU * f64::from(i) / f64::from(steps), c, r, degree, grow))
}

/// The point of a [`squircle`] seen at `angle` from the middle before it is
/// moved out, clockwise from twelve o'clock.
fn squircle_at(angle: f64, c: f64, r: f64, degree: i32, grow: f64) -> (f64, f64) {
    let (sin, cos) = angle.sin_cos();
    let reach =
        r / (sin.abs().powi(degree) + cos.abs().powi(degree)).powf(f64::from(degree).recip());
    let across = sin.abs().powi(degree.saturating_sub(1)).copysign(sin);
    let up = cos.abs().powi(degree.saturating_sub(1)).copysign(cos);
    let length = across.hypot(up);
    (
        c + reach * sin + grow * across / length,
        c - reach * cos - grow * up / length,
    )
}

/// The angles of a squircle ring's points, clockwise from twelve o'clock:
/// half as far apart in the corners as on average, where the line turns.
fn ring_angles() -> impl Iterator<Item = f64> {
    (0..RING_STEPS).map(|i| {
        let even = TAU * f64::from(i) / f64::from(RING_STEPS);
        even + (4.0 * even).sin() / 8.0
    })
}

/// The `steps` points of a square of half-width `r` about (`c`, `c`), taken
/// at the same angles as a squircle's, so one shape can be blended into the
/// other point by point. A count of steps divisible by eight lands on the
/// corners.
fn square_points(steps: u32, c: f64, r: f64) -> impl Iterator<Item = (f64, f64)> {
    (0..steps).map(move |i| {
        let (sin, cos) = (TAU * f64::from(i) / f64::from(steps)).sin_cos();
        let reach = r / sin.abs().max(cos.abs());
        (c + reach * sin, c - reach * cos)
    })
}

/// The points of a ring of `shape` and radius (or half-width) `radius`, from
/// twelve o'clock clockwise, in a set whose smallest ring is `innermost`.
pub(crate) fn outline(shape: RingShape, radius: f64, innermost: f64) -> Vec<(f64, f64)> {
    let half = BOX / 2.0;
    match shape {
        RingShape::Squircle => ring_angles()
            .map(|angle| squircle_at(angle, half, innermost, INNERMOST, radius - innermost))
            .collect(),
        // A superellipse of degree two is a circle.
        RingShape::Circle => squircle_points(RING_STEPS, half, radius, 2, 0.0).collect(),
        RingShape::Square => square_points(RING_STEPS, half, radius).collect(),
    }
}

/// The stroke, the gap and each radius, outermost first, of a set of `n` rings.
///
/// The outer ring's radius is fixed by the box, and each one inside it is a
/// stroke and a gap smaller.
pub(crate) fn layout(n: usize) -> (f64, f64, Vec<f64>) {
    let (stroke, gap) = stroke_and_gap(n);
    let outermost = BOX / 2.0 - stroke / 2.0;
    let radii = std::iter::successors(Some(outermost), |r| Some(r - stroke - gap))
        .take(n)
        .collect();
    (stroke, gap, radii)
}

/// How far it is along the open line through `points`.
fn span(points: &[(f64, f64)]) -> f64 {
    points
        .iter()
        .zip(points.iter().skip(1))
        .map(|(a, b)| (b.0 - a.0).hypot(b.1 - a.1))
        .sum()
}

/// How far it is round the closed line through `points`.
fn perimeter(points: &[(f64, f64)]) -> f64 {
    points
        .iter()
        .zip(points.iter().cycle().skip(1))
        .map(|(a, b)| (b.0 - a.0).hypot(b.1 - a.1))
        .sum()
}

/// The legend mark before a ring's figure: a small solid squircle, dot or
/// square, as the rings are set.
#[component]
pub fn RingKey(class: String, shape: RingShape) -> Element {
    rsx! {
        svg { class, view_box: "0 0 2 2", "aria-hidden": "true",
            match shape {
                RingShape::Squircle => rsx! { path { d: squircle(1.0, 1.0, MARK_DEGREE, 0.0) } },
                RingShape::Circle => rsx! { circle { cx: "1", cy: "1", r: "1" } },
                RingShape::Square => rsx! { rect { width: "2", height: "2" } },
            }
        }
    }
}

/// The classes of a ring's fill: its period's color, the success color once
/// met, and hidden while nothing is logged.
fn fill_class(ring: Ring) -> String {
    let key = ring.period.key();
    let state = if ring.is_met() {
        " ring-met"
    } else if ring.count == 0 {
        " ring-empty"
    } else {
        ""
    };
    format!("ring-fill ring-{key}{state}")
}

/// How much of a ring's 100-long dash is shifted out of sight, when its two
/// caps add `caps` to it.
fn offset(ring: Ring, caps: f64, gap: f64, length: f64) -> f64 {
    100.0 - dash(ring.fraction(), caps, gap, length)
}

/// One ring drawn as a path through `points`: its faint track and its fill,
/// which stops in `ends`.
///
/// SVG has only flat and round line ends, so any other is a cap of its own
/// over a flat dash: one fixed at twelve o'clock, and one that rides the
/// ring's line with the end of the dash and turns with it.
#[component]
pub(crate) fn PathRing(
    points: Vec<(f64, f64)>,
    ends: Ends,
    stroke: f64,
    gap: f64,
    ring: Ring,
) -> Element {
    let class = fill_class(ring);
    let top = points.first().map_or(0.0, |top| top.1);
    let d = if ends == Ends::of(RingShape::Squircle) {
        curve_d(&points)
    } else {
        path_d(points.iter().copied())
    };
    let track = rsx! {
        path {
            class: "ring-track ring-{ring.period.key()}",
            d: "{d}",
            stroke_width: "{stroke}",
        }
    };
    if ends == Ends::of(RingShape::Square) {
        return rsx! {
            {track}
            for fill in square_strokes(BOX / 2.0 - top, stroke, gap, ring.fraction()) {
                path {
                    class: "{class}",
                    d: line_d(fill.line.into_iter()),
                    stroke_width: "{stroke}",
                    "pathLength": "{fill.path_length:.3}",
                    style: "stroke-dashoffset: {fill.offset:.2}",
                }
            }
        };
    }
    let is_round = ends == Ends::of(RingShape::Circle);
    let offset = offset(ring, ends.depth * stroke, gap, perimeter(&points));
    let cap = path_d(ends.cap(stroke).into_iter());
    rsx! {
        {track}
        path {
            class: if is_round { "{class} ring-round" } else { "{class}" },
            d: "{d}",
            stroke_width: "{stroke}",
            "pathLength": "100",
            style: "stroke-dashoffset: {offset:.2}",
        }
        if !is_round {
            path {
                class: "{class} ring-cap",
                d: "{cap}",
                transform: "translate({BOX / 2.0} {top:.2}) scale(-1 1)",
            }
            path {
                class: "{class} ring-cap",
                d: "{cap}",
                style: "offset-path: path('{d}'); offset-distance: {100.0 - offset:.2}%",
            }
        }
    }
}

/// The rings, innermost first in `rings`.
#[component]
pub fn ProgressRings(rings: Vec<Ring>, shape: RingShape) -> Element {
    let (stroke, gap, radii) = layout(rings.len());
    let half = BOX / 2.0;
    let innermost = radii.last().copied().unwrap_or(half);
    // Outermost first, as the radii are.
    let drawn = radii.into_iter().zip(rings.iter().rev().copied());
    rsx! {
        svg {
            class: "rings rings-{rings.len()}",
            view_box: "0 0 {BOX} {BOX}",
            "aria-hidden": "true",
            for (radius, ring) in drawn {
                if shape == RingShape::Circle {
                    circle {
                        class: "ring-track ring-{ring.period.key()}",
                        cx: "{half}",
                        cy: "{half}",
                        r: "{radius}",
                        stroke_width: "{stroke}",
                    }
                    circle {
                        class: "{fill_class(ring)} ring-round",
                        cx: "{half}",
                        cy: "{half}",
                        r: "{radius}",
                        stroke_width: "{stroke}",
                        "pathLength": "100",
                        transform: "rotate(-90 {half} {half})",
                        style: "stroke-dashoffset: {offset(ring, stroke, gap, TAU * radius):.2}",
                    }
                } else {
                    PathRing {
                        points: outline(shape, radius, innermost),
                        ends: Ends::of(shape),
                        stroke,
                        gap,
                        ring,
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

    /// The number `text` starts with.
    fn number(text: &str) -> f64 {
        let end = text
            .find(|c: char| !c.is_ascii_digit() && c != '.')
            .unwrap_or(text.len());
        text.split_at(end).0.parse().unwrap()
    }

    /// The markup of a squircle ring through `points`, `count` of 100 full.
    fn squircle_ring(points: Vec<(f64, f64)>, count: u32) -> String {
        let (stroke, gap, _) = layout(3);
        let ring = Ring {
            period: crate::domain::counter::rings::Period::Day,
            count,
            target: 100,
        };
        let ends = Ends::of(RingShape::Squircle);
        dioxus_ssr::render_element(rsx! {
            PathRing { points, ends, stroke, gap, ring }
        })
    }

    #[test]
    fn a_fill_and_its_caps_match_the_share_and_only_a_met_ring_closes() {
        // A ring 120 long with a 12 stroke: the caps take 10 of its 100.
        let drawn = |fraction| dash(fraction, 12.0, 3.0, 120.0) + 10.0;
        for share in [0.25, 0.5, 0.92, 0.95] {
            assert!((drawn(share) - share * 100.0).abs() < 1e-9, "{share}");
        }
        // Near full it stops 3 short of closing: 2.5 of the 100.
        for share in [0.99, 0.999, 0.999_99] {
            assert!((drawn(share) - 97.5).abs() < 1e-9, "{share}");
        }
        assert!((dash(0.01, 12.0, 3.0, 120.0) - SLIVER).abs() < 1e-9);
        assert!(dash(0.0, 12.0, 3.0, 120.0).abs() < 1e-9);
        assert!((dash(1.0, 12.0, 3.0, 120.0) - 100.0).abs() < 1e-9);
    }

    #[test]
    fn every_shape_draws_its_share_from_tip_to_tip() {
        let (stroke, gap, radii) = layout(3);
        let innermost = *radii.last().unwrap();
        for &radius in &radii {
            let length = TAU * radius;
            for count in [25, 40, 65, 90] {
                let ring = Ring {
                    period: crate::domain::counter::rings::Period::Day,
                    count,
                    target: 100,
                };
                let dashed = 100.0 - offset(ring, stroke, gap, length);
                let tip_to_tip = dashed / 100.0 * length + stroke;
                assert!((tip_to_tip - ring.fraction() * length).abs() < 1e-9);
            }
        }
        // How much of a stroke's line is dashed.
        let drawn = |s: &Stroke| {
            let on = (100.0 - s.offset).clamp(0.0, s.path_length) / s.path_length;
            span(&s.line) * on
        };
        for &radius in &radii {
            for count in [25, 36, 40, 65, 90] {
                let share = f64::from(count) / 100.0;
                let squircle = outline(RingShape::Squircle, radius, innermost);
                let length = perimeter(&squircle);
                let html = squircle_ring(squircle, count);
                // Every fill is an arc and two caps, the far one at its end.
                let (_, offset) = html.split_once("stroke-dashoffset: ").unwrap();
                let dashed = 100.0 - number(offset);
                let (_, along) = html.split_once("offset-distance: ").unwrap();
                assert!((number(along) - dashed).abs() < 0.011, "cap at {share}");
                let tip = Ends::of(RingShape::Squircle)
                    .cap(stroke)
                    .iter()
                    .map(|p| p.0)
                    .fold(0.0, f64::max);
                let tip_to_tip = dashed / 100.0 * length + 2.0 * tip;
                assert!(
                    (tip_to_tip - share * length).abs() < 0.03,
                    "squircle at {share}"
                );

                let lines = square_strokes(radius, stroke, gap, share);
                let begun = lines.iter().filter(|s| drawn(s) > 0.0).count();
                let overlaps = OVERLAP * f64::from(u32::try_from(begun).unwrap() - 1);
                let tip_to_tip = lines.iter().map(drawn).sum::<f64>() - overlaps;
                let want = share * 8.0 * radius;
                assert!((tip_to_tip - want).abs() < 1e-9, "square at {share}");
            }
            let full = squircle_ring(outline(RingShape::Squircle, radius, innermost), 100);
            assert!(full.contains("stroke-dashoffset: 0.00"), "{full}");
            assert!(full.contains("offset-distance: 100.00%"), "{full}");
            for full in &square_strokes(radius, stroke, gap, 1.0) {
                assert!(full.offset >= 0.0, "a gap at the start");
                assert!((drawn(full) - span(&full.line)).abs() < 1e-9);
            }
        }
    }

    #[test]
    fn a_squircle_fill_ends_in_the_bars_curve() {
        // The cap, halfway along each side too, stays by |x|^4 + |y|^4 = 1.
        let cap = Ends::of(RingShape::Squircle).cap(2.0);
        let curve = cap.get(1..cap.len() - 1).unwrap();
        for (a, b) in curve.iter().zip(curve.iter().skip(1)) {
            let mid = (f64::midpoint(a.0, b.0), f64::midpoint(a.1, b.1));
            for (x, y) in [*a, mid] {
                let size = (x.powi(4) + y.powi(4)).powf(0.25);
                assert!((size - 1.0).abs() < 0.01, "({x}, {y}) at {size}");
            }
        }
        // Its back is flat, as wide as the ring and under the dash.
        assert_eq!(cap.first(), Some(&(-CAP_LAP, -1.0)));
        assert_eq!(cap.last(), Some(&(-CAP_LAP, 1.0)));
    }

    #[test]
    fn a_squircle_rings_curves_stay_on_its_line() {
        let (_, _, radii) = layout(3);
        let innermost = *radii.last().unwrap();
        for &radius in &radii {
            let line = outline(RingShape::Squircle, radius, innermost);
            let d = curve_d(&line);
            let numbers: Vec<f64> = d
                .split(['M', 'C', 'S', 'Z', ' '])
                .filter_map(|n| n.parse().ok())
                .collect();
            let (start, rest) = numbers.split_at(4);
            let mut from = (start[0], start[1]);
            let mut handle = (start[2], start[3]);
            for piece in rest.chunks(4) {
                let (back, to) = ((piece[0], piece[1]), (piece[2], piece[3]));
                // Halfway along a curve.
                let mid = |a: f64, b: f64, c: f64, d: f64| (a + 3.0 * (b + c) + d) / 8.0;
                let at = (
                    mid(from.0, handle.0, back.0, to.0),
                    mid(from.1, handle.1, back.1, to.1),
                );
                assert!(distance(at, &line) < 0.08, "{radius}: {at:?}");
                (from, handle) = (to, (2.0 * to.0 - back.0, 2.0 * to.1 - back.1));
            }
            assert!((from.0 - 50.0).hypot(from.1 - 50.0 + radius) < 0.02);
        }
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

    #[test]
    fn a_square_starts_at_twelve_and_has_sharp_corners() {
        let points = outline(RingShape::Square, 40.0, 13.0);
        for (at, want) in [
            (0, (50.0, 10.0)),
            (23, (90.0, 10.0)),
            (69, (90.0, 90.0)),
            (115, (10.0, 90.0)),
            (161, (10.0, 10.0)),
        ] {
            let got = *points.get(at).unwrap();
            assert!(
                (got.0 - want.0).hypot(got.1 - want.1) < 1e-9,
                "{at}: {got:?}"
            );
        }
        assert!((perimeter(&points) - 320.0).abs() < 1e-9);
    }

    #[test]
    fn neighboring_square_rings_are_a_gap_apart() {
        let (stroke, gap, radii) = layout(3);
        let rings: Vec<_> = radii
            .iter()
            .map(|&r| outline(RingShape::Square, r, 0.0))
            .collect();
        for (outer, inner) in rings.iter().zip(rings.iter().skip(1)) {
            for &p in inner {
                let between = distance(p, outer) - stroke;
                assert!((between - gap).abs() < 1e-9, "{between}");
            }
        }
    }
}
