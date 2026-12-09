//! One radius: every surface you act on is the 14px squircle, `var(--sq)`. Small things redefine
//! `--sq` to half their height so the corner never passes the middle. The icon tile and the
//! confetti, sparks and popper bits keep their own shapes; the Pulse ring takes the squircle.

mod common;

use common::{rules, value};

/// Rules whose shape is no surface, each keeping its own radius.
const OUT_OF_SCOPE: [&str; 4] = [
    ".app-icon-tile",
    ".levelup-spark",
    ".confetti-piece",
    ".popper-bit",
];

#[test]
fn no_rule_sets_a_radius_of_its_own() {
    let own: Vec<String> = rules()
        .into_iter()
        .filter_map(|r| {
            let radius = value(&r.body, "border-radius")?;
            (radius != "var(--sq)" && !OUT_OF_SCOPE.contains(&r.selector.as_str()))
                .then(|| format!("{} {{ border-radius: {radius} }}", r.selector))
        })
        .collect();
    assert!(
        own.is_empty(),
        "radii outside the rule:\n{}",
        own.join("\n")
    );
}

#[test]
fn a_smaller_corner_is_half_the_height() {
    for r in rules() {
        let (Some(sq), Some(height)) = (value(&r.body, "--sq"), value(&r.body, "height")) else {
            continue;
        };
        let px = |v: &str| v.trim_end_matches("px").parse::<u32>().ok();
        if let (Some(sq), Some(height)) = (px(&sq), px(&height))
            && sq < 14
        {
            assert_eq!(
                sq * 2,
                height,
                "{}: --sq {sq}px on a {height}px box",
                r.selector
            );
        }
    }
}

#[test]
fn cairn_keeps_no_corner_tokens_of_the_old_kit() {
    for token in [
        "--card-radius",
        "--card-inset",
        "--nested-radius",
        "--chip-radius",
        "--panel-radius",
    ] {
        assert!(
            !common::CSS.contains(token),
            "the squircle stands in for {token}"
        );
    }
}
