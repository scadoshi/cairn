//! A choice as the kit's separate chips, the current one lit in the accent
//! and announced as pressed: every picker on Settings and the counter form's
//! grids.

use dioxus::prelude::*;
use orangui::Chip;

/// One kit chip per value in `all` inside an element of `class`, lit
/// where `on` holds, each calling `set` with its value.
///
/// # Errors
///
/// Dioxus's render error, when the markup fails to build.
pub fn choices<T: Copy + 'static>(
    class: &'static str,
    all: impl IntoIterator<Item = T>,
    on: impl Fn(T) -> bool,
    label: impl Fn(T) -> String,
    set: impl FnMut(T) + Clone + 'static,
) -> Element {
    rsx! {
        div { class,
            for v in all {
                Chip {
                    selected: on(v),
                    toggle: true,
                    onclick: {
                        let mut set = set.clone();
                        move |_| set(v)
                    },
                    {label(v)}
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

    #[test]
    fn the_current_option_is_lit_and_pressed() {
        let lit = render(|| choices("opts", ["Day"], |_| true, str::to_owned, |_| {}));
        assert!(
            lit.contains(r#"class="chip selected""#) && lit.contains(r#"aria-pressed="true""#),
            "{lit}"
        );
        let off = render(|| choices("opts", ["Day"], |_| false, str::to_owned, |_| {}));
        assert!(
            !off.contains("selected") && off.contains(r#"aria-pressed="false""#),
            "{off}"
        );
    }
}
