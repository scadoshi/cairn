//! The Themes drawer and the pieces it shares with the App icon drawer: a
//! theme row with its thumbnail, the theme groups as rows, and the light and
//! dark pair in the drawer's header. Settings' Theme row and the menu's
//! palette square both raise the Themes drawer, which applies each pick and
//! each mode at once; the icon follows the theme when it matches it.

use dioxus::prelude::*;
use dioxus_primitives::toast::{ToastOptions, use_toast};
use orangui::{
    BottomSheet, HintDialog, HintKey, HintLine, ModeIcon, SheetFrame, SheetWide, THEME_GROUPS,
    ThemeConfig, display_theme_name,
};

use crate::domain::preferences::{AppIcon, Preferences};
use crate::inbound::ui::screens::home::LOGO_CAIRN;
use crate::inbound::ui::use_prefs;
use crate::outbound::app_icon;

/// Whether the Themes drawer is up. Provided at the root so the menu, which
/// folds as it raises the drawer, and Settings both reach it.
#[derive(Debug, Clone, Copy)]
pub struct ThemeDrawerOpen(pub Signal<bool>);

/// Provides [`ThemeDrawerOpen`] to the tree below and returns its signal, the
/// one the root hands [`ThemeDrawer`]. The signal is made once, so the
/// drawer and everything that reaches for the context share it across the
/// root's re-renders.
pub fn use_theme_drawer_open() -> Signal<bool> {
    use_context_provider(|| ThemeDrawerOpen(Signal::new(false))).0
}

/// Redraws the home-screen icon in `kept` when the icon follows the theme.
/// The icon now shown, or `None` when the icon keeps its own look.
///
/// # Errors
///
/// The platform's message when the icon could not be switched.
pub fn follow_icon(prefs: &Preferences, kept: &ThemeConfig) -> Result<Option<ThemeConfig>, String> {
    if prefs.app_icon != AppIcon::MatchesTheme {
        return Ok(None);
    }
    app_icon::show(kept).map(|()| Some(kept.clone()))
}

/// What a theme row shows at its right edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Thumb {
    /// The theme's palette as dots on its own background.
    Swatches,
    /// The app icon drawn in the theme.
    Icon,
}

/// One theme as a row: its name left, `thumb` drawn in `tile` right, lit
/// when `on`.
#[component]
pub fn ThemeRow(
    label: String,
    tile: ThemeConfig,
    thumb: Thumb,
    on: bool,
    onclick: EventHandler<()>,
) -> Element {
    let class = tile.css_class();
    rsx! {
        button {
            class: if on { "trow fill sq on" } else { "trow fill sq" },
            r#type: "button",
            "aria-pressed": if on { "true" } else { "false" },
            onclick: move |_| onclick.call(()),
            span { "{label}" }
            match thumb {
                Thumb::Swatches => rsx! {
                    span { class: "sw {class}",
                        for n in 1..=6 {
                            i { style: "background: var(--palette-{n})" }
                        }
                    }
                },
                Thumb::Icon => rsx! {
                    span { class: "app-icon-tile {class}", pre { "{LOGO_CAIRN.trim_end()}" } }
                },
            }
        }
    }
}

/// Every theme group: its name, then a [`ThemeRow`] per theme in `dark` or
/// light, the one named `current` lit. `on_pick` hears the theme's name.
#[component]
pub fn ThemeGroups(
    current: Option<String>,
    dark: bool,
    thumb: Thumb,
    on_pick: EventHandler<String>,
) -> Element {
    rsx! {
        for group in THEME_GROUPS {
            p { class: "glabel small muted", "{group.label}" }
            for t in group.themes.iter().copied() {
                ThemeRow {
                    label: display_theme_name(t),
                    tile: ThemeConfig { name: t.to_owned(), is_dark: dark },
                    thumb,
                    on: current.as_deref() == Some(t),
                    onclick: move |()| on_pick.call(t.to_owned()),
                }
            }
        }
    }
}

/// Light and dark as two squares in a drawer's header, the one `dark` names
/// lit. `on_pick` hears whether dark was picked.
#[component]
pub fn Modes(dark: bool, on_pick: EventHandler<bool>) -> Element {
    rsx! {
        span { class: "modes",
            for (is_dark, label) in [(false, "Light"), (true, "Dark")] {
                button {
                    class: if dark == is_dark { "mode fill sq on" } else { "mode fill sq" },
                    r#type: "button",
                    aria_label: label,
                    "aria-pressed": if dark == is_dark { "true" } else { "false" },
                    onclick: move |_| on_pick.call(is_dark),
                    ModeIcon { dark: is_dark }
                }
            }
        }
    }
}

/// What the Theme row's ? and the Themes drawer's ? say.
#[component]
pub fn ThemeHint(open: Signal<bool>) -> Element {
    rsx! {
        HintDialog { open, title: "Theme",
            HintLine { "The app's palette. It changes as you tap" }
            HintLine { "The last four are color blind modes" }
            HintLine { HintKey { ModeIcon { dark: false } } " " HintKey { ModeIcon { dark: true } } " switch between the theme's two palettes" }
        }
    }
}

/// The Themes drawer over the app's theme: a pick or a mode applies at once
/// and the root persists it; the icon follows when it matches the theme.
#[component]
pub fn ThemeDrawer(open: Signal<bool>) -> Element {
    let hint = use_signal(|| false);
    let mut theme = use_context::<Signal<ThemeConfig>>();
    let prefs = use_prefs();
    let toast = use_toast();
    let mut apply = move |next: ThemeConfig| {
        theme.set(next.clone());
        if let Err(e) = follow_icon(&prefs.peek(), &next) {
            toast.error(e, ToastOptions::default());
        }
    };
    let shown = theme();
    let name = shown.name.clone();
    rsx! {
        SheetFrame { wide: SheetWide::Drawer,
            BottomSheet {
                open,
                title: "Themes",
                hint: Some(hint),
                closable: true,
                trailing: rsx! {
                    Modes {
                        dark: shown.is_dark,
                        on_pick: move |is_dark| apply(ThemeConfig { name: name.clone(), is_dark }),
                    }
                },
                div { class: "tlist",
                    ThemeGroups {
                        current: Some(shown.name.clone()),
                        dark: shown.is_dark,
                        thumb: Thumb::Swatches,
                        on_pick: move |name| apply(ThemeConfig { name, is_dark: shown.is_dark }),
                    }
                }
            }
        }
        ThemeHint { open: hint }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use dioxus::core::NoOpMutations;

    use super::*;

    thread_local! {
        /// What each render of `Drawer` saw: the signal handed down as a prop
        /// beside the one read from the context.
        static SEEN: RefCell<Vec<(Signal<bool>, Signal<bool>)>> = const { RefCell::new(Vec::new()) };
    }

    /// Stands in for the root: provides the open state, hands it down as the
    /// drawer's prop, and re-renders when `tick` moves, as the root does when
    /// the shown theme changes.
    #[component]
    fn Root() -> Element {
        let open = use_theme_drawer_open();
        let tick = use_context_provider(|| Signal::new(0u32));
        rsx! {
            Drawer { open, tick: tick() }
        }
    }

    /// Stands in for the menu and the drawer together: the menu writes the
    /// context's signal, the drawer reads its prop.
    #[component]
    fn Drawer(open: Signal<bool>, tick: u32) -> Element {
        let _ = tick;
        let from_context = use_context::<ThemeDrawerOpen>().0;
        SEEN.with(|seen| seen.borrow_mut().push((open, from_context)));
        rsx! {}
    }

    /// The Themes drawer, open, inside what it reads.
    #[component]
    fn OpenDrawer() -> Element {
        use_context_provider(|| {
            Signal::new(ThemeConfig {
                name: "nord".to_owned(),
                is_dark: true,
            })
        });
        use_context_provider(|| Signal::new(Preferences::default()));
        let open = use_signal(|| true);
        rsx! {
            ThemeDrawer { open }
        }
    }

    #[test]
    fn the_themes_drawer_lists_every_theme_and_lights_the_current_one_and_mode() {
        let mut dom = VirtualDom::new(|| rsx! { orangui::ToastStack { OpenDrawer {} } });
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        let themes: usize = THEME_GROUPS.iter().map(|g| g.themes.len()).sum();
        assert_eq!(html.matches("trow fill sq").count(), themes, "{html}");
        assert_eq!(html.matches("trow fill sq on").count(), 1, "{html}");
        assert!(
            html.contains(
                r#"class="trow fill sq on" type="button" aria-pressed="true"><span>Nord</span>"#
            ),
            "{html}"
        );
        assert!(
            html.contains(r#"class="mode fill sq on" type="button" aria-label="Dark""#),
            "{html}"
        );
        assert_eq!(html.matches("glabel").count(), THEME_GROUPS.len(), "{html}");
        assert!(html.contains("sw theme-nord-dark"), "{html}");
    }

    #[test]
    fn the_drawer_prop_and_the_context_stay_one_signal_across_root_rerenders() {
        let mut dom = VirtualDom::new(Root);
        dom.rebuild_in_place();
        for _ in 0..2 {
            dom.in_scope(ScopeId::APP, || {
                let mut tick = consume_context::<Signal<u32>>();
                tick.with_mut(|n| *n = n.wrapping_add(1));
            });
            dom.render_immediate(&mut NoOpMutations);
        }

        let seen = SEEN.with(|seen| seen.borrow().clone());
        assert!(seen.len() >= 3, "renders seen: {}", seen.len());
        let first = seen[0].1;
        for (i, (prop, from_context)) in seen.iter().enumerate() {
            assert_eq!(
                *prop, first,
                "render {i}: the drawer's prop is a fresh signal"
            );
            assert_eq!(*from_context, first, "render {i}: the context moved");
        }
    }
}
