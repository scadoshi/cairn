//! The quote on Home: the words, then who said them and where, in small muted
//! text.
//!
//! Which quote shows is a pure function of the hour (`domain::quote`), so
//! this holds no state beyond a clock that ticks once a second; when the hour
//! turns the same tick picks up the new quote. At launch the words type
//! themselves out, one letter at a steady pace.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use chrono::{Local, NaiveDateTime, TimeZone};
use dioxus::prelude::*;

use crate::domain::quote::{self, Quote};
use crate::inbound::ui;

/// The gap between two letters while a quote types out.
const LETTER_MS: u64 = 20;

/// Set once the launch's quote has started typing.
static TYPED: AtomicBool = AtomicBool::new(false);

/// A quote and its attribution.
#[component]
pub fn QuoteCard() -> Element {
    // Whether the line is out in full. Only the launch's first card starts it
    // false; every later one shows its quote whole, unless the hour turns
    // while it is on screen.
    let mut typed = use_signal(|| TYPED.swap(true, Ordering::Relaxed));
    // Whether the tags animate in once the line is out.
    let mut arriving = use_signal(|| !*typed.peek());
    let mut tick = use_signal(ui::now);
    use_future(move || async move {
        let mut current = quote_at(&ui::now());
        loop {
            tokio::time::sleep(Duration::from_secs(1)).await;
            let at = ui::now();
            let next = quote_at(&at);
            if next != current {
                current = next;
                typed.set(false);
                arriving.set(true);
            }
            tick.set(at);
        }
    });

    // The rotation works in absolute time, so the naive local clock has to be
    // given its offset back before it means anything.
    let at = Local.from_local_datetime(&tick()).single();
    let Some(at) = at else {
        // Ambiguous or skipped local time, an hour either side of a daylight
        // saving change. Rather than guess an offset, sit the hour out.
        return rsx! {};
    };
    let Some(Quote {
        text,
        author,
        source,
    }) = quote::for_time(&at)
    else {
        return rsx! {};
    };
    // The attribution holds its place while the line types, then follows it in.
    let cite = match (typed(), arriving()) {
        (false, _) => "cite small muted cite-pending",
        (true, true) => "cite small muted cite-in",
        (true, false) => "cite small muted",
    };

    rsx! {
        // A reveal like the sections around it, so it eases in with them and
        // the typing starts as it lands.
        section { class: "item quote reveal",
            // A key only counts among list siblings, so the line sits in a
            // list of one; a new quote then mounts a fresh line that types
            // from empty instead of keeping the old one's letters.
            for text in [text] {
                TypedText { key: "{text}", text, typed }
            }
            p { class: cite, "{author}, {source}" }
        }
    }
}

/// The quote for a naive local time, `None` across a daylight saving gap.
fn quote_at(at: &NaiveDateTime) -> Option<&'static Quote> {
    quote::for_time(&Local.from_local_datetime(at).single()?)
}

/// `text`, typed out behind a block cursor that goes away once the typing stops.
///
/// The full text sits underneath, hidden, so the card is its final height
/// from the first frame and nothing below it moves while the line grows.
/// Types only when `typed` is false at mount, and sets it once the last key
/// lands; otherwise it shows the text whole.
#[component]
fn TypedText(text: &'static str, typed: Signal<bool>) -> Element {
    let fresh = use_hook(|| !*typed.peek());
    let mut typed = typed;
    let mut shown = use_signal(|| {
        if fresh {
            String::new()
        } else {
            text.to_string()
        }
    });
    let mut typing = use_signal(|| fresh);
    // Types once the splash starts to leave, so the typing is seen from its
    // first letter; without a gate it types on mount.
    let gate = try_consume_context::<orangui::SplashGate>();
    let mut started = use_signal(|| false);
    use_effect(move || {
        if !fresh || *started.peek() || !gate.is_none_or(|gate| gate.0()) {
            return;
        }
        started.set(true);
        spawn(async move {
            for c in text.chars() {
                tokio::time::sleep(Duration::from_millis(LETTER_MS)).await;
                shown.write().push(c);
            }
            typing.set(false);
            typed.set(true);
        });
    });

    rsx! {
        p { class: "quote-text typed", aria_label: text,
            span { class: "typed-full", aria_hidden: "true", "{text}" }
            span { class: "typed-live", aria_hidden: "true",
                "{shown}"
                if typing() {
                    span { class: "typed-cursor" }
                }
            }
        }
    }
}
