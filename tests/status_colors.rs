//! Status colors mean an outcome. Decoration draws from the palette slots. Every
//! status reference in the stylesheet must be one of these selectors: an
//! error line, or a ring that reached its target. Nothing is red at rest; a confirm dialog's red button is the
//! kit's.

const ALLOWED: [&str; 2] = [".form-error", ".ring-met"];

#[test]
fn status_colors_only_where_they_mean_something() {
    let offenders: Vec<String> = orangui::status_uses(include_str!("../assets/main.css"))
        .into_iter()
        .filter(|u| !ALLOWED.contains(&u.selector.as_str()))
        .map(|u| format!("{} uses {}", u.selector, u.variable))
        .collect();
    assert!(
        offenders.is_empty(),
        "status colors used as decoration (move to a --palette-N slot, or add the selector to ALLOWED if it marks an outcome):\n  {}",
        offenders.join("\n  ")
    );
}
