//! The Themes drawer, the kit's theme sheet as a right drawer, and the light
//! and dark pair it shares with the App icon drawer. Settings' Theme row and
//! the menu's palette square both raise it, and it applies each pick and each
//! mode at once; the icon follows the theme when it matches it.

use dioxus::prelude::*;
use orangui::{
    HintDialog, HintKey, HintLine, ModeIcon, SheetFrame, SheetWide, ThemeConfig, ThemeSheet,
};

use crate::domain::preferences::{AppIcon, Preferences};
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

/// Light and dark as two squares in a drawer's header, the one `dark` names
/// lit. `on_pick` hears whether dark was picked. For a theme with no light
/// mode (`dark_only`) dark is lit and light is disabled, as the kit's pair
/// draws it.
#[component]
pub fn Modes(
    dark: bool,
    #[props(default)] dark_only: bool,
    on_pick: EventHandler<bool>,
) -> Element {
    let dark = dark || dark_only;
    rsx! {
        span { class: "modes",
            for (is_dark, label) in [(false, "Light"), (true, "Dark")] {
                button {
                    class: if dark == is_dark { "mode fill sq on" } else { "mode fill sq" },
                    r#type: "button",
                    aria_label: label,
                    "aria-pressed": if dark == is_dark { "true" } else { "false" },
                    disabled: dark_only && !is_dark,
                    onclick: move |_| on_pick.call(is_dark),
                    ModeIcon { dark: is_dark }
                }
            }
        }
    }
}

/// Why the last icon switch failed, as a red line at the top of a drawer's
/// list; nothing while `error` is `None`.
#[component]
pub fn DrawerError(error: Option<String>) -> Element {
    let Some(e) = error else {
        return rsx! {};
    };
    rsx! {
        p { class: "form-error drawer-error", role: "alert", "{e}" }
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
/// and the root persists it; the icon follows when it matches the theme, and
/// a switch that fails says why at the top of the list until one works.
#[component]
pub fn ThemeDrawer(open: Signal<bool>) -> Element {
    let hint = use_signal(|| false);
    let mut theme = use_context::<Signal<ThemeConfig>>();
    let prefs = use_prefs();
    let mut error = use_signal(|| None::<String>);
    let mut follow = move |next: &ThemeConfig| {
        error.set(follow_icon(&prefs.peek(), next).err());
    };
    let shown = theme();
    rsx! {
        SheetFrame { wide: SheetWide::Drawer,
            ThemeSheet {
                open,
                theme,
                on_save: move |next: ThemeConfig| follow(&next),
                hint: Some(hint),
                search: false,
                leading: rsx! { DrawerError { error: error() } },
                trailing: rsx! {
                    Modes {
                        dark: shown.is_dark,
                        dark_only: shown.is_dark_only(),
                        on_pick: move |is_dark| {
                            let next = ThemeConfig { name: shown.name.clone(), is_dark };
                            theme.set(next.clone());
                            follow(&next);
                        },
                    }
                },
            }
        }
        ThemeHint { open: hint }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use dioxus::core::NoOpMutations;
    use orangui::THEME_GROUPS;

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
        let host = orangui::use_dialog_host();
        use_context_provider(|| host);
        let open = use_signal(|| true);
        rsx! {
            ThemeDrawer { open }
        }
    }

    #[test]
    fn the_themes_drawer_lists_every_theme_and_lights_the_current_one_and_mode() {
        let mut dom = VirtualDom::new(OpenDrawer);
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        let themes: usize = THEME_GROUPS.iter().map(|g| g.themes.len()).sum();
        assert_eq!(html.matches("pref-row-inner").count(), themes, "{html}");
        assert_eq!(html.matches("pref-row selected").count(), 1, "{html}");
        assert!(
            html.contains(
                r#"class="pref-row selected"><div class="pref-row-inner"><span class="pref-row-name">Nord</span>"#
            ),
            "{html}"
        );
        assert!(
            html.contains(r#"class="mode fill sq on" type="button" aria-label="Dark""#),
            "{html}"
        );
        assert_eq!(
            html.matches("theme-group-label").count(),
            THEME_GROUPS.len(),
            "{html}"
        );
        assert!(html.contains("theme-swatches theme-nord-dark"), "{html}");
    }

    #[test]
    fn an_icon_failure_is_a_red_line_and_no_failure_draws_nothing() {
        let render = |error: Option<String>| {
            let mut dom = VirtualDom::new_with_props(DrawerError, DrawerErrorProps { error });
            dom.rebuild_in_place();
            dioxus_ssr::render(&dom)
        };
        let html = render(Some("icon switch refused".to_owned()));
        assert!(
            html.contains(r#"class="form-error drawer-error" role="alert">icon switch refused"#),
            "{html}"
        );
        assert_eq!(render(None), "");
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
