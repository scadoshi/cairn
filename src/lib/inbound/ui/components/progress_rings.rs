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

/// The strokes that trace a fill's end, stacked widest first: each one's width
/// as a share of the ring's, and the height above the ring's line, as a share
/// of half its width, at which it meets the end's curve. SVG has only flat and
/// round line ends, so the curve is drawn as steps, bunched where it turns
/// hardest. On a squircle end no step is further than 0.03 of half the ring's
/// width from the curve, half a pixel on a phone.
const STEPS: [(f64, f64); 7] = [
    (1.0, 0.995),
    (0.98, 0.957),
    (0.927, 0.892),
    (0.856, 0.825),
    (0.778, 0.715),
    (0.633, 0.526),
    (0.377, 0.0),
];

/// Degree of the superellipse a squircle ring's fill ends in, the straight
/// bars' `--bar-ends`.
const END_DEGREE: i32 = 4;

/// The shape of a fill's two ends: how far each of the [`STEPS`] runs past the
/// dash, as a share of half the ring's width.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Ends([f64; STEPS.len()]);

impl Ends {
    /// The ends of a fill on a ring of `shape`.
    pub(crate) fn of(shape: RingShape) -> Self {
        let superellipse = |degree: i32| {
            STEPS.map(|(_, height)| (1.0 - height.powi(degree)).powf(f64::from(degree).recip()))
        };
        Self(match shape {
            RingShape::Squircle => superellipse(END_DEGREE),
            RingShape::Circle => superellipse(2),
            RingShape::Square => [0.0; STEPS.len()],
        })
    }

    /// The ends `share` of the way from these to `to`.
    pub(crate) fn blend(self, to: Self, share: f64) -> Self {
        let mut mixed = self.0;
        for (past, end) in mixed.iter_mut().zip(to.0) {
            *past += (end - *past) * share;
        }
        Self(mixed)
    }

    /// How far the tip runs past the dash.
    fn depth(self) -> f64 {
        self.0.into_iter().fold(0.0, f64::max)
    }
}

/// One of the strokes a fill is drawn with.
#[derive(Debug, Clone, PartialEq)]
struct Stroke {
    /// The line it follows, from its start before twelve o'clock.
    line: Vec<(f64, f64)>,
    /// Its width, in box units.
    width: f64,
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
            width: stroke,
            // Below nothing, the dash would start late.
            offset: (100.0 - dashed + start * percent).max(0.0),
        }
    })
    .collect()
}

/// The stacked strokes that fill `fraction` of the closed ring through
/// `points`, with `ends`.
///
/// They follow the ring's own line and are dashed like any fill, so the ends
/// ease with it and bend round the corners. Each narrower one starts further
/// before twelve o'clock and stops further on. Their lines run a little past
/// twelve, so a full ring overlaps itself there and shows no seam.
fn strokes(points: &[(f64, f64)], ends: Ends, stroke: f64, gap: f64, fraction: f64) -> Vec<Stroke> {
    let [top, next, ..] = points else {
        return Vec::new();
    };
    let half = stroke / 2.0;
    let length = perimeter(points);
    let dashed = dash(fraction, ends.depth() * stroke, gap, length) / 100.0 * length;
    let mut drawn = Vec::with_capacity(STEPS.len());
    for ((width, _), past) in STEPS.into_iter().zip(ends.0) {
        let past = past * half;
        // Every shape runs level through twelve o'clock.
        let line: Vec<_> = std::iter::once((top.0 - past, top.1))
            .chain(points.iter().skip(1).copied())
            .chain([*top, *next])
            .collect();
        let offset = if fraction >= 1.0 {
            0.0
        } else {
            100.0 - (dashed + 2.0 * past) / span(&line) * 100.0
        };
        drawn.push(Stroke {
            line,
            width: width * stroke,
            path_length: 100.0,
            offset,
        });
    }
    drawn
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

/// The `steps` points of a [`squircle`], in order.
fn squircle_points(
    steps: u32,
    c: f64,
    r: f64,
    degree: i32,
    grow: f64,
) -> impl Iterator<Item = (f64, f64)> {
    (0..steps).map(move |i| {
        let (sin, cos) = (TAU * f64::from(i) / f64::from(steps)).sin_cos();
        let reach =
            r / (sin.abs().powi(degree) + cos.abs().powi(degree)).powf(f64::from(degree).recip());
        let across = sin.abs().powi(degree.saturating_sub(1)).copysign(sin);
        let up = cos.abs().powi(degree.saturating_sub(1)).copysign(cos);
        let length = across.hypot(up);
        (
            c + reach * sin + grow * across / length,
            c - reach * cos - grow * up / length,
        )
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
        RingShape::Squircle => {
            squircle_points(RING_STEPS, half, innermost, INNERMOST, radius - innermost).collect()
        }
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

/// How much of a round-ended ring's 100-long dash is shifted out of sight.
fn offset(ring: Ring, stroke: f64, gap: f64, length: f64) -> f64 {
    100.0 - dash(ring.fraction(), stroke, gap, length)
}

/// One ring drawn as a path through `points`: its faint track and its fill,
/// which stops in `ends`.
#[component]
pub(crate) fn PathRing(
    points: Vec<(f64, f64)>,
    ends: Ends,
    stroke: f64,
    gap: f64,
    ring: Ring,
) -> Element {
    let is_round = ends == Ends::of(RingShape::Circle);
    let round_offset = offset(ring, stroke, gap, perimeter(&points));
    let fills = if is_round {
        Vec::new()
    } else if ends == Ends::of(RingShape::Square) {
        let r = points.first().map_or(0.0, |top| BOX / 2.0 - top.1);
        square_strokes(r, stroke, gap, ring.fraction())
    } else {
        strokes(&points, ends, stroke, gap, ring.fraction())
    };
    let d = path_d(points.into_iter());
    rsx! {
        path {
            class: "ring-track ring-{ring.period.key()}",
            d: "{d}",
            stroke_width: "{stroke}",
        }
        if is_round {
            path {
                class: "{fill_class(ring)} ring-round",
                d: "{d}",
                stroke_width: "{stroke}",
                "pathLength": "100",
                style: "stroke-dashoffset: {round_offset:.2}",
            }
        }
        for fill in fills {
            path {
                class: fill_class(ring),
                d: line_d(fill.line.into_iter()),
                stroke_width: "{fill.width:.2}",
                "pathLength": "{fill.path_length:.3}",
                style: "stroke-dashoffset: {fill.offset:.2}",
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
            let squircle = outline(RingShape::Squircle, radius, innermost);
            let ends = Ends::of(RingShape::Squircle);
            for share in [0.25, 0.36, 0.4, 0.65, 0.9] {
                let tip_to_tip = strokes(&squircle, ends, stroke, gap, share)
                    .iter()
                    .map(drawn)
                    .fold(0.0, f64::max);
                let want = share * perimeter(&squircle);
                assert!((tip_to_tip - want).abs() < 1e-9, "squircle at {share}");

                let lines = square_strokes(radius, stroke, gap, share);
                let begun = lines.iter().filter(|s| drawn(s) > 0.0).count();
                let overlaps = OVERLAP * f64::from(u32::try_from(begun).unwrap() - 1);
                let tip_to_tip = lines.iter().map(drawn).sum::<f64>() - overlaps;
                let want = share * 8.0 * radius;
                assert!((tip_to_tip - want).abs() < 1e-9, "square at {share}");
            }
            for full in strokes(&squircle, ends, stroke, gap, 1.0)
                .iter()
                .chain(&square_strokes(radius, stroke, gap, 1.0))
            {
                assert!(full.offset >= 0.0, "a gap at the start");
                assert!((drawn(full) - span(&full.line)).abs() < 1e-9);
            }
        }
    }

    #[test]
    fn a_squircle_fill_ends_in_the_bars_curve() {
        // Each step's two corners stay by the curve |x|^4 + |y|^4 = 1.
        let curve: Vec<_> = (0..=2000)
            .map(|i| (TAU / 4.0 * f64::from(i) / 2000.0).sin_cos())
            .map(|(sin, cos)| (sin.sqrt(), cos.sqrt()))
            .collect();
        let off = |x: f64, y: f64| {
            curve
                .iter()
                .map(|c| (c.0 - x).hypot(c.1 - y))
                .fold(f64::MAX, f64::min)
        };
        let Ends(past) = Ends::of(RingShape::Squircle);
        for (at, (&x, (width, _))) in past.iter().zip(STEPS).enumerate() {
            assert!(off(x, width) < 0.031, "step {at}");
            if let Some((inner, _)) = STEPS.get(at + 1) {
                assert!(off(x, *inner) < 0.031, "step {at}, inside");
            }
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
