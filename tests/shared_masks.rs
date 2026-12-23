//! A mask never shares its rule between an element and a `::before`: the build's minifier drops
//! the element's selector from such a rule, and the shape it cuts goes with it.

mod common;

use common::rules;

#[test]
fn a_mask_is_on_elements_or_on_their_pseudo_elements_not_both() {
    let mixed: Vec<String> = rules()
        .into_iter()
        .filter(|r| r.body.contains("mask-image"))
        .map(|r| r.selector)
        .filter(|s| s.contains("::") && s.split(", ").any(|part| !part.contains("::")))
        .collect();
    assert!(mixed.is_empty(), "{mixed:?}");
}
