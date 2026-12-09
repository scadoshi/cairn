//! The flash when a counter's daily goal is met.
//!
//! Drawn at the app root beside the router, for the same reason dialogs are:
//! a `position: fixed` overlay inside a card is clipped by the card's rounded
//! corners, and one inside the scrolling column was trapped by its transform.
//! Both have already shipped as bugs.
//!
//! What fires it lives in `domain::counter::stats::crosses_goal`, called from
//! the tap handler rather than from render state, so it happens once on the
//! tap that crosses and never on a launch or a redraw.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use dioxus::prelude::*;

use crate::domain::preferences::{self, Celebration};
use crate::screens::saying::Saying;
use crate::screens::tap::Outcome;
use crate::screens::toast::Toast;

/// How long the overlay stays mounted, per kind. The level up is one fast
/// pass; the confetti has to wait for the last piece to land.
const fn linger(how: Celebration) -> Duration {
    match how {
        Celebration::LevelUp => Duration::from_millis(1100),
        // Three rings, the last starting 340ms in and running 700ms.
        Celebration::Pulse => Duration::from_millis(1150),
        Celebration::Poppers => Duration::from_millis(2400),
        _ => Duration::from_millis(2200),
    }
}

/// Confetti pieces: horizontal position, start delay in ms, fall duration in
/// ms, and which theme color. Precomputed so nothing needs a random number
/// generator, and uneven so it does not read as a machine pattern.
const PIECES: [(u32, u32, u32, u8); 18] = [
    (4, 0, 1500, 0),
    (11, 210, 1750, 1),
    (18, 90, 1350, 2),
    (25, 400, 1600, 3),
    (31, 60, 1900, 0),
    (38, 300, 1450, 1),
    (44, 150, 1700, 2),
    (51, 480, 1550, 3),
    (57, 30, 1800, 0),
    (63, 260, 1400, 1),
    (69, 120, 1650, 2),
    (75, 420, 1500, 3),
    (81, 190, 1850, 0),
    (86, 70, 1600, 1),
    (91, 350, 1450, 2),
    (95, 240, 1750, 3),
    (8, 520, 1550, 2),
    (98, 440, 1650, 0),
];

/// How many celebrations have fired, seeded from the clock at first use.
///
/// A counter that the act of celebrating bumps cannot go stale. A figure read
/// off the screen can: a `use_callback` captures it on first render and never
/// sees it change, so the same line would come up until the app relaunched.
///
/// Seeded rather than started at zero because the count is also where
/// Random and the success lines pick from: from zero, the first goal
/// crossed after every launch drew the same animation and the same line,
/// and on a phone the app is relaunched far more often than it is left
/// running.
static FIRED: AtomicU64 = AtomicU64::new(u64::MAX);

/// The next crossing's number, seeding from the clock on the first call.
///
/// `u64::MAX` is the "not seeded yet" mark. It cannot be a real count: at
/// one crossing a nanosecond it would take longer than the age of the
/// universe to reach.
fn next_nth() -> u64 {
    let seeded = FIRED.load(Ordering::Relaxed);
    if seeded != u64::MAX {
        return FIRED.fetch_add(1, Ordering::Relaxed);
    }
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    // A losing racer just takes the next number off whoever won.
    match FIRED.compare_exchange(
        u64::MAX,
        seed.saturating_add(1),
        Ordering::Relaxed,
        Ordering::Relaxed,
    ) {
        Ok(_) => seed,
        Err(_) => FIRED.fetch_add(1, Ordering::Relaxed),
    }
}

/// Popper pieces: how far across and up the piece travels as a percentage
/// of the screen, how much it spins, its delay, and which theme color.
/// Mirrored for the other corner, so one table covers both barrels.
const POPS: [(i32, i32, i32, u32, u8); 14] = [
    (18, 62, 520, 0, 0),
    (30, 74, 380, 10, 1),
    (44, 58, 640, 22, 2),
    (55, 40, 300, 8, 3),
    (24, 80, 700, 34, 1),
    (38, 68, 450, 18, 0),
    (62, 30, 560, 44, 2),
    (14, 46, 260, 26, 3),
    (48, 76, 620, 4, 0),
    (34, 34, 340, 52, 2),
    (58, 66, 480, 14, 1),
    (22, 28, 700, 40, 3),
    (52, 54, 400, 30, 1),
    (28, 50, 580, 48, 0),
];

/// Level-up sparks: how far across the screen, start delay and rise time in
/// ms, and how far the spark drifts sideways on the way up.
const SPARKS: [(u32, u32, u32, i32); 12] = [
    (12, 0, 620, -3),
    (24, 90, 700, 2),
    (35, 40, 560, -1),
    (46, 160, 680, 3),
    (54, 60, 640, -2),
    (63, 210, 720, 1),
    (72, 30, 600, -4),
    (81, 130, 660, 2),
    (89, 180, 580, -1),
    (18, 240, 700, 4),
    (58, 280, 620, -3),
    (77, 300, 680, 1),
];

/// What is currently playing: the resolved animation and the line that goes
/// with it, since two of them draw the line themselves.
#[derive(Clone, PartialEq, Debug)]
pub struct Playing {
    /// Never `Random`; that is resolved before it gets here.
    pub how: Celebration,
    /// Which of the theme's three accents this one is drawn in, 0 to 2.
    /// The success green on everything made the animations look like
    /// variations of one effect rather than different effects.
    pub tint: u8,
    /// Which crossing this is. Used as the element key, so a re-render
    /// while an animation is running reuses the node instead of building a
    /// fresh one and starting the animation over.
    pub id: u64,
}

/// The most layers on screen at once. Spamming the Test button past this
/// drops the oldest rather than piling up hundreds of pieces in the WebView.
const MAX_LAYERS: usize = 8;

/// What is playing, oldest first. Provided by the app root.
///
/// A celebration fired while another is still running plays on top of it,
/// each running out its own time.
#[derive(Clone, Copy)]
pub struct CelebrationHost(pub Signal<Vec<Playing>>);

impl std::fmt::Debug for CelebrationHost {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("CelebrationHost").finish_non_exhaustive()
    }
}

/// Fires a celebration, if the setting wants one.
///
/// Returns the line to raise in a toast, or `None` when the setting is
/// `Off`. Picking the
/// line here rather than at the call sites is what keeps the toast and the
/// animation saying the same thing.
///
/// `Off` is checked here too, so the tap handlers stay about counting.
pub fn celebrate(host: CelebrationHost, how: Celebration) -> Option<String> {
    celebrate_saying(host, how, None)
}

/// Plays what a tap's [`Outcome`] asks for.
///
/// Returns the success toast with the line the animation says, or `None`
/// for a quiet tap.
pub fn play(host: CelebrationHost, outcome: Outcome) -> Option<Toast> {
    let Outcome::Celebrate { how, saying } = outcome else {
        return None;
    };
    celebrate_saying(host, how, saying).map(Toast::success)
}

/// Fires a celebration that says something other than the usual line.
///
/// Same animation either way. The day being finished outright is a bigger
/// event than one counter finishing, but it is the same kind of event, so
/// it gets the same treatment with different words rather than an effect of
/// its own.
pub fn celebrate_saying(
    host: CelebrationHost,
    how: Celebration,
    saying: Option<Saying>,
) -> Option<String> {
    if how == Celebration::Off {
        return None;
    }
    let nth = next_nth();
    let how = how.resolve(nth);
    let line = match saying {
        Some(Saying::Fixed(text)) => text,
        Some(Saying::Rotating(pick)) => pick(nth).to_string(),
        None => preferences::done_line(nth).to_string(),
    };
    // Stride 2 against 3 accents: every tint before any repeat.
    let tint = u8::try_from(nth.wrapping_mul(2) % 3).unwrap_or(0);
    let mut layers = host.0;
    let mut playing = layers.write();
    if playing.len() >= MAX_LAYERS {
        playing.remove(0);
    }
    playing.push(Playing { how, tint, id: nth });
    // The timer belongs to the layer, not here. Spawning it from a tap
    // handler tied it to whichever card was tapped, and a re-render or a
    // reorder of the list could drop the task mid-animation.
    Some(line)
}

/// Draws everything that is playing, each in its own layer.
#[component]
pub fn CelebrationHostView() -> Element {
    let host = use_context::<CelebrationHost>();
    let playing = host.0.read().to_owned();
    rsx! {
        for p in playing {
            Layer { key: "{p.id}", playing: p }
        }
    }
}

/// One celebration, which takes itself off the list once it has had its
/// time.
///
/// The timer starts when the layer mounts and lives as long as it does. The
/// host sits at the app root and never unmounts, and each layer is keyed on
/// its crossing's id, so a re-render or a newer layer cannot restart or
/// cancel it. Only being pushed off the front of a full list can, and then
/// there is nothing left to clear.
#[component]
fn Layer(playing: Playing) -> Element {
    let host = use_context::<CelebrationHost>();
    let Playing { how, tint, id } = playing;
    use_hook(move || {
        let mut layers = host.0;
        spawn(async move {
            tokio::time::sleep(linger(how)).await;
            layers.write().retain(|p| p.id != id);
        });
    });

    match how {
        // Resolved before it reaches the list, so neither can appear here.
        Celebration::Off | Celebration::Random => rsx! {},
        Celebration::Pulse => rsx! {
            div { key: "{id}", class: "celebrate-pulse tint-{tint}", aria_hidden: "true",
                // Staggered so they read as one wave moving in, not three
                // rings blinking together.
                for (i, delay) in [0, 170, 340].into_iter().enumerate() {
                    div { key: "{i}", class: "pulse-ring", style: "animation-delay: {delay}ms;" }
                }
            }
        },
        Celebration::LevelUp => rsx! {
            div { key: "{id}", class: "celebrate-levelup tint-{tint}", aria_hidden: "true",
                div { class: "levelup-beam" }
                // Sparks rising with the beam. Same idea as the confetti
                // table: fixed positions, uneven on purpose.
                for (i, (x, delay, dur, drift)) in SPARKS.iter().enumerate() {
                    div {
                        key: "{i}",
                        class: "levelup-spark",
                        style: "left: {x}%; animation-delay: {delay}ms; animation-duration: {dur}ms; --drift: {drift}vw;",
                    }
                }
                div { class: "levelup-word font-fixed", "LEVEL UP" }
            }
        },
        Celebration::Poppers => rsx! {
            div { key: "{id}", class: "celebrate-poppers", aria_hidden: "true",
                // Two barrels from the bottom corners. The x sign is what
                // mirrors the table; everything else is shared.
                for (side, dir) in [("left", 1_i32), ("right", -1_i32)] {
                    div { class: "popper popper-{side}",
                        for (i, (dx, dy, spin, delay, color)) in POPS.iter().enumerate() {
                            div {
                                key: "{side}-{i}",
                                class: "popper-arc",
                                style: "--dx: {dx * dir}vw; animation-delay: {delay}ms;",
                                div {
                                    class: "popper-bit confetti-color-{color}",
                                    style: "--dy: -{dy}vh; --spin: {spin}deg; animation-delay: {delay}ms;",
                                }
                            }
                        }
                    }
                }
            }
        },
        Celebration::Confetti => rsx! {
            div { key: "{id}", class: "celebrate-confetti", aria_hidden: "true",
                for (i, (x, delay, dur, color)) in PIECES.iter().enumerate() {
                    div {
                        key: "{i}",
                        class: "confetti-piece confetti-color-{color}",
                        style: "left: {x}%; animation-delay: {delay}ms; animation-duration: {dur}ms;",
                    }
                }
            }
        },
    }
}
