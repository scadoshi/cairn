//! Skeletons for the two screens that read the store before they can draw:
//! the same elements as the loaded screen, in place, with every figure and
//! name a bone of its own size and the step buttons blank. Static words (row
//! labels, headings) stay, since they say nothing that has not loaded.

use dioxus::prelude::*;

/// A placeholder figure, sized like a four-digit one.
const FIGURE: &str = "0,000";

/// Label and count rows with bones for figures.
#[component]
pub fn SkeletonRows(labels: Vec<&'static str>) -> Element {
    rsx! {
        div { class: "stats skel", aria_hidden: "true",
            for label in labels {
                span { class: "muted", "{label}" }
                b { "{FIGURE}" }
            }
        }
    }
}

/// The step row with its four buttons blank.
#[component]
pub fn SkeletonSteps() -> Element {
    rsx! {
        div { class: "steps skel", aria_hidden: "true",
            for i in 0..4 {
                button { key: "{i}", class: "fill sq", r#type: "button", disabled: true }
            }
        }
    }
}

/// One of Home's counter sections before the list is read.
#[component]
pub fn CounterSkeleton() -> Element {
    rsx! {
        section { class: "item skel", aria_hidden: "true",
            div { class: "h", h2 { span { class: "bone", "Counter name" } } }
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
        div { class: "feed", aria_busy: "true",
            section { class: "item skel",
                div { class: "odometer",
                    b { "{FIGURE}" }
                    span { class: "small muted", "lifetime" }
                }
                SkeletonRows { labels: vec!["this month", "this week", "today"] }
                SkeletonSteps {}
            }
            section { class: "item skel",
                div { class: "h", h2 { "Every day" } }
                div { class: "bone heat-bone" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_skeleton_shows_no_figure_or_name_as_text_a_reader_gets() {
        fn app() -> Element {
            rsx! { CounterSkeleton {} }
        }
        let mut dom = VirtualDom::new(app);
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains(r#"aria-hidden="true""#), "{html}");
        assert_eq!(
            html.matches("disabled").count(),
            4,
            "four blank steps: {html}"
        );
    }
}
