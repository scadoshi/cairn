//! Label and count rows: a muted label, the figure in the stat color, and an
//! optional small qualifier after it, on one grid so every figure in a block
//! lines up. Home's hero, each counter on Home and the counter screen's
//! sections all draw their numbers this way, biggest first.

use dioxus::prelude::*;

/// Re-exported so screens keep one import for the rows and their rate format.
pub use crate::domain::counter::format::rate;

/// A figure in running text, a row or a chip. The page rolls its digits into
/// place when it first appears; a later change just shows the new number (see
/// `assets/entrance.js`). Here it is only marked.
#[component]
pub fn Num(text: String) -> Element {
    rsx! { span { class: "figure", "{text}" } }
}

/// One row: what it counts, the figure, and an optional qualifier ("of 2",
/// "15.8/day"). The figure is preformatted by the caller.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stat {
    /// The muted label on the left.
    pub label: &'static str,
    /// The figure, formatted.
    pub value: String,
    /// The small muted qualifier after the figure, if any.
    pub extra: Option<String>,
    /// The job that colors the qualifier, or the figure when it is a word
    /// with no qualifier ("goal met"); muted with none.
    pub tone: Option<Tone>,
    /// Whether `extra` is the total the figure counts toward ("/2"), set
    /// against it with no gap. The tone then inks the figure.
    pub over: bool,
}

/// A job a row's words can take: their ink in the theme's color for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// Met, ahead or up: the theme's success ink.
    Success,
    /// Behind: the theme's needs-attention ink.
    Warning,
}

impl Tone {
    /// The class that inks the words.
    fn class(self) -> &'static str {
        match self {
            Self::Success => "ink-success",
            Self::Warning => "ink-warning",
        }
    }
}

impl Stat {
    /// A row with no qualifier.
    pub fn new(label: &'static str, value: String) -> Self {
        Self {
            label,
            value,
            extra: None,
            tone: None,
            over: false,
        }
    }

    /// The same row with a qualifier after the figure.
    #[must_use]
    pub fn with_extra(self, extra: String) -> Self {
        Self {
            extra: Some(extra),
            ..self
        }
    }

    /// The same row as a count over `total`, "1/2".
    #[must_use]
    pub fn over(self, total: usize) -> Self {
        Self {
            extra: Some(format!("/{total}")),
            over: true,
            ..self
        }
    }

    /// The same row with its words in a job's color.
    #[must_use]
    pub fn with_tone(self, tone: Tone) -> Self {
        Self {
            tone: Some(tone),
            ..self
        }
    }
}

/// The unit after a count of days.
pub fn days_word(n: u32) -> &'static str {
    if n == 1 { "day" } else { "days" }
}

/// What a counter with nothing logged shows in place of its rows.
pub const NOTHING_LOGGED: &str = "Nothing logged yet";

/// One muted line standing in for rows that would all read zero.
#[component]
pub fn NothingLogged() -> Element {
    rsx! { p { class: "muted empty-line", "{NOTHING_LOGGED}" } }
}

/// The rows, in the order given. A row with no qualifier lets its figure
/// take the qualifier's column too.
#[component]
pub fn StatRows(rows: Vec<Stat>) -> Element {
    rsx! {
        div { class: "stats",
            for row in rows {
                span { class: "muted", "{row.label}" }
                if let Some(extra) = row.extra {
                    b { Num { text: row.value } }
                    if let Some(tone) = row.tone {
                        span { class: "small {tone.class()}", "{extra}" }
                    } else {
                        span { class: "small muted", "{extra}" }
                    }
                } else if let Some(tone) = row.tone {
                    b { class: tone.class(), Num { text: row.value } }
                } else {
                    b { Num { text: row.value } }
                }
            }
        }
    }
}

/// The rows as one row of columns: a small muted label over each figure, the
/// qualifier small after it. Home's top draws its totals this way, the same
/// figure row each counter uses beside its rings.
#[component]
pub fn StatFigures(rows: Vec<Stat>) -> Element {
    rsx! {
        div { class: "ring-figures dash-figures",
            for row in rows {
                div { class: "ring-figure",
                    span { class: "small muted", "{row.label}" }
                    if let Some(extra) = row.extra.as_ref().filter(|_| row.over) {
                        OverTotal { count: row.value, total: extra.clone(), tone: row.tone }
                    } else {
                    span { class: "dash-figure",
                        if let Some(extra) = row.extra {
                            b { Num { text: row.value } }
                            if let Some(tone) = row.tone {
                                span { class: "small {tone.class()}", "{extra}" }
                            } else {
                                span { class: "small muted", "{extra}" }
                            }
                        } else if let Some(tone) = row.tone {
                            b { class: tone.class(), Num { text: row.value } }
                        } else {
                            b { Num { text: row.value } }
                        }
                    }
                    }
                }
            }
        }
    }
}

/// A count over its total as one figure, "1/2": the count big, `total`
/// ("/2") small and muted against it. `tone` inks the count. Where the column
/// is too narrow for both, the total drops under the count.
#[component]
pub fn OverTotal(count: String, total: String, tone: Option<Tone>) -> Element {
    rsx! {
        span { class: "dash-figure dash-over",
            b { class: tone.map(Tone::class), Num { text: count } }
            span { class: "small muted", "{total}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_row_draws_its_label_figure_and_qualifier_in_order() {
        fn app() -> Element {
            rsx! {
                StatRows {
                    rows: vec![
                        Stat::new("lifetime", "6,475".into()),
                        Stat::new("this year", "5,400".into()).with_extra("15.8/day".into()),
                    ],
                }
            }
        }
        let mut dom = VirtualDom::new(app);
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        let order =
            ["lifetime", "6,475", "this year", "5,400", "15.8/day"].map(|word| html.find(word));
        assert!(order.iter().all(Option::is_some), "{html}");
        assert!(order.windows(2).all(|w| w[0] < w[1]), "{html}");
        assert_eq!(
            html.matches("small muted").count(),
            1,
            "one qualifier: {html}"
        );
    }
}
