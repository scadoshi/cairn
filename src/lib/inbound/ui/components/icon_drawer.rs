//! The App icon drawer: Match theme first, then every theme as a row with the
//! icon drawn in it, and light or dark for the icon in the header. The pick
//! and the mode are held until Save, which switches the icon.

use dioxus::prelude::*;
use orangui::{
    ActionDock, DockAction, DockPlace, HintDialog, HintKey, HintLine, SheetFrame, SheetWide,
    ThemeConfig, ThemeSheet, icons,
};

use crate::domain::preferences::AppIcon;
use crate::inbound::ui::components::theme_drawer::{DrawerError, Modes};
use crate::inbound::ui::screens::home::LOGO_CAIRN;
use crate::inbound::ui::use_prefs;
use crate::outbound::app_icon;
use crate::screens::draft::Draft;

/// An icon pick: the theme it is drawn in, `None` for Match theme, and
/// whether it is the theme's dark palette.
type Pick = (Option<String>, bool);

/// The pick a light or dark tap makes: the same theme in that mode, or none
/// while Match theme is lit, since that draws in the theme's own mode.
fn mode_pick(shown: &Pick, is_dark: bool) -> Option<Pick> {
    shown.0.clone().map(|name| (Some(name), is_dark))
}

/// What the App icon row's ? and the drawer's ? say.
#[component]
pub fn IconHint(open: Signal<bool>) -> Element {
    rsx! {
        HintDialog { open, title: "App icon",
            HintLine { "The icon on your home screen, in any theme's colors" }
            HintLine { HintKey { "Match theme" } " keeps it in your theme as you change it" }
        }
    }
}

/// The drawer, open while `open` is. `icon` is the icon on the home screen,
/// which Save writes. A save that fails keeps the drawer open with why at
/// the top of the list.
#[component]
pub fn IconDrawer(mut open: Signal<bool>, mut icon: Signal<ThemeConfig>) -> Element {
    let hint = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);
    let theme = use_context::<Signal<ThemeConfig>>();
    let mut prefs = use_prefs();
    let saved = move || -> Pick {
        let shown = icon();
        let name = (prefs().app_icon == AppIcon::Picked).then_some(shown.name);
        (name, shown.is_dark)
    };
    let mut model = use_signal(|| Draft::new(saved()));

    // Every open starts from the icon actually showing.
    use_effect(move || {
        if open() {
            error.set(None);
            icon.set(app_icon::current());
            model.write().open(saved());
        }
    });

    let save = move |()| {
        let Some((name, is_dark)) = model.peek().save() else {
            open.set(false);
            return;
        };
        let next = match &name {
            None => theme(),
            Some(name) => ThemeConfig {
                name: name.clone(),
                is_dark,
            },
        };
        match app_icon::show(&next) {
            Ok(()) => {
                icon.set(next);
                prefs.write().app_icon = if name.is_none() {
                    AppIcon::MatchesTheme
                } else {
                    AppIcon::Picked
                };
                model.write().open((name, is_dark));
                error.set(None);
                open.set(false);
            }
            Err(e) => error.set(Some(e)),
        }
    };

    let (name, dark) = model.read().shown().clone();
    let matching = name.is_none();
    // The pick as the sheet lights it: Match theme is a name no row has.
    let lit = |(name, is_dark): Pick| ThemeConfig {
        name: name.unwrap_or_default(),
        is_dark,
    };
    let mut held = use_signal(|| lit(model.peek().shown().clone()));
    use_effect(move || held.set(lit(model.read().shown().clone())));
    let shown = theme();
    rsx! {
        SheetFrame { wide: SheetWide::Drawer,
            ThemeSheet {
                open,
                theme: held,
                on_save: move |t: ThemeConfig| model.write().pick((Some(t.name), t.is_dark)),
                hint: Some(hint),
                search: false,
                title: "App icon",
                trailing: rsx! {
                    // Match theme draws in the theme's own mode, so the pair
                    // shows the theme's and leaves it alone.
                    Modes {
                        dark: if matching { shown.is_dark } else { dark },
                        dark_only: if matching { shown.is_dark_only() } else { held().is_dark_only() },
                        on_pick: move |is_dark| {
                            let next = mode_pick(model.peek().shown(), is_dark);
                            if let Some(next) = next {
                                model.write().pick(next);
                            }
                        },
                    }
                },
                thumb: |_: ThemeConfig| rsx! { IconTile {} },
                leading: rsx! {
                    DrawerError { error: error() }
                    button {
                        r#type: "button",
                        class: if matching { "pref-row selected" } else { "pref-row" },
                        onclick: move |_| model.write().pick((None, dark)),
                        div { class: "pref-row-inner",
                            span { "Match theme" }
                            div { class: "theme-thumb {shown.css_class()}", IconTile {} }
                        }
                    }
                },
                ActionDock { place: DockPlace::Sheet,
                    DockAction {
                        label: "Save",
                        icon: icons::CHECK,
                        disabled: !model.read().can_save(),
                        onclick: save,
                    }
                }
            }
        }
        IconHint { open: hint }
    }
}

/// The app icon in the theme its row's class names.
#[component]
fn IconTile() -> Element {
    rsx! {
        span { class: "app-icon-tile", pre { "{LOGO_CAIRN.trim_end()}" } }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::preferences::Preferences;

    #[component]
    fn OpenDrawer() -> Element {
        use_context_provider(|| Signal::new(ThemeConfig::default()));
        use_context_provider(|| {
            Signal::new(Preferences {
                app_icon: AppIcon::MatchesTheme,
                ..Preferences::default()
            })
        });
        let host = orangui::use_dialog_host();
        use_context_provider(|| host);
        let open = use_signal(|| true);
        let icon = use_signal(ThemeConfig::default);
        rsx! {
            IconDrawer { open, icon }
        }
    }

    #[test]
    fn a_mode_tap_keeps_the_theme_and_does_nothing_under_match_theme() {
        let nord = (Some("nord".to_owned()), true);
        assert_eq!(
            mode_pick(&nord, false),
            Some((Some("nord".to_owned()), false))
        );
        assert_eq!(
            mode_pick(&(None, true), false),
            None,
            "Match theme leaves the mode alone"
        );
    }

    #[test]
    fn match_theme_comes_first_and_is_lit_when_the_icon_follows_the_theme() {
        let mut dom = VirtualDom::new(OpenDrawer);
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        let first = html
            .split_once(r#"class="pref-row"#)
            .map(|(_, rest)| rest)
            .unwrap();
        assert!(
            first.starts_with(r#" selected"><div class="pref-row-inner"><span>Match theme</span>"#),
            "{html}"
        );
        assert_eq!(html.matches("pref-row selected").count(), 1, "{html}");
        assert!(html.contains("app-icon-tile"), "{html}");
        assert!(html.contains(r#"aria-label="Save""#), "{html}");
    }
}
