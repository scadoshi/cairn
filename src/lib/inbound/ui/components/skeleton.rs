//! Skeletons for the two screens that read the store before they can draw:
//! every section of the loaded screen, in place, built from the kit's shapes.
//! No words show: each label, heading and figure is a ghost line as wide as
//! the text it stands for, and each button is its own box with its label
//! hidden, in the button's own fill.

use dioxus::prelude::*;
use orangui::{GhostText, HeatGhost, Skeleton, SkeletonBar};

use crate::inbound::ui::components::heatmap::WEEKS;

/// A figure's ghost, as wide as a four-digit one with its comma.
const FIGURE: u16 = 5;

/// A year section's heading ("2026, day 343").
const YEAR_TITLE: u16 = 13;

/// The line under the heatmap ("1,234 logged, 120 of 371 days").
const HEAT_CAPTION: u16 = 29;

/// The trend chart's note over the line ("Each day of the last 60").
const CHART_NOTE: u16 = 24;

/// The Danger zone's line, as it wraps beside Delete on a phone.
const DANGER_LINES: [u16; 2] = [26, 22];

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

/// The step row with its four buttons empty.
#[component]
fn SkeletonSteps() -> Element {
    rsx! {
        div { class: "steps",
            for i in 0..4 {
                button { key: "{i}", class: "fill sq ghost-box", r#type: "button", disabled: true }
            }
        }
    }
}

/// A row of choice buttons, each the real button's box with its label hidden.
#[component]
fn SkeletonOpts(labels: Vec<&'static str>) -> Element {
    rsx! {
        div { class: "opts",
            for label in labels {
                button { key: "{label}", class: "opt fill sq ghost-box", r#type: "button", disabled: true, "{label}" }
            }
        }
    }
}

/// A feed section's heading, `chars` wide, with its `?` as a shape.
#[component]
fn SkeletonHeading(chars: u16) -> Element {
    rsx! {
        div { class: "h",
            h2 { GhostText { chars } }
            button { class: "help fill sq ghost-box", r#type: "button", disabled: true }
        }
    }
}

/// One of Home's counter sections before the list is read.
#[component]
pub fn CounterSkeleton() -> Element {
    rsx! {
        Skeleton { label: "Loading counters", class: "item",
            div { class: "h",
                h2 { GhostText { chars: 12 } }
                button { class: "btn-icon fill sq ghost-box", r#type: "button", disabled: true }
            }
            SkeletonRows { labels: vec!["lifetime", "this year", "today"] }
            SkeletonSteps {}
        }
    }
}

/// The counter screen before its counter is read: every section it always
/// draws, top to bottom. The goal's section shows only for a counter with a
/// goal, which is not known yet, so it has no ghost.
#[component]
pub fn CounterScreenSkeleton() -> Element {
    rsx! {
        div { class: "feed",
            Skeleton { label: "Loading counter", class: "item",
                div { class: "odometer",
                    b { GhostText { chars: FIGURE } }
                    span { class: "small muted", GhostText { chars: chars("lifetime") } }
                }
                SkeletonRows { labels: vec!["this month", "this week", "today"] }
                SkeletonSteps {}
            }
            Skeleton { label: "Loading every day", class: "item",
                SkeletonHeading { chars: chars("Every day") }
                HeatGhost { columns: WEEKS + 1 }
                p { class: "small muted heat-caption", GhostText { chars: HEAT_CAPTION } }
            }
            Skeleton { label: "Loading this year", class: "item",
                SkeletonHeading { chars: YEAR_TITLE }
                SkeletonRows { labels: vec!["total", "per day", "projected"] }
            }
            Skeleton { label: "Loading trends", class: "item",
                SkeletonHeading { chars: chars("Trends") }
                SkeletonOpts { labels: vec!["This week", "60 days", "Weeks", "Months", "Weekday", "Hour"] }
                p { class: "small muted chart-note", GhostText { chars: CHART_NOTE } }
                SkeletonBar { class: "line-chart" }
            }
            Skeleton { label: "Loading bests", class: "item",
                SkeletonHeading { chars: chars("Bests") }
                SkeletonOpts { labels: vec!["Day", "Week", "Month"] }
                SkeletonRows { labels: vec!["total", "when"] }
            }
            Skeleton { label: "Loading habit", class: "item",
                SkeletonHeading { chars: chars("Habit") }
                SkeletonRows { labels: vec!["streak", "longest streak", "consistency", "last logged"] }
            }
            Skeleton { label: "Loading years", class: "item",
                SkeletonHeading { chars: chars("By year") }
                table { class: "year-table",
                    thead {
                        tr {
                            for head in ["Year", "Total", "Per day", "Active"] {
                                th { key: "{head}", GhostText { chars: chars(head) } }
                            }
                        }
                    }
                    tbody {
                        tr {
                            for width in [4, FIGURE, 3, 7] {
                                td { GhostText { chars: width } }
                            }
                        }
                    }
                }
            }
            Skeleton { label: "Loading danger zone", class: "item",
                h2 { GhostText { chars: chars("Danger zone") } }
                div { class: "danger-row",
                    p { class: "muted",
                        for width in DANGER_LINES {
                            GhostText { chars: width }
                            br {}
                        }
                    }
                    button { class: "fill sq danger-btn ghost-box", r#type: "button", disabled: true, "Delete" }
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
            7,
            "a name and three labels and figures: {html}"
        );
        assert_eq!(
            html.matches("ghost-box").count(),
            5,
            "the pencil and four empty steps: {html}"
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
            8,
            "top, every day, year, trends, bests, habit, years, danger zone: {html}"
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
            html.matches(r#"class="help fill sq ghost-box""#).count(),
            6,
            "each heading's ? as a shape: {html}"
        );
        assert_eq!(
            html.matches(r#"class="opt fill sq ghost-box""#).count(),
            9,
            "the six trends and three bests: {html}"
        );
        assert!(
            html.contains(r#"class="fill sq danger-btn ghost-box""#),
            "Delete in its own red: {html}"
        );
    }
}
