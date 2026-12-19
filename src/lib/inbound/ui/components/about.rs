//! The two hints behind the menu's icon row: the "!", with a note from the
//! developer and a link to scottyfermo.com, and the "i" with the app's
//! version and a link to its changelog. Links open in the in-app browser.
//!
//! A tap on either square closes the menu and opens its hint on its own, a
//! card where the menu was, never a card inside the menu. The hints live at
//! the app root ([`MenuHintDialogs`]), so they outlast the menu they came
//! from and closing one returns to the screen.

use dioxus::dioxus_core::spawn_forever;
use dioxus::prelude::*;
use orangui::icons::{DockIcon, INFO};
use orangui::{DialogAction, HintDialog, HintLine, MenuSquare};

use crate::inbound::ui::APP_VERSION;
use crate::inbound::ui::components::icons::BANG;

const SITE_URL: &str = "https://scottyfermo.com";

/// Cairn's changelog, which the portfolio serves; the app has no other.
const CHANGELOG_URL: &str = "https://scottyfermo.com/projects/cairn/changelog/";

/// Whether each menu hint is open, provided at the root so the menu's squares
/// and the root's [`MenuHintDialogs`] share them.
#[derive(Debug, Clone, Copy)]
pub struct MenuHints {
    /// The "!" hint, from the developer.
    pub about: Signal<bool>,
    /// The "i" hint, the version and the changelog.
    pub version: Signal<bool>,
}

/// Provides [`MenuHints`] to the tree below. Call once at the app root.
pub fn use_menu_hints() {
    use_context_provider(|| MenuHints {
        about: Signal::new(false),
        version: Signal::new(false),
    });
}

/// Holds off stray taps from a quick second tap on the "!" or "i": every
/// tap is dropped from the tap until the card opens (the menu's slide, at
/// most a second) and for the card's first 400ms. So none lands on the
/// screen under the closing menu, and none on the card, whose link can sit
/// right where the square was tapped. Installed once; each tap re-arms it.
const TAP_HOLD_JS: &str = r"
const G = window.__cairnMenuHintGuard || (window.__cairnMenuHintGuard = { until: 0 });
G.until = performance.now() + 1000;
if (!G.on) {
    G.on = true;
    const drop = (e) => {
        if (performance.now() >= G.until) return;
        e.preventDefault();
        e.stopImmediatePropagation();
    };
    for (const kind of ['pointerdown', 'pointerup', 'mousedown', 'mouseup', 'click']) {
        addEventListener(kind, drop, true);
    }
}
";

/// Starts the card's 400ms, ending the hold [`TAP_HOLD_JS`] set.
const TAP_OPENED_JS: &str = r"
const G = window.__cairnMenuHintGuard;
if (G) G.until = performance.now() + 400;
";

/// Answers once the menu has slid away: when its slide ends, at once when
/// it is already gone or motion is reduced, and after 320ms at the latest.
const MENU_GONE_JS: &str = r"
const sheet = document.querySelector('.sheet-form-side > .bottom-sheet:has(.menu-drawer-body)');
let sent = false;
const go = () => { if (!sent) { sent = true; dioxus.send(true); } };
if (!sheet || matchMedia('(prefers-reduced-motion: reduce)').matches
    || getComputedStyle(sheet).visibility === 'hidden') {
    go();
} else {
    sheet.addEventListener('transitionend', (e) => {
        if (e.target === sheet && e.propertyName === 'transform') go();
    });
    setTimeout(go, 320);
}
";

/// Closes the menu and opens `hint` in its place once the menu has slid
/// away, so the card never shows over the menu. The wait runs outside the
/// menu's scope, which the close may unmount.
fn open_from_menu(mut menu: Signal<bool>, mut hint: Signal<bool>) {
    menu.set(false);
    document::eval(TAP_HOLD_JS);
    spawn_forever(async move {
        let mut gone = document::eval(MENU_GONE_JS);
        let _ = gone.recv::<bool>().await;
        hint.set(true);
        document::eval(TAP_OPENED_JS);
    });
}

/// Both menu hints. Rendered at the app root, beside the dialog host, so
/// they stay open after the menu closes. Each body carries a hidden
/// `menu-hint` mark, which the stylesheet places them by.
#[component]
pub fn MenuHintDialogs() -> Element {
    let MenuHints { about, version } = use_context::<MenuHints>();
    rsx! {
        HintDialog {
            open: about,
            title: "Hello!",
            actions: vec![DialogAction::Link { label: "scottyfermo.com".into(), href: SITE_URL.into() }],
            span { class: "menu-hint", hidden: true }
            HintLine { "I made Cairn as a personal tool. My other projects are on my site." }
        }
        HintDialog {
            open: version,
            title: "About",
            actions: vec![DialogAction::Link { label: "Changelog".into(), href: CHANGELOG_URL.into() }],
            span { class: "menu-hint", hidden: true }
            HintLine { "Version {APP_VERSION}" }
        }
    }
}

/// The "!": closes the menu and opens the note from the developer.
#[component]
pub fn AboutButton(menu: Signal<bool>) -> Element {
    let hint = use_context::<MenuHints>().about;
    rsx! {
        MenuSquare {
            label: "From the developer",
            onclick: move |()| open_from_menu(menu, hint),
            DockIcon { path: BANG }
        }
    }
}

/// The "i": closes the menu and opens About, the version and the changelog
/// link.
#[component]
pub fn VersionButton(menu: Signal<bool>) -> Element {
    let hint = use_context::<MenuHints>().version;
    rsx! {
        MenuSquare {
            label: "About",
            onclick: move |()| open_from_menu(menu, hint),
            DockIcon { path: INFO }
        }
    }
}
