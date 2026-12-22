//! One radius: every surface you act on is the 14px squircle, `var(--sq)`. A smaller control
//! takes the kit's sm height and its 10px corner (14/36 of the height), and every corner is
//! multiplied by the kit's `--corner-scale`, so it cuts as deep where squircles fall back to round. The icon tile and the
//! confetti, sparks and popper bits keep their own shapes, as does the Pulse ring, whose squircle is
//! concentric with the phone's screen. A meter is a bar, not a control, so its 10px height takes a
//! 4px corner off the scale.

mod common;

use common::{rules, value};

/// Rules whose shape is no surface, each keeping its own radius.
const OUT_OF_SCOPE: [&str; 5] = [
    ".app-icon-tile",
    ".levelup-spark",
    ".confetti-piece",
    ".popper-bit",
    ".pulse-ring",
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

/// The corner each control height of the kit's scale takes: 14/36 of the height, 14px at most.
const SCALE: [(&str, u32); 3] = [
    ("var(--control-sm)", 10),
    ("var(--control-md)", 14),
    ("var(--control-lg)", 14),
];

#[test]
fn every_corner_follows_the_kit_scale_and_its_corner_scale() {
    for r in rules() {
        let Some(sq) = value(&r.body, "--sq") else {
            continue;
        };
        // Scaled down where squircles fall back to round corners (iOS), as the kit's are.
        let px = sq
            .strip_prefix("calc(")
            .and_then(|v| v.strip_suffix("px * var(--corner-scale, 1))"))
            .and_then(|v| v.parse::<u32>().ok());
        let Some(px) = px else {
            panic!("{}: --sq {sq} does not take --corner-scale", r.selector);
        };
        assert!(px <= 14, "{}: --sq {px}px is over 14px", r.selector);
        // The one bar with a corner of its own.
        if r.selector == ".meter" && px == 4 {
            continue;
        }
        if let Some(height) = value(&r.body, "height") {
            let corner = SCALE
                .iter()
                .find(|(token, _)| *token == height)
                .map(|(_, c)| *c);
            assert_eq!(
                corner,
                Some(px),
                "{}: a {height} control takes the scale's height and corner",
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
