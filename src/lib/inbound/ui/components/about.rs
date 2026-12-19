//! The two hints behind the menu's icon row: the "!", with a note from the
//! developer and a link to scottyfermo.com, and the "i" with the app's
//! version and a link to its changelog. Links open in the in-app browser.

use dioxus::prelude::*;
use orangui::icons::{DockIcon, INFO};
use orangui::{DialogAction, HintDialog, HintLine, MenuSquare};

use crate::inbound::ui::APP_VERSION;
use crate::inbound::ui::components::icons::BANG;

const SITE_URL: &str = "https://scottyfermo.com";

/// Cairn's changelog, which the portfolio serves; the app has no other.
const CHANGELOG_URL: &str = "https://scottyfermo.com/projects/cairn/changelog/";

/// Keeps a hint opened from the menu inside the menu drawer, 16px in from
/// its top and bottom. The menu is only as tall as its rows, so the card the
/// kit drops below the "!" would hang past its foot; this lifts it by
/// `--menu-hint-dy`, which the stylesheet applies only while the menu is
/// open. It reads the layout top, not the box, so the card's entrance motion
/// doesn't skew it, and runs for a few frames while the kit places the card.
const MENU_HINT_JS: &str = r#"
let frames = 12;
const fit = () => {
    const pop = document.querySelector('.hint-popover[data-state="open"]');
    const menu = document.querySelector('.sheet-form-side > .bottom-sheet.show');
    if (pop && menu) {
        const box = menu.getBoundingClientRect();
        const top = parseFloat(getComputedStyle(pop).top);
        const want = Math.max(box.top + 16, Math.min(top, box.bottom - 16 - pop.offsetHeight));
        pop.style.setProperty('--menu-hint-dy', `${want - top}px`);
    }
    if (--frames > 0) requestAnimationFrame(fit);
};
requestAnimationFrame(fit);
"#;

/// The "!" and the dialog it opens.
#[component]
pub fn AboutButton() -> Element {
    let mut open = use_signal(|| false);

    rsx! {
        HintDialog {
            open,
            title: "Hello!",
            actions: vec![DialogAction::Link { label: "scottyfermo.com".into(), href: SITE_URL.into() }],
            HintLine { "I made Cairn as a personal tool. My other projects are on my site." }
        }
        MenuSquare {
            label: "From the developer",
            onclick: move |()| {
                open.set(true);
                document::eval(MENU_HINT_JS);
            },
            DockIcon { path: BANG }
        }
    }
}

/// The "i" and the About dialog it opens: the version and the changelog
/// link.
#[component]
pub fn VersionButton() -> Element {
    let mut open = use_signal(|| false);

    rsx! {
        HintDialog {
            open,
            title: "About",
            actions: vec![DialogAction::Link { label: "Changelog".into(), href: CHANGELOG_URL.into() }],
            HintLine { "Version {APP_VERSION}" }
        }
        MenuSquare {
            label: "About",
            onclick: move |()| {
                open.set(true);
                document::eval(MENU_HINT_JS);
            },
            DockIcon { path: INFO }
        }
    }
}
