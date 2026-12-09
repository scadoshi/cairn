//! Status colors mean an outcome. Decoration draws from the palette slots. Every
//! status reference in the stylesheet must be one of these selectors: an
//! error line, and the red buttons that delete: the Danger zone's and a
//! confirm dialog's.

const ALLOWED: [&str; 3] = [
    ".form-error",
    ".danger-btn",
    ".alert-dialog .alert-dialog-action-danger",
];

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
