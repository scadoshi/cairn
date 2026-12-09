//! The small `?` square after a title or heading, which opens what that
//! screen or section shows.

use dioxus::prelude::*;

/// The `?` for `about` (read as "About {about}"), calling `onclick`.
#[component]
pub fn Help(about: String, onclick: EventHandler<()>) -> Element {
    rsx! {
        button {
            class: "help fill sq",
            r#type: "button",
            aria_label: "About {about}",
            // The kit's hint opens under the control marked as its anchor.
            "data-hint-anchor": "true",
            onclick: move |_| onclick.call(()),
            "?"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_kit_s_hint_anchors_under_it() {
        let mut dom = VirtualDom::new(|| rsx! { Help { about: "Goal", onclick: |()| {} } });
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert!(
            html.contains(r#"data-hint-anchor="true""#)
                && html.contains(r#"aria-label="About Goal""#),
            "{html}"
        );
    }
}
