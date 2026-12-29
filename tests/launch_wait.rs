//! The page shows once it stands where it will stay: the typeface, the status bar's room and the
//! page's full height are in, and the dock hasn't eased on the way.

mod common;

use common::{rules, value};

const LAUNCH_JS: &str = include_str!("../assets/launch.js");

#[test]
fn the_page_waits_for_its_full_height_after_the_status_bars_room() {
    assert!(
        LAUNCH_JS.contains("if (window.innerHeight < root.clientHeight) return;"),
        "iOS shows less of the page than it lays out until the window settles"
    );
    assert!(
        LAUNCH_JS.contains("Promise.all([faces, inset.then(full)]).then(show, show);"),
        "the height is checked after the room arrives, and both before the page shows"
    );
}

#[test]
fn the_dock_does_not_ease_while_the_page_waits() {
    let still = rules().into_iter().any(|r| {
        r.selector.trim() == ".launching .action-dock"
            && value(&r.body, "transition").as_deref() == Some("none")
    });
    assert!(still, "the dock goes to its place at once, out of sight");
}
