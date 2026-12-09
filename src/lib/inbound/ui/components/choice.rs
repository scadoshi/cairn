//! A choice as separate squircle buttons, the current one lit: the trend and
//! best pickers on the counter screen.

use dioxus::prelude::*;

/// One option: lit when `on`, calling `onclick` when pressed.
#[component]
pub fn Opt(label: String, on: bool, onclick: EventHandler<()>) -> Element {
    rsx! {
        button {
            class: if on { "opt fill sq on" } else { "opt fill sq" },
            r#type: "button",
            "aria-pressed": if on { "true" } else { "false" },
            onclick: move |_| onclick.call(()),
            "{label}"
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
    fn the_current_option_is_lit_and_pressed() {
        let lit = render(|| rsx! { Opt { label: "Day", on: true, onclick: |()| {} } });
        assert!(
            lit.contains("opt fill sq on") && lit.contains(r#"aria-pressed="true""#),
            "{lit}"
        );
        let off = render(|| rsx! { Opt { label: "Day", on: false, onclick: |()| {} } });
        assert!(
            !off.contains(" on\"") && off.contains(r#"aria-pressed="false""#),
            "{off}"
        );
    }
}
