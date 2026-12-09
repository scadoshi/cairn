//! The App icon drawer: Match theme first, then every theme as a row with the
//! icon drawn in it, and light or dark for the icon in the header. The pick
//! and the mode are held until Save, which switches the icon.

use dioxus::prelude::*;
use dioxus_primitives::toast::{ToastOptions, use_toast};
use orangui::{
    ActionDock, BottomSheet, DockAction, DockPlace, HintDialog, HintKey, HintLine, SheetFrame,
    SheetWide, ThemeConfig, icons,
};

use crate::domain::preferences::AppIcon;
use crate::inbound::ui::components::theme_drawer::{Modes, ThemeGroups, ThemeRow, Thumb};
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
/// which Save writes.
#[component]
pub fn IconDrawer(mut open: Signal<bool>, mut icon: Signal<ThemeConfig>) -> Element {
    let hint = use_signal(|| false);
    let toast = use_toast();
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
            }
            Err(e) => toast.error(e, ToastOptions::default()),
        }
        open.set(false);
    };

    let (name, dark) = model.read().shown().clone();
    let matching = name.is_none();
    rsx! {
        SheetFrame { wide: SheetWide::Drawer,
            BottomSheet {
                open,
                title: "App icon",
                hint: Some(hint),
                on_dismiss: move |()| open.set(false),
                closable: true,
                trailing: rsx! {
                    // Match theme draws in the theme's own mode, so the pair
                    // shows the theme's and leaves it alone.
                    Modes {
                        dark: if matching { theme().is_dark } else { dark },
                        on_pick: move |is_dark| {
                            let next = mode_pick(model.peek().shown(), is_dark);
                            if let Some(next) = next {
                                model.write().pick(next);
                            }
                        },
                    }
                },
                div { class: "tlist",
                    ThemeRow {
                        label: "Match theme",
                        tile: theme(),
                        thumb: Thumb::Icon,
                        on: matching,
                        onclick: move |()| model.write().pick((None, dark)),
                    }
                    ThemeGroups {
                        current: name,
                        dark,
                        thumb: Thumb::Icon,
                        on_pick: move |picked| model.write().pick((Some(picked), dark)),
                    }
                }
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
        let mut dom = VirtualDom::new(|| rsx! { orangui::ToastStack { OpenDrawer {} } });
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        let first = html
            .split_once("trow fill sq")
            .map(|(_, rest)| rest)
            .unwrap();
        assert!(
            first.starts_with(r#" on" type="button" aria-pressed="true"><span>Match theme</span>"#),
            "{html}"
        );
        assert_eq!(html.matches("trow fill sq on").count(), 1, "{html}");
        assert!(html.contains("app-icon-tile"), "{html}");
        assert!(html.contains(r#"aria-label="Save""#), "{html}");
    }
}
