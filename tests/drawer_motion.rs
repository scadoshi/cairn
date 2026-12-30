//! How Cairn's drawers come and go.

const MAIN: &str = include_str!("../assets/main.css");

/// The selectors of every rule in `css` that names a drawer or its backdrop and sets a
/// transition.
fn moving(css: &str) -> Vec<&str> {
    css.split('}')
        .filter_map(|rule| rule.rsplit_once('{'))
        .filter(|(_, body)| body.contains("transition:"))
        .map(|(head, _)| head.rsplit("*/").next().unwrap_or(head))
        .flat_map(|head| head.split(",\n"))
        .map(str::trim)
        .filter(|one| one.contains("> .bottom-sheet") || one.starts_with(".sheet-backdrop"))
        .collect()
}

#[test]
fn reduced_motion_stills_every_drawer_that_slides_and_the_dimmed_page() {
    let (before, rest) = MAIN
        .split_once("@media (prefers-reduced-motion: reduce) {\n    .sheet-form-drawer")
        .expect("the drawers' reduced motion rule");
    let still = rest.split_once('}').expect("a closed rule").0;
    assert!(still.contains("transition: none;"), "{still}");
    let slides = moving(before);
    assert!(slides.len() >= 4, "the drawers' slides: {slides:?}");
    for one in slides
        .into_iter()
        .chain([".sheet-backdrop", ".sheet-backdrop.show"])
    {
        let one = one.trim_start_matches(".sheet-form-drawer");
        assert!(
            still.contains(&format!("{one},")) || still.contains(&format!("{one} {{")),
            "{one} still moves under reduced motion"
        );
    }
}
