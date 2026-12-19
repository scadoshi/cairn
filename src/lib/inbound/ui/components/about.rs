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
/// which the stylesheet keeps hidden until `data-menu-placed`, so the card
/// shows only where it ends.
///
/// A card taller than the drawer's room (the "!" with no counters) needs the
/// drawer to grow. The drawer's least height eases up first, on the drawers'
/// curve, and the card shows once it has; when the card is gone it eases back
/// down. Nothing in the drawer moves in one frame. The state lives on
/// `window` so a hint opened mid-ease takes over from the height it finds.
const MENU_HINT_JS: &str = r#"
const S = window.__cairnMenuHint || (window.__cairnMenuHint = { gen: 0, anim: null, base: 0 });
const gen = ++S.gen;
const still = matchMedia('(prefers-reduced-motion: reduce)').matches;
const sheet = () => document.querySelector('.sheet-form-side > .bottom-sheet:has(.menu-drawer-body)');
const ease = (menu, to, ms, done) => {
    const from = menu.getBoundingClientRect().height;
    if (S.anim) { S.anim.cancel(); S.anim = null; }
    menu.style.minHeight = to == null ? '' : `${to}px`;
    const end = menu.getBoundingClientRect().height;
    if (still || Math.abs(end - from) < 0.5) { done(); return; }
    const anim = menu.animate([{ minHeight: `${from}px` }, { minHeight: `${end}px` }],
        { duration: ms, easing: 'cubic-bezier(0.2, 0.8, 0.3, 1)' });
    S.anim = anim;
    anim.onfinish = () => { if (S.anim === anim) S.anim = null; done(); };
};
const watch = () => {
    if (gen !== S.gen) return;
    const menu = sheet();
    if (!menu) return;
    if (!menu.classList.contains('show')) {
        setTimeout(() => {
            if (gen !== S.gen || menu.classList.contains('show')) return;
            if (S.anim) { S.anim.cancel(); S.anim = null; }
            menu.style.minHeight = '';
        }, 260);
        return;
    }
    if (document.querySelector('.hint-popover')) { requestAnimationFrame(watch); return; }
    if (menu.style.minHeight) ease(menu, null, 180, () => {});
};
let frames = 30;
const fit = () => {
    if (gen !== S.gen) return;
    const pop = document.querySelector('.hint-popover[data-state="open"]');
    const menu = sheet();
    if (!pop || !menu || !menu.classList.contains('show')) {
        if (--frames > 0) requestAnimationFrame(fit);
        return;
    }
    const box = menu.getBoundingClientRect();
    if (!S.anim && !menu.style.minHeight) S.base = box.height;
    const h = pop.offsetHeight;
    const room = h + 32;
    const tall = room > S.base;
    pop.style.setProperty('--menu-hint-top', `${box.top + Math.max(S.base, room) - 16 - h}px`);
    const show = () => {
        if (gen === S.gen && pop.isConnected && pop.dataset.state === 'open') {
            pop.setAttribute('data-menu-placed', '');
        }
    };
    if (tall) ease(menu, room, 240, show);
    else if (menu.style.minHeight) ease(menu, null, 180, show);
    else show();
    requestAnimationFrame(watch);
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
