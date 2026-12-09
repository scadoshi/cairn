//! Skeletons for the two screens that read the store before they can draw:
//! the same elements as the loaded screen, in place, built from the kit's
//! shapes. Every figure and name is a ghost line of its own width and the step
//! buttons are their own boxes with nothing in them. Static words (row labels,
//! headings) stay, since they say nothing that has not loaded.

use dioxus::prelude::*;
use orangui::{GhostText, HeatGhost, Skeleton};

use crate::inbound::ui::components::heatmap::WEEKS;

/// A figure's ghost, as wide as a four-digit one with its comma.
const FIGURE: u16 = 5;

/// Label and count rows with a ghost for each figure.
#[component]
pub fn SkeletonRows(labels: Vec<&'static str>) -> Element {
    rsx! {
        div { class: "stats", aria_hidden: "true",
            for label in labels {
                span { class: "muted", "{label}" }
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

/// The counter screen before its counter is read: the lifetime figure, the
/// periods, the steps and the heatmap's block.
#[component]
pub fn CounterScreenSkeleton() -> Element {
    rsx! {
        div { class: "feed",
            Skeleton { label: "Loading counter", class: "item",
                div { class: "odometer",
                    b { GhostText { chars: FIGURE } }
                    span { class: "small muted", "lifetime" }
                }
                SkeletonRows { labels: vec!["this month", "this week", "today"] }
                SkeletonSteps {}
            }
            Skeleton { label: "Loading every day", class: "item",
                div { class: "h",
                    h2 { "Every day" }
                    button { class: "help fill sq ghost-box", r#type: "button", disabled: true }
                }
                HeatGhost { columns: WEEKS + 1 }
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

    #[test]
    fn a_counter_skeleton_is_one_loading_region_with_ghosts_and_empty_steps() {
        let html = render(|| rsx! { CounterSkeleton {} });
        assert!(
            html.contains(r#"role="status""#) && html.contains(r#"aria-label="Loading counters""#),
            "a reader hears it is loading: {html}"
        );
        assert_eq!(
            html.matches("ghost-text").count(),
            4,
            "a name and three figures: {html}"
        );
        assert_eq!(
            html.matches("ghost-box").count(),
            5,
            "the pencil and four empty steps: {html}"
        );
    }

    #[test]
    fn the_counter_screen_skeleton_holds_the_heatmap_s_place() {
        let html = render(|| rsx! { CounterScreenSkeleton {} });
        assert!(
            html.contains("heat-plot"),
            "the grid's own empty shape: {html}"
        );
        assert_eq!(html.matches(r#"role="status""#).count(), 2, "{html}");
        assert!(
            html.contains(r#"class="help fill sq ghost-box""#),
            "the section's ? as a shape: {html}"
        );
    }
}
