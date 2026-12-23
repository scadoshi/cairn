//! Settings' sample of the picked ring shape: three part-filled rings that
//! morph from one shape to the next, ends and all, when the pick changes, so
//! the shapes can be compared. Under reduced motion they jump.

use std::time::{Duration, Instant};

use dioxus::core::Task;
use dioxus::prelude::*;

use crate::domain::counter::rings::{Period, Ring};
use crate::domain::preferences::RingShape;
use crate::inbound::ui::components::progress_rings::{Ends, PathRing, layout, outline};

/// The sample, innermost first: enough of each ring filled to show how the
/// shape carries a share.
const SAMPLE: [Ring; 3] = [
    Ring {
        period: Period::Day,
        count: 3,
        target: 4,
    },
    Ring {
        period: Period::Month,
        count: 1,
        target: 2,
    },
    Ring {
        period: Period::Year,
        count: 1,
        target: 4,
    },
];

/// How long one shape takes to become the next.
const MORPH: Duration = Duration::from_millis(350);

/// The wait between frames of a morph, about one screen refresh.
const FRAME: Duration = Duration::from_millis(16);

/// Whether the system asks for less motion.
const REDUCED_MOTION_JS: &str = "return matchMedia('(prefers-reduced-motion: reduce)').matches;";

/// Every ring's points, outermost first.
type Outlines = Vec<Vec<(f64, f64)>>;

/// The sample's points in `shape`.
fn outlines(shape: RingShape) -> Outlines {
    let (_, _, radii) = layout(SAMPLE.len());
    let innermost = radii.last().copied().unwrap_or_default();
    radii
        .iter()
        .map(|&radius| outline(shape, radius, innermost))
        .collect()
}

/// The points `share` of the way from `from` to `to`, pair by pair.
fn blend(from: &Outlines, to: &Outlines, share: f64) -> Outlines {
    from.iter()
        .zip(to)
        .map(|(a, b)| {
            a.iter()
                .zip(b)
                .map(|(a, b)| (a.0 + (b.0 - a.0) * share, a.1 + (b.1 - a.1) * share))
                .collect()
        })
        .collect()
}

/// A cubic ease-out over 0 to 1.
fn ease(t: f64) -> f64 {
    1.0 - (1.0 - t).powi(3)
}

/// The sample rings in `shape`, morphing to it from whatever they showed.
#[component]
pub(crate) fn RingPreview(shape: RingShape) -> Element {
    let mut shown = use_signal(|| (outlines(shape), Ends::of(shape)));
    let mut running = use_signal(|| None::<Task>);
    use_effect(use_reactive!(|shape| {
        // A pick made mid-morph starts from where the last one had got to.
        if let Some(task) = running.write().take() {
            task.cancel();
        }
        let from = shown.peek().clone();
        let to = (outlines(shape), Ends::of(shape));
        if from == to {
            return;
        }
        let task = spawn(async move {
            let reduced = document::eval(REDUCED_MOTION_JS).join::<bool>().await;
            if !reduced.unwrap_or_default() {
                let start = Instant::now();
                while start.elapsed() < MORPH {
                    let t = start.elapsed().as_secs_f64() / MORPH.as_secs_f64();
                    let share = ease(t.min(1.0));
                    shown.set((blend(&from.0, &to.0, share), from.1.blend(to.1, share)));
                    tokio::time::sleep(FRAME).await;
                }
            }
            shown.set(to);
        });
        running.set(Some(task));
    }));

    let (stroke, gap, _) = layout(SAMPLE.len());
    let (points, ends) = shown.read().clone();
    let drawn = points.into_iter().zip(SAMPLE.iter().rev().copied());
    rsx! {
        svg {
            class: "rings ring-preview",
            view_box: "0 0 100 100",
            "aria-hidden": "true",
            for (points, ring) in drawn {
                PathRing { points, ends, stroke, gap, ring }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_morph_starts_on_one_shape_and_ends_on_the_next() {
        let (from, to) = (outlines(RingShape::Circle), outlines(RingShape::Square));
        assert_eq!(blend(&from, &to, 0.0), from);
        let ended = blend(&from, &to, 1.0);
        let halfway = blend(&from, &to, 0.5);
        for (ring, points) in halfway.iter().enumerate() {
            for (at, mid) in points.iter().enumerate() {
                let [a, b, end] =
                    [&from, &to, &ended].map(|o| *o.get(ring).and_then(|r| r.get(at)).unwrap());
                assert!((mid.0 - f64::midpoint(a.0, b.0)).abs() < 1e-9);
                assert!((mid.1 - f64::midpoint(a.1, b.1)).abs() < 1e-9);
                assert!((end.0 - b.0).hypot(end.1 - b.1) < 1e-9);
            }
        }
    }
}
