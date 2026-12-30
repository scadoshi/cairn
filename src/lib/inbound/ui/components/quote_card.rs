//! The quote on Home: the words, then who said them and where, in small muted
//! text.
//!
//! Which quote shows is a pure function of the hour (`domain::quote`), so
//! this holds no state beyond a clock that ticks once a second; when the hour
//! turns the same tick picks up the new quote. At launch the words type
//! themselves out, one letter at a steady pace.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use chrono::Local;
use dioxus::prelude::*;

use crate::domain::quote::{self, Quote};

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
    // Checked once a second, set only when the hour turns, so the card
    // redraws once an hour rather than every tick.
    let mut quote = use_signal(|| quote::for_time(&Local::now()));
    use_future(move || async move {
        loop {
            tokio::time::sleep(Duration::from_secs(1)).await;
            let next = quote::for_time(&Local::now());
            if next != *quote.peek() {
                quote.set(next);
                typed.set(false);
                arriving.set(true);
            }
        }
    });

    // `None` only with no quotes to show.
    let Some(Quote {
        text,
        author,
        source,
    }) = quote()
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
    // Types on mount.
    use_effect(move || {
        if !fresh {
            return;
        }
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
        p { class: "typed", aria_label: text,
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

#[cfg(test)]
mod tests {
    /// A naive local time names two moments in the hour that repeats when the
    /// clocks go back, so the card has to read a clock that keeps its offset.
    #[test]
    fn the_card_reads_a_clock_with_its_offset() {
        let source = include_str!("quote_card.rs");
        let (card, _) = source
            .split_once("#[cfg(test)]")
            .expect("the tests follow the card");
        for naive in ["ui::now()", "from_local_datetime", ".single()"] {
            assert!(!card.contains(naive), "the card goes through {naive}");
        }
    }
}
