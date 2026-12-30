//! A small SVG line chart, drawn in when it mounts and redrawn when its data
//! changes.
//!
//! No chart library: a polyline over a viewBox, styled by the theme
//! variables. `pathLength` pins the line's length to 1 so the kit's
//! `chart-draw` keyframe draws any line end to end. The chart is keyed on a
//! hash of the data, so a change remounts it and replays the draw, which is
//! what makes a +1 on the counter visibly move the trend.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use dioxus::prelude::*;

use crate::domain::counter::series::Shape;

/// The viewBox and the plot's padding inside it, in viewBox units.
const W: f64 = 320.0;
const H: f64 = 140.0;
const PAD_L: f64 = 30.0;
const PAD_R: f64 = 8.0;
const PAD_T: f64 = 10.0;
const PAD_B: f64 = 22.0;

/// What one character of a bottom label costs across the stretched viewBox,
/// measured against the drawn chart rather than taken from the font's 8px
/// advance.
const CHAR_WIDTH: f64 = 6.2;

/// One point: the label shown for it and its value.
#[derive(Debug, Clone, PartialEq)]
pub struct Point {
    /// Short label, e.g. "Mar" or "8am".
    pub label: String,
    /// The value; `None` draws a gap.
    pub value: Option<f64>,
}

/// A count as a float.
#[expect(
    clippy::as_conversions,
    clippy::cast_precision_loss,
    reason = "counts and indices sit far below 2^53, so the float is exact; std has no From<usize> for f64"
)]
fn float(n: usize) -> f64 {
    n as f64
}

/// Where `n` points land in the viewBox when the top of the plot is `max`.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Plot {
    n: usize,
    max: f64,
}

impl Plot {
    /// The plot for `points` and `overlay`, topped at their largest value,
    /// never below 1.
    fn new(points: &[Point], overlay: &[Option<f64>]) -> Self {
        let max = points
            .iter()
            .filter_map(|p| p.value)
            .chain(overlay.iter().flatten().copied())
            .fold(0.0_f64, f64::max)
            .max(1.0);
        Self {
            n: points.len(),
            max,
        }
    }

    /// The x of point `i`.
    fn x(self, i: usize) -> f64 {
        if self.n <= 1 {
            return PAD_L;
        }
        PAD_L + float(i) / float(self.n.saturating_sub(1)) * (W - PAD_L - PAD_R)
    }

    /// The y of value `v`.
    fn y(self, v: f64) -> f64 {
        H - PAD_B - (v / self.max) * (H - PAD_T - PAD_B)
    }

    /// `values` as smooth paths, one per run between gaps. Each path never
    /// swings past its points, so a rest day beside a spike stays at zero.
    fn segments(self, values: impl IntoIterator<Item = Option<f64>>) -> Vec<String> {
        let mut out = Vec::new();
        let mut cur: Vec<(f64, f64)> = Vec::new();
        for (i, v) in values.into_iter().enumerate() {
            if let Some(v) = v {
                cur.push((self.x(i), self.y(v)));
                continue;
            }
            if cur.len() > 1 {
                out.push(orangui::curve(&cur));
            }
            cur.clear();
        }
        if cur.len() > 1 {
            out.push(orangui::curve(&cur));
        }
        out
    }

    /// The points with no value on either side, as a dot's left and top in
    /// percent of the chart. A run of one has no line to draw, so it shows as
    /// a dot instead: a week on its first day is one point. Percentages, so
    /// the dot draws in its own svg outside the stretched viewBox and stays
    /// round.
    fn dots(self, values: &[Option<f64>]) -> Vec<(f64, f64)> {
        let at = |i: Option<usize>| i.and_then(|i| values.get(i)).copied().flatten();
        values
            .iter()
            .enumerate()
            .filter(|&(i, _)| at(i.checked_sub(1)).is_none() && at(i.checked_add(1)).is_none())
            .filter_map(|(i, v)| v.map(|v| (self.x(i) / W * 100.0, self.y(v) / H * 100.0)))
            .collect()
    }

    /// The bottom labels: every `every`th point, widened until the widest
    /// label after the first has a character of room, or with `every` at zero the first, the
    /// middle and the last, each as its x, text and `text-anchor`. The ends
    /// anchor inwards so they stay on the chart, and a label too close to an
    /// end to fit beside it is dropped.
    fn ticks(self, points: &[Point], every: usize) -> Vec<(f64, String, &'static str)> {
        let n = self.n;
        if every == 0 {
            let at = |i: usize, anchor| points.get(i).map(|p| (self.x(i), p.label.clone(), anchor));
            return [
                at(0, "start"),
                at(n / 2, "middle"),
                at(n.saturating_sub(1), "end"),
            ]
            .into_iter()
            .flatten()
            .collect();
        }
        // The first label starts at the plot's edge, so a longer one there
        // ("Midnight") only pushes back the labels beside it.
        let leading = points.first().map_or(0, |p| p.label.chars().count());
        let widest = points
            .iter()
            .skip(1)
            .map(|p| p.label.chars().count())
            .max()
            .unwrap_or(0);
        let needed = float(widest.saturating_add(1)) * CHAR_WIDTH;
        let spacing = if n > 1 {
            (W - PAD_L - PAD_R) / float(n.saturating_sub(1))
        } else {
            W
        };
        #[expect(
            clippy::as_conversions,
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "labels per gap is a small positive ratio, and an f64 to usize cast saturates rather than wrapping"
        )]
        let fits = (needed / spacing.max(0.1)).ceil() as usize;
        let every = every.max(fits).max(1);
        let mut ticks: Vec<(f64, String, &'static str)> = points
            .iter()
            .enumerate()
            .filter(|(i, _)| i.checked_rem(every) == Some(0))
            .map(|(i, p)| {
                let anchor = match i {
                    0 => "start",
                    _ if i.saturating_add(every) >= n => "end",
                    _ => "middle",
                };
                (self.x(i), p.label.clone(), anchor)
            })
            .collect();
        // The ends reach a whole label inwards, the middles half of one, so a
        // middle label needs more room beside an end than between middles.
        let beside = |end: usize| (float(end) + float(widest) / 2.0 + 1.0) * CHAR_WIDTH;
        let (after_first, before_last) = (beside(leading), beside(widest));
        let (first, last) = (ticks.first().map(|t| t.0), ticks.last().map(|t| t.0));
        let clear = |x: f64| {
            first.is_none_or(|f| x - f >= after_first) && last.is_none_or(|l| l - x >= before_last)
        };
        ticks.retain(|t| t.2 != "middle" || clear(t.0));
        ticks
    }

    /// The y of `v` held inside the plot, for the band and the fitted line.
    fn clamped(self, v: f64) -> f64 {
        self.y(v.clamp(0.0, self.max))
    }
}

/// The chart.
#[component]
pub fn LineChart(
    points: Vec<Point>,
    /// A second, smoother line over the same x positions (a rolling average).
    #[props(default)]
    overlay: Vec<Option<f64>>,
    /// Draw the overlay faint, as a period to compare against.
    #[props(default)]
    faint_overlay: bool,
    /// Unit shown after the axis numbers.
    #[props(default)]
    unit: String,
    /// The series' overall shape. Given one, the chart draws a band one
    /// standard deviation either side of the average.
    #[props(default)]
    shape: Option<Shape>,
    /// Also draw the fitted line. Only for series where x is time; across
    /// weekdays or hours of the day a slope would be an artifact of the
    /// order the buckets happen to sit in.
    #[props(default)]
    trend: bool,
    /// Label every nth point along the bottom, more sparsely when the labels
    /// would touch. Zero, the default, labels the first, the middle and the
    /// last, which is all there is room for on a long series.
    #[props(default)]
    label_every: usize,
) -> Element {
    let plot = Plot::new(&points, &overlay);
    let values: Vec<Option<f64>> = points.iter().map(|p| p.value).collect();
    let line_segments = plot.segments(values.iter().copied());
    let line_dots = plot.dots(&values);
    let overlay_segments = plot.segments(overlay.iter().copied());
    let ticks = plot.ticks(&points, label_every);
    let (baseline, top, max) = (plot.y(0.0), plot.y(plot.max), plot.max);
    // The band's top, height and mean line, one standard deviation either side.
    let band = shape.map(|f| {
        let (hi, lo) = (plot.clamped(f.mean + f.sd), plot.clamped(f.mean - f.sd));
        (hi, (lo - hi).max(0.6), plot.clamped(f.mean))
    });
    let last = plot.n.saturating_sub(1);
    let trend_line = shape
        .filter(|_| trend)
        .map(|f| (plot.clamped(f.at(0)), plot.clamped(f.at(last))));

    // Key on the data so a change remounts the svg and replays the draw.
    let mut hasher = DefaultHasher::new();
    format!("{points:?}{overlay:?}{shape:?}{trend}{label_every}").hash(&mut hasher);
    let key = hasher.finish();

    rsx! {
        div { key: "{key}", class: "line-chart-frame",
            svg {
                class: "line-chart",
                view_box: "0 0 {W} {H}",
                preserve_aspect_ratio: "none",
                role: "img",
                // axis
                line { class: "chart-axis", x1: "{PAD_L}", y1: "{baseline}", x2: "{W - PAD_R}", y2: "{baseline}" }
                line { class: "chart-axis chart-axis-faint", x1: "{PAD_L}", y1: "{top}", x2: "{W - PAD_R}", y2: "{top}" }
                text { class: "chart-tick font-fixed", x: "{PAD_L - 4.0}", y: "{top + 3.0}", text_anchor: "end", "{max:.0}{unit}" }
                text { class: "chart-tick font-fixed", x: "{PAD_L - 4.0}", y: "{baseline + 3.0}", text_anchor: "end", "0" }
                for (x, label, anchor) in ticks.iter() {
                    text {
                        class: "chart-tick font-fixed",
                        x: "{x}",
                        y: "{H - 6.0}",
                        text_anchor: "{anchor}",
                        "{label}"
                    }
                }
                // Drawn first so the data reads over the top of them.
                if let Some((y, height, mean_y)) = band {
                    rect {
                        class: "chart-band",
                        x: "{PAD_L}",
                        y: "{y}",
                        width: "{W - PAD_L - PAD_R}",
                        height: "{height}",
                    }
                    line { class: "chart-mean", x1: "{PAD_L}", y1: "{mean_y}", x2: "{W - PAD_R}", y2: "{mean_y}" }
                }
                if let Some((y1, y2)) = trend_line {
                    line { class: "chart-trend", x1: "{PAD_L}", y1: "{y1}", x2: "{W - PAD_R}", y2: "{y2}" }
                }
                for seg in line_segments.iter() {
                    path { class: "chart-line", d: "{seg}", path_length: "1" }
                }
                for seg in overlay_segments.iter() {
                    path { class: if faint_overlay { "chart-line chart-overlay chart-faint" } else { "chart-line chart-overlay" }, d: "{seg}", path_length: "1" }
                }
            }
            for (left, top) in line_dots.iter() {
                span { class: "chart-dot chart-value", style: "left: {left}%; top: {top}%",
                    svg { view_box: "0 0 2 2",
                        circle { cx: "1", cy: "1", r: "1" }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn points(values: &[Option<f64>]) -> Vec<Point> {
        let point = |(i, value): (usize, &Option<f64>)| Point {
            label: format!("{i:02}/01"),
            value: *value,
        };
        values.iter().enumerate().map(point).collect()
    }

    #[test]
    fn the_plot_spans_the_padding_and_a_gap_splits_the_line() {
        let plot = Plot::new(&points(&[Some(4.0), None, Some(2.0)]), &[Some(8.0)]);
        assert_eq!(plot, Plot { n: 3, max: 8.0 });
        assert_eq!(
            (plot.x(0), plot.x(2), plot.y(0.0), plot.y(8.0)),
            (PAD_L, W - PAD_R, H - PAD_B, PAD_T)
        );
        assert_eq!((plot.clamped(-3.0), plot.clamped(20.0)), (H - PAD_B, PAD_T));
        assert_eq!(
            Plot::new(&[], &[]).max,
            1.0,
            "an empty plot still has height"
        );
        let runs = [
            Some(1.0),
            Some(2.0),
            None,
            Some(3.0),
            Some(4.0),
            None,
            Some(5.0),
        ];
        assert_eq!(plot.segments(runs).len(), 2, "a lone point draws nothing");
    }

    #[test]
    fn ticks_mark_the_ends_and_middle_or_widen_their_stride_to_fit() {
        let anchors =
            |t: Vec<(f64, String, &'static str)>| t.into_iter().map(|t| t.2).collect::<Vec<_>>();
        assert_eq!(
            anchors(Plot { n: 5, max: 1.0 }.ticks(&points(&[None; 5]), 0)),
            ["start", "middle", "end"]
        );
        let ticks = Plot { n: 40, max: 1.0 }.ticks(&points(&[None; 40]), 5);
        let gap = ticks
            .get(1)
            .zip(ticks.first())
            .map(|(b, a)| b.0 - a.0)
            .unwrap();
        assert!(
            gap >= 6.0 * CHAR_WIDTH,
            "five-character labels with room: {gap}"
        );
        assert_eq!(anchors(ticks).last(), Some(&"end"));
    }

    #[test]
    fn a_point_with_no_neighbor_shows_as_a_dot() {
        let render = |values: &[Option<f64>]| {
            let props = LineChartProps::builder().points(points(values)).build();
            let mut dom = VirtualDom::new_with_props(LineChart, props);
            dom.rebuild_in_place();
            dioxus_ssr::render(&dom)
        };
        let monday = [Some(6.0), None, None, None, None, None, None];
        let html = render(&monday);
        let plot = Plot::new(&points(&monday), &[]);
        let dot = format!(
            "left: {}%; top: {}%",
            PAD_L / W * 100.0,
            plot.y(6.0) / H * 100.0
        );
        assert_eq!(html.matches("chart-dot").count(), 1, "{html}");
        assert!(html.contains(&dot), "Monday's dot at {dot}: {html}");
        let tuesday = [Some(6.0), Some(4.0), None, None, None, None, None];
        assert!(
            !render(&tuesday).contains("chart-dot"),
            "two points draw a line, no dot"
        );
        let runs = [Some(1.0), None, Some(2.0), Some(3.0), None, Some(4.0)];
        assert_eq!(
            render(&runs).matches("chart-dot").count(),
            2,
            "each lone point between gaps"
        );
    }

    #[test]
    fn the_hours_read_midnight_then_every_fourth_that_fits() {
        let hours: Vec<Point> = (0..24)
            .map(|h| Point {
                label: crate::screens::config::rollover_label(h),
                value: None,
            })
            .collect();
        let shown: Vec<String> = Plot { n: 24, max: 1.0 }
            .ticks(&hours, 4)
            .into_iter()
            .map(|t| t.1)
            .collect();
        assert_eq!(shown, ["Midnight", "8am", "12pm", "4pm", "8pm"]);
    }

    #[test]
    fn no_bottom_label_runs_into_the_next() {
        // Where each label's text spans, from its x and anchor.
        let span = |(x, text, anchor): &(f64, String, &str)| {
            let w = float(text.chars().count()) * CHAR_WIDTH;
            match *anchor {
                "start" => (*x, x + w),
                "end" => (x - w, *x),
                _ => (x - w / 2.0, x + w / 2.0),
            }
        };
        for n in [12, 40, 50, 53] {
            let ticks = Plot { n, max: 1.0 }.ticks(&points(&vec![None; n]), 1);
            for pair in ticks.windows(2) {
                let [a, b] = pair else { continue };
                let gap = span(b).0 - span(a).1;
                assert!(gap >= CHAR_WIDTH, "{n} points: {} and {} {gap}", a.1, b.1);
            }
        }
    }
}
