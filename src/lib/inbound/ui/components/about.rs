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

/// Places a hint opened from the menu inside the menu drawer, 16px in from
/// its edges, its foot 16px over the drawer's. It measures the card and the
/// drawer once the card is in the page and sets `--menu-hint-top` on the card,
/// which the stylesheet keeps hidden until then, so the card shows only where
/// it ends. A card taller than the drawer's room sets `--menu-hint-room`,
/// which the drawer takes as its least height while the card is up.
const MENU_HINT_JS: &str = r#"
let frames = 30;
const fit = () => {
    const pop = document.querySelector('.hint-popover[data-state="open"]');
    const menu = document.querySelector('.sheet-form-side > .bottom-sheet.show:has(.menu-drawer-body)');
    if (!pop || !menu) {
        if (--frames > 0) requestAnimationFrame(fit);
        return;
    }
    const box = menu.getBoundingClientRect();
    const h = pop.offsetHeight;
    const room = h + 32;
    document.documentElement.style.setProperty('--menu-hint-room', `${room}px`);
    const foot = box.top + Math.max(box.height, room);
    pop.style.setProperty('--menu-hint-top', `${foot - 16 - h}px`);
    pop.setAttribute('data-menu-placed', '');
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
