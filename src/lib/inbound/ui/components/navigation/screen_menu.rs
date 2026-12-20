//! The header's more options slot: a screen that keeps actions off its page,
//! such as the counter screen's Delete, hands them to the header, which draws
//! them as the kit's dots menu beside the title. Built like the kit's
//! `ScreenHint` slot, since the header renders above the screen that owns
//! the actions.

use std::fmt;

use dioxus::prelude::*;
use orangui::MoreMenuItem;

/// The current screen's more options, empty when it has none. Provided at
/// the app root with [`use_screen_menu_slot`].
#[derive(Clone, Copy, PartialEq)]
pub struct ScreenMenu(Signal<Vec<MoreMenuItem>>);

impl fmt::Debug for ScreenMenu {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("ScreenMenu").finish_non_exhaustive()
    }
}

impl ScreenMenu {
    /// The current screen's items. Reading them subscribes the caller, so
    /// the header redraws as screens change.
    #[must_use]
    pub fn items(&self) -> Vec<MoreMenuItem> {
        (self.0)()
    }
}

/// Creates the [`ScreenMenu`] slot and provides it to everything below. Call
/// once at the app root.
pub fn use_screen_menu_slot() {
    use_context_provider(|| ScreenMenu(Signal::new(Vec::new())));
}

/// Offers `items` through the [`ScreenMenu`] slot for as long as the screen
/// is mounted, taking each new set as the screen hands it over.
pub fn use_screen_menu(items: &[MoreMenuItem]) {
    let items = items.to_vec();
    let ScreenMenu(slot) = use_context::<ScreenMenu>();
    use_drop(move || {
        let mut slot = slot;
        slot.set(Vec::new());
    });
    use_effect(use_reactive!(|items| {
        let mut slot = slot;
        if *slot.peek() != items {
            slot.set(items);
        }
    }));
}
