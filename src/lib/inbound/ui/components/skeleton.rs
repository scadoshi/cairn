//! Skeletons for the two screens that read the store before they can draw:
//! every section of the loaded screen, in place, built from the kit's shapes.
//! No words show: each label, heading and figure is a ghost line as wide as
//! the text it stands for, and each button or chip is the kit control's own
//! box, drawn as a plain shape that does nothing.

use dioxus::prelude::*;
use orangui::{GhostText, HeatGhost, Skeleton, SkeletonBar};

use crate::domain::counter::rings::Ring;
use crate::domain::preferences::RingShape;
use crate::inbound::ui::components::heatmap::WEEKS;
use crate::inbound::ui::components::progress_rings::ProgressRings;
use crate::inbound::ui::components::ring_stats::SHOWN;

/// A figure's ghost, as wide as a four-digit one with its comma.
const FIGURE: u16 = 5;

/// A ring's key and the gap after it, in characters of the label it leads.
const RING_KEY: u16 = 2;

/// A year's heading ("2026").
const YEAR_TITLE: u16 = 4;

/// The line under the heatmap ("140 of 174 days this year").
const HEAT_CAPTION: u16 = 25;

/// The line under the year's bar ("12.7/day so far").
const YEAR_CAPTION: u16 = 15;

/// The width of `text` in characters, for a ghost that stands in for it.
fn chars(text: &str) -> u16 {
    u16::try_from(text.chars().count()).unwrap_or(u16::MAX)
}

/// Label and count rows, the label and the figure each a ghost line; the
/// label's as wide as the word it stands for.
#[component]
pub fn SkeletonRows(labels: Vec<&'static str>) -> Element {
    rsx! {
        div { class: "stats", aria_hidden: "true",
            for label in labels {
                span { class: "muted", GhostText { chars: chars(label) } }
                b { GhostText { chars: FIGURE } }
            }
        }
    }
}

/// Home's top figures as ghosts: each column's label over its figure.
#[component]
pub fn SkeletonFigures(labels: Vec<&'static str>) -> Element {
    rsx! {
        div { class: "ring-figures dash-figures", aria_hidden: "true",
            for label in labels {
                div { class: "ring-figure",
                    span { class: "small muted", GhostText { chars: chars(label) } }
                    b { GhostText { chars: FIGURE } }
                }
            }
        }
    }
}

/// The step row with its four kit buttons as empty boxes.
#[component]
fn SkeletonSteps() -> Element {
    rsx! {
        div { class: "steps",
            for i in 0..4 {
                span { key: "{i}", class: "btn-action ghost-box" }
            }
        }
    }
}

/// A row of choices, each the kit chip's box around a ghost as wide as its
/// label, which the box hides.
#[component]
fn SkeletonOpts(labels: Vec<&'static str>) -> Element {
    rsx! {
        div { class: "opts",
            for label in labels {
                span { key: "{label}", class: "chip ghost-box", GhostText { chars: chars(label) } }
            }
        }
    }
}

/// A feed section's heading, `chars` wide, with the kit's `?` as a shape.
#[component]
fn SkeletonHeading(chars: u16) -> Element {
    rsx! {
        div { class: "h",
            h2 { GhostText { chars } }
            span { class: "info-button ghost-box" }
        }
    }
}

/// A goal's chips, each the read-only chip's box around a ghost as wide as a
/// usual one's words, in the chip's own tone.
#[component]
fn SkeletonChips() -> Element {
    rsx! {
        div { class: "chips",
            span { class: "stat-chip stat-chip-info ghost-box", GhostText { chars: chars("100/day") } }
            span { class: "stat-chip stat-chip-info ghost-box", GhostText { chars: chars("36.5k/year") } }
            span { class: "stat-chip stat-chip-progress ghost-box", GhostText { chars: chars("40 to go") } }
        }
    }
}

/// A goal's rings with nothing filled, in `shape`, beside the figures' ghosts.
#[component]
fn SkeletonRings(shape: RingShape) -> Element {
    let rings = SHOWN.map(|period| Ring {
        period,
        count: 0,
        target: 1,
    });
    let labels = SHOWN
        .map(|period| chars(period.label()).saturating_add(RING_KEY))
        .into_iter()
        .chain([chars("lifetime")]);
    rsx! {
        div { class: "ring-stats",
            ProgressRings { rings: rings.to_vec(), shape }
            div { class: "ring-figures ring-grid",
                for (i , label) in labels.enumerate() {
                    div { key: "{i}", class: "ring-figure",
                        span { class: "small muted", GhostText { chars: label } }
                        b { GhostText { chars: FIGURE } }
                    }
                }
            }
        }
    }
}

/// One of Home's counter sections before the list is read, as tall as a
/// counter with a goal. One without a goal has no chips or rings, so it is
/// shorter than this. `shape` is the outline the rings are set to.
#[component]
pub fn CounterSkeleton(#[props(default)] shape: RingShape) -> Element {
    rsx! {
        Skeleton { label: "Loading counters", class: "item",
            div { class: "h",
                h2 { GhostText { chars: 12 } }
                span { class: "btn-action btn-icon ghost-box" }
                span { class: "btn-action btn-icon ghost-box" }
            }
            SkeletonChips {}
            SkeletonRings { shape }
            SkeletonSteps {}
        }
    }
}

/// The counter screen before its counter is read: every section it always
/// draws, top to bottom. The goal's chips and rings show only for a counter
/// with a goal, and the years only from the second, neither known yet.
#[component]
pub fn CounterScreenSkeleton() -> Element {
    rsx! {
        div { class: "feed",
            Skeleton { label: "Loading counter", class: "item",
                div { class: "odometer",
                    b { GhostText { chars: FIGURE } }
                    span { class: "small muted", GhostText { chars: chars("since 07/01/26") } }
                }
                SkeletonFigures { labels: vec!["today", "month", "year"] }
                SkeletonSteps {}
            }
            Skeleton { label: "Loading every day", class: "item",
                SkeletonHeading { chars: chars("Every day") }
                HeatGhost { columns: WEEKS + 1 }
                p { class: "small muted heat-caption", GhostText { chars: HEAT_CAPTION } }
            }
            Skeleton { label: "Loading this year", class: "item",
                SkeletonHeading { chars: YEAR_TITLE }
                SkeletonBar { class: "meter" }
                p { class: "small muted meter-caption", GhostText { chars: YEAR_CAPTION } }
            }
            Skeleton { label: "Loading trends", class: "item",
                SkeletonHeading { chars: chars("Trends") }
                SkeletonOpts { labels: vec!["This week", "60 days", "Weeks", "Months", "Weekday", "Hour"] }
                SkeletonBar { class: "line-chart" }
                div { class: "chart-opts" }
            }
            Skeleton { label: "Loading bests", class: "item",
                SkeletonHeading { chars: chars("Bests") }
                div { class: "meter-rows", aria_hidden: "true",
                    for label in ["Day", "Week", "Month", "Streak"] {
                        span { key: "{label}", class: "muted", GhostText { chars: chars(label) } }
                        SkeletonBar { class: "meter" }
                        span { class: "meter-figure", GhostText { chars: FIGURE } }
                        span { class: "small muted meter-under" }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(app: fn() -> Element) -> String {
        let mut dom = VirtualDom::new(app);
        dom.rebuild_in_place();
        dioxus_ssr::render(&dom)
    }

    /// The words a skeleton shows: its text with every ghost box (whose label
    /// the kit hides) cut out and every tag dropped.
    fn shown_words(html: &str) -> String {
        let mut shown = String::new();
        let mut rest = html;
        while let Some(at) = rest.find("ghost-box") {
            let (before, after) = rest.split_at(at);
            shown.push_str(before);
            rest = after.split_once("</button>").map_or("", |(_, tail)| tail);
        }
        shown.push_str(rest);
        let mut words = String::new();
        let mut in_tag = false;
        for c in shown.chars() {
            match c {
                '<' => in_tag = true,
                '>' => in_tag = false,
                c if !in_tag => words.push(c),
                _ => {}
            }
        }
        words.trim().to_owned()
    }

    #[test]
    fn a_counter_skeleton_is_one_loading_region_with_ghosts_and_empty_steps() {
        let html = render(|| rsx! { CounterSkeleton {} });
        assert!(
            html.contains(r#"role="status""#) && html.contains(r#"aria-label="Loading counters""#),
            "a reader hears it is loading: {html}"
        );
        assert_eq!(
            html.matches("ghost-text").count(),
            12,
            "a name, three chips, and four labels and figures: {html}"
        );
        assert_eq!(
            html.matches("ghost-box").count(),
            9,
            "the pencil, Open, three chips and four empty steps: {html}"
        );
        assert_eq!(
            html.matches("stat-chip ").count(),
            3,
            "the goal's chips, in their own box: {html}"
        );
        assert_eq!(
            html.matches("ring-track").count(),
            3,
            "today, month and year: {html}"
        );
        assert_eq!(
            html.matches("ring-empty").count(),
            html.matches("ring-fill").count(),
            "no ring shows a count: {html}"
        );
        assert_eq!(
            html.matches(r#"class="ring-figure""#).count(),
            4,
            "the three periods and lifetime: {html}"
        );
    }

    #[test]
    fn no_skeleton_shows_a_word() {
        let apps: [fn() -> Element; 3] = [
            || rsx! { CounterSkeleton {} },
            || rsx! { CounterScreenSkeleton {} },
            || rsx! { SkeletonRows { labels: vec!["logged today", "goals met"] } },
        ];
        for app in apps {
            let html = render(app);
            assert_eq!(shown_words(&html), "", "{html}");
        }
    }

    #[test]
    fn a_label_s_ghost_is_as_wide_as_the_label() {
        let html = render(|| rsx! { SkeletonRows { labels: vec!["logged today"] } });
        assert!(html.contains("width: 12ch"), "{html}");
    }

    #[test]
    fn the_counter_screen_skeleton_ghosts_every_section_it_always_draws() {
        let html = render(|| rsx! { CounterScreenSkeleton {} });
        assert_eq!(
            html.matches(r#"role="status""#).count(),
            5,
            "top, every day, year, trends, bests: {html}"
        );
        assert!(
            html.contains("heat-plot"),
            "the grid's own empty shape: {html}"
        );
        assert!(
            html.contains("skeleton-bar line-chart"),
            "the chart's box: {html}"
        );
        assert_eq!(
            html.matches(r#"class="info-button ghost-box""#).count(),
            4,
            "each heading's ? as a shape: {html}"
        );
        assert_eq!(
            html.matches(r#"class="chip ghost-box""#).count(),
            6,
            "the six trends: {html}"
        );
        assert!(
            !html.contains("danger"),
            "Delete lives in the header's dots, so no Danger zone: {html}"
        );
    }
}
