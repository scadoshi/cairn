//! A horizontal bar: a fill against the bar's full length, with an optional
//! dashed stretch for where the fill is headed and a mark across it. The fill
//! eases to a new value.

use dioxus::prelude::*;

/// `fraction` of the bar as a CSS percentage, held to the bar.
pub fn percent(fraction: f64) -> f64 {
    fraction.clamp(0.0, 1.0) * 100.0
}

/// The bar. `fill`, `ghost` and `mark` are shares of its length; `class` picks
/// the fill's color.
#[component]
pub fn Meter(
    fill: f64,
    class: &'static str,
    #[props(default)] ghost: Option<f64>,
    #[props(default)] mark: Option<f64>,
) -> Element {
    let filled = percent(fill);
    let headed = ghost.map(percent).filter(|to| *to > filled);
    rsx! {
        div { class: "meter {class}", "aria-hidden": "true",
            if let Some(to) = headed {
                div { class: "meter-ghost", style: "width: {to}%" }
            }
            div {
                class: if filled > 0.0 { "meter-fill" } else { "meter-fill meter-empty" },
                style: "width: {filled}%",
            }
            if let Some(at) = mark.map(percent) {
                div { class: "meter-mark", style: "left: {at}%" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fill_class(fill: f64) -> String {
        let html = dioxus_ssr::render_element(rsx! {
            Meter { fill, class: "meter-progress" }
        });
        let (_, rest) = html.split_once(r#"class="meter-fill"#).unwrap();
        rest.split('"').next().unwrap().trim().to_owned()
    }

    #[test]
    fn only_a_bar_with_nothing_in_it_is_empty() {
        assert_eq!(fill_class(0.0), "meter-empty");
        for fill in [1.0 / 10_000.0, 1.0 / 41.0, 0.5, 1.0] {
            assert_eq!(fill_class(fill), "", "{fill}");
        }
    }
}
