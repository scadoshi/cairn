//! The two dialogs behind the menu's icon row: the "!", with a note from the
//! developer and a link to scottyfermo.com, and the "i" with the app's
//! version and a link to its changelog. Links open in the in-app browser.
//!
//! Each opens centered over the menu, which stays open and blurs with the
//! screen, so closing the dialog returns to the menu.

use dioxus::prelude::*;
use orangui::icons::{DockIcon, INFO};
use orangui::{AlertDialog, DialogAction, MenuSquare};

use crate::inbound::ui::APP_VERSION;
use crate::inbound::ui::components::icons::BANG;

const SITE_URL: &str = "https://scottyfermo.com";

/// Cairn's changelog, which the portfolio serves; the app has no other.
const CHANGELOG_URL: &str = "https://scottyfermo.com/projects/cairn/changelog/";

/// The label of the button that closes either dialog.
const CLOSE: &str = "Close";

/// The "!": opens the note from the developer.
#[component]
pub fn AboutButton() -> Element {
    let mut open = use_signal(|| false);
    rsx! {
        MenuSquare {
            label: "From the developer",
            onclick: move |()| open.set(true),
            DockIcon { path: BANG }
        }
        AlertDialog {
            open,
            title: "Hello!",
            actions: vec![
                DialogAction::Dismiss(CLOSE.into()),
                DialogAction::Link { label: "scottyfermo.com".into(), href: SITE_URL.into() },
            ],
            p { "I made Cairn as a personal tool. My other projects are on my site." }
        }
    }
}

/// The "i": opens About, the version and the changelog link.
#[component]
pub fn VersionButton() -> Element {
    let mut open = use_signal(|| false);
    rsx! {
        MenuSquare {
            label: "About",
            onclick: move |()| open.set(true),
            DockIcon { path: INFO }
        }
        AlertDialog {
            open,
            title: "About",
            actions: vec![
                DialogAction::Dismiss(CLOSE.into()),
                DialogAction::Link { label: "Changelog".into(), href: CHANGELOG_URL.into() },
            ],
            p { "Version {APP_VERSION}" }
        }
    }
}
