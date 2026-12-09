//! The main menu, a right drawer behind the header's menu square: Home and
//! every counter as rows in Home's order, the one on view lit, over a row of
//! icon squares for Settings, the developer's "!", About and the themes. The
//! link for the screen on view is hidden (Home, Settings); a counter's own
//! row stays, lit.
//!
//! The open state is app-wide ([`MenuOpen`], provided at the root), so a tap
//! on an entry only navigates: the header then closes the drawer over the
//! new screen.

use dioxus::prelude::*;
use orangui::icons::{COG, DockIcon};
use orangui::{BottomSheet, PaletteIcon, SheetFrame, SheetWide};

use crate::domain::counter::CounterId;
use crate::inbound::ui::components::about::{AboutButton, VersionButton};
use crate::inbound::ui::components::theme_sheet::ThemeSheetOpen;
use crate::inbound::ui::router::Route;
use crate::inbound::ui::{self, StoreVersion, use_prefs, use_store};

/// The counter whose row is lit: the one whose screen `route` is.
pub const fn lit_counter(route: &Route) -> Option<CounterId> {
    match route {
        Route::CounterScreen { id } => Some(CounterId(*id)),
        Route::Home {} | Route::Config {} => None,
    }
}

/// Whether the main menu is open, shared by the header on every screen.
/// Provided once at the app root so the drawer outlives the screen it was
/// opened on and its close slide plays over the next one.
#[derive(Debug, Clone, Copy)]
pub struct MenuOpen(pub Signal<bool>);

/// The menu drawer, open while `open` is.
#[component]
pub fn Menu(open: Signal<bool>, route: Route) -> Element {
    let on_home = route == Route::Home {};
    let on_settings = route == Route::Config {};
    rsx! {
        SheetFrame { wide: SheetWide::Drawer,
            BottomSheet { open, title: "Menu", closable: true,
                nav { class: "menu-rows",
                    if !on_home {
                        HomeRow {}
                    }
                    CounterRows { open, route }
                }
                div { class: "menu-icons",
                    if !on_settings {
                        SettingsIcon {}
                    }
                    AboutButton {}
                    VersionButton {}
                    ThemeButton { open }
                }
            }
        }
    }
}

/// Every counter as a row in Home's order, or one error line when the store
/// cannot list them.
#[component]
fn CounterRows(open: Signal<bool>, route: Route) -> Element {
    let store = use_store();
    let prefs = use_prefs();
    // Read so a new, renamed or deleted counter re-renders the rows.
    let _ = use_context::<StoreVersion>().0.read();
    let counters = match store.list_counters() {
        Ok(counters) => ui::ordered(&counters, &store, prefs().counter_order, ui::shown_day()),
        Err(e) => {
            return rsx! {
                p { class: "message-error", "{e}" }
            };
        }
    };
    let lit = lit_counter(&route);
    rsx! {
        for counter in counters {
            CounterRow {
                key: "counter-{counter.id}",
                id: counter.id,
                name: counter.name.to_string(),
                lit: lit == Some(counter.id),
                open,
            }
        }
    }
}

/// One counter's row, lit while its screen is on view. A tap pushes the
/// counter's screen; on that screen it closes the menu instead.
#[component]
fn CounterRow(id: CounterId, name: String, lit: bool, mut open: Signal<bool>) -> Element {
    let route: Route = use_route();
    let nav = use_navigator();
    rsx! {
        button {
            class: if lit { "menu-row fill sq on" } else { "menu-row fill sq" },
            r#type: "button",
            onclick: move |_| {
                let target = Route::CounterScreen { id: id.0 };
                if target == route {
                    open.set(false);
                } else {
                    nav.push(target);
                }
            },
            span { "{name}" }
        }
    }
}

/// The row back to Home, on every other screen.
#[component]
fn HomeRow() -> Element {
    let nav = use_navigator();
    rsx! {
        button {
            class: "menu-row fill sq",
            r#type: "button",
            onclick: move |_| {
                nav.push(Route::Home {});
            },
            span { "Home" }
        }
    }
}

/// The Settings square, on every other screen.
#[component]
fn SettingsIcon() -> Element {
    let nav = use_navigator();
    rsx! {
        button {
            class: "nav-sq fill sq",
            r#type: "button",
            aria_label: "Settings",
            onclick: move |_| {
                nav.push(Route::Config {});
            },
            DockIcon { path: COG }
        }
    }
}

/// The palette: closes the menu and opens the themes drawer. `t` presses it, opening the
/// sheet on its search field.
#[component]
fn ThemeButton(open: Signal<bool>) -> Element {
    let mut sheet_open = use_context::<ThemeSheetOpen>().0;
    let mut open = open;
    rsx! {
        button {
            class: "nav-sq fill sq",
            r#type: "button",
            aria_label: "Theme",
            "data-action": orangui::THEMES_ACTION,
            onclick: move |_| {
                open.set(false);
                sheet_open.set(true);
            },
            PaletteIcon {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn t_finds_the_palette() {
        fn app() -> Element {
            use_context_provider(|| ThemeSheetOpen(Signal::new(false)));
            let open = use_signal(|| false);
            rsx! { ThemeButton { open } }
        }
        let mut dom = VirtualDom::new(app);
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains(r#"data-action="themes""#), "{html}");
    }

    #[test]
    fn a_counters_screen_lights_the_counter_and_not_home() {
        let route = Route::CounterScreen { id: 1 };
        assert_eq!(lit_counter(&route), Some(CounterId(1)));
        assert_eq!(lit_counter(&Route::Home {}), None);
    }
}
