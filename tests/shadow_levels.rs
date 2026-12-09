//! Feed plus floating chrome: content sits flat on the page, and only what floats over it (the
//! header once content runs under it, the dock's buttons, the drawers) casts the three-layer shadow.

/// The body of the top-level rule for `selector` in Cairn's own stylesheet.
fn rule(selector: &str) -> &'static str {
    let css = include_str!("../assets/main.css");
    css.split_once(&format!("\n{selector} {{\n"))
        .and_then(|(_, rest)| rest.split_once("\n}"))
        .map_or("", |(body, _)| body)
}

#[test]
fn every_floating_surface_casts_the_float_shadow() {
    for floating in [
        ".float",
        ".bar.floating",
        ".action-dock-btn",
        ".sheet-form-drawer > .bottom-sheet",
    ] {
        let body = rule(floating);
        assert!(
            body.contains("box-shadow: var(--float-shadow);"),
            "{floating} floats: {body:?}"
        );
    }
}
