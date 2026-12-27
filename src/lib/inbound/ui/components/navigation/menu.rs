//! The main menu, a right drawer behind the header's menu square:
//! every counter as a row in Home's order, the one on view lit, over a row of
//! icon squares for Home, Settings, the developer's "!", About and the themes.
//! Every row and square shows on every screen; the one for the screen on
//! view is lit.
//!
//! The open state is app-wide ([`MenuOpen`], provided at the root), so a tap
//! on an entry only navigates: the header then closes the drawer over the
//! new screen.

use dioxus::prelude::*;
use orangui::icons::{COG, DockIcon, HOUSE};
use orangui::{MenuDrawer, MenuRow, MenuSquare, PaletteIcon};

use crate::domain::counter::CounterId;
use crate::inbound::ui::components::about::{AboutButton, VersionButton};
use crate::inbound::ui::components::theme_drawer::ThemeDrawerOpen;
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

/// Keeps the lit row in the menu's view. Run while the menu is shut (once its
/// slide away is over, 260ms on), it sets the rows to where they open: the top
/// when no row is lit or the lit one shows there, else the lit row centered. Run while it
/// shows, it moves them only if the lit row is out of view, so a list the
/// user is scrolling stays put.
const LIT_ROW_JS: &str = r#"
const sheet = document.querySelector('.sheet-form-side > .bottom-sheet:has(.menu-drawer-body)');
const fix = () => {
    const rows = sheet && sheet.querySelector('.menu-rows');
    if (!rows) return;
    const lit = rows.querySelector('[aria-current="page"]');
    const room = rows.clientHeight;
    const fade = 24;
    let at = 0;
    let h = 0;
    if (lit) {
        at = lit.getBoundingClientRect().top - rows.getBoundingClientRect().top + rows.scrollTop;
        h = lit.offsetHeight;
    }
    if (sheet.classList.contains('show')) {
        const top = at - rows.scrollTop;
        if (!lit || (top >= 0 && top + h <= room)) return;
    }
    let want = lit && at + h > room - fade ? at - (room - h) / 2 : 0;
    want = Math.max(0, Math.min(want, rows.scrollHeight - room));
    if (Math.abs(rows.scrollTop - want) > 0.5) rows.scrollTop = want;
};
if (sheet && sheet.classList.contains('show')) fix();
else setTimeout(fix, 260);
"#;

/// The menu drawer, open while `open` is.
#[component]
pub fn Menu(open: Signal<bool>, route: Route) -> Element {
    let on_home = route == Route::Home {};
    let on_settings = route == Route::Config {};
    // Each open and close, and each new screen, keeps the lit row in view.
    use_effect(use_reactive!(|route| {
        let _ = (open(), route);
        document::eval(LIT_ROW_JS);
    }));
    rsx! {
        MenuDrawer { open,
            icons: rsx! {
                HomeIcon { lit: on_home, open }
                SettingsIcon { lit: on_settings, open }
                AboutButton {}
                VersionButton {}
                ThemeButton { open }
            },
            CounterRows { open, route }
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
        MenuRow {
            label: name,
            lit,
            onclick: move |()| {
                let target = Route::CounterScreen { id: id.0 };
                if target == route {
                    open.set(false);
                } else {
                    nav.push(target);
                }
            },
        }
    }
}

/// The Home square, lit on Home, where a tap only closes the menu.
#[component]
fn HomeIcon(lit: bool, mut open: Signal<bool>) -> Element {
    let nav = use_navigator();
    rsx! {
        MenuSquare {
            label: "Home",
            lit,
            onclick: move |()| {
                if lit {
                    open.set(false);
                } else {
                    nav.push(Route::Home {});
                }
            },
            DockIcon { path: HOUSE }
        }
    }
}

/// The Settings square, lit on Settings, where a tap only closes the menu.
#[component]
fn SettingsIcon(lit: bool, mut open: Signal<bool>) -> Element {
    let nav = use_navigator();
    rsx! {
        MenuSquare {
            label: "Settings",
            lit,
            onclick: move |()| {
                if lit {
                    open.set(false);
                } else {
                    nav.push(Route::Config {});
                }
            },
            DockIcon { path: COG }
        }
    }
}

/// The palette: closes the menu and opens the Themes drawer. `t` presses it.
#[component]
fn ThemeButton(open: Signal<bool>) -> Element {
    let mut drawer_open = use_context::<ThemeDrawerOpen>().0;
    let mut open = open;
    rsx! {
        MenuSquare {
            label: "Theme",
            action: orangui::THEMES_ACTION,
            onclick: move |()| {
                open.set(false);
                drawer_open.set(true);
            },
            PaletteIcon {}
        }
    }
}

#[cfg(test)]
mod tests {
    use std::any::Any;
    use std::rc::Rc;
    use std::sync::Arc;

    use dioxus::core::{AttributeValue, Mutation};
    use dioxus::history::{History, MemoryHistory};
    use dioxus::html::{
        PlatformEventData, SerializedHtmlEventConverter, SerializedMouseData, set_event_converter,
    };

    use super::*;
    use crate::domain::counter::{CounterName, CounterStore, Step};
    use crate::domain::preferences::Preferences;
    use crate::inbound::ui::{App, SharedStore};
    use crate::outbound::sqlite::SqliteStore;

    #[test]
    fn t_finds_the_palette() {
        fn app() -> Element {
            use_context_provider(|| ThemeDrawerOpen(Signal::new(false)));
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

    /// The app at one path, with the menu's squares pressed as a user would.
    struct Mounted {
        dom: VirtualDom,
        history: Rc<MemoryHistory>,
        edits: Vec<Mutation>,
    }

    impl Mounted {
        fn at(store: &SharedStore, path: &str) -> Self {
            set_event_converter(Box::new(SerializedHtmlEventConverter));
            let history = Rc::new(MemoryHistory::with_initial_path(path));
            let shared: Rc<dyn History> = Rc::<MemoryHistory>::clone(&history);
            let mut dom = VirtualDom::new(App)
                .with_root_context(Arc::clone(store))
                .with_root_context(shared);
            let edits = dom.rebuild_to_vec().edits;
            let mut mounted = Self {
                dom,
                history,
                edits,
            };
            mounted.settle();
            mounted
        }

        /// Renders until the effects a render queued have run and drawn.
        fn settle(&mut self) {
            for _ in 0..4 {
                let edits = self.dom.render_immediate_to_vec().edits;
                self.edits.extend(edits);
            }
        }

        /// Presses the newest button named `label`.
        fn press(&mut self, label: &str) {
            let id = self
                .edits
                .iter()
                .rev()
                .find_map(|edit| match edit {
                    Mutation::SetAttribute {
                        name: "aria-label",
                        value: AttributeValue::Text(text),
                        id,
                        ..
                    } if text == label => Some(*id),
                    _ => None,
                })
                .unwrap_or_else(|| panic!("no button named {label}"));
            let data: Rc<dyn Any> =
                Rc::new(PlatformEventData::new(Box::<SerializedMouseData>::default()));
            let event = Event::new(data, true);
            self.dom.runtime().handle_event("click", event, id);
            self.settle();
        }

        /// The rows' HTML and the icon row's.
        fn menu(&self) -> (String, String) {
            let html = dioxus_ssr::render(&self.dom);
            let (_, menu) = html.split_once(r#"class="menu-rows""#).expect("the rows");
            let (rows, icons) = menu
                .split_once(r#"class="menu-icons""#)
                .expect("the icon row");
            (rows.to_owned(), icons.to_owned())
        }

        fn is_open(&self) -> bool {
            self.dom
                .in_scope(ScopeId::APP, || consume_context::<MenuOpen>().0.cloned())
        }
    }

    /// A store holding one counter, and the path of its screen.
    fn one_counter() -> (SharedStore, String) {
        let store = SqliteStore::in_memory().unwrap();
        let today = ui::today(&Preferences::default());
        let name = CounterName::new("Pushups").unwrap();
        let counter = store
            .create_counter(&name, None, Step::new(1).unwrap(), None, None, today)
            .unwrap();
        (Arc::new(store), format!("/counters/{}", counter.id.0))
    }

    /// The first square of the icon row, as HTML.
    fn first_square(icons: &str) -> &str {
        icons.split_once("</button>").map_or("", |(first, _)| first)
    }

    #[tokio::test]
    async fn home_is_the_first_square_and_the_rows_are_only_counters() {
        let (store, counter) = one_counter();
        for (path, home_lit) in [("/", true), (counter.as_str(), false), ("/config", false)] {
            let (rows, icons) = Mounted::at(&store, path).menu();
            let first = first_square(&icons);
            assert!(first.contains(r#"aria-label="Home""#), "{path}: {icons}");
            assert_eq!(first.contains("aria-current"), home_lit, "{path}: {first}");
            assert_eq!(rows.matches("<button").count(), 1, "{path}: {rows}");
            assert!(rows.contains("Pushups"), "{path}: {rows}");
        }
    }

    #[tokio::test]
    async fn with_no_counters_the_menu_has_no_rows() {
        let store: SharedStore = Arc::new(SqliteStore::in_memory().unwrap());
        let (rows, icons) = Mounted::at(&store, "/").menu();
        assert!(!rows.contains("<button"), "{rows}");
        assert!(first_square(&icons).contains(r#"aria-label="Home""#));
    }

    #[tokio::test]
    async fn the_home_square_goes_home_and_on_home_only_closes_the_menu() {
        let (store, counter) = one_counter();
        let mut app = Mounted::at(&store, &counter);
        app.press("Home");
        assert_eq!(app.history.current_route(), "/");

        let mut app = Mounted::at(&store, "/");
        app.dom
            .in_scope(ScopeId::APP, || consume_context::<MenuOpen>().0.set(true));
        app.settle();
        assert!(app.is_open());
        app.press("Home");
        assert!(!app.is_open(), "a press on Home closes the menu");
        assert_eq!(app.history.current_route(), "/");
        assert!(!app.history.can_go_back(), "nothing is pushed");
    }
}
