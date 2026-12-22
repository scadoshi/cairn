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
            div { class: "meter-fill", style: "width: {filled}%" }
            if let Some(at) = mark.map(percent) {
                div { class: "meter-mark", style: "left: {at}%" }
            }
        }
    }
}
