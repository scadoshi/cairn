//! A toast a screen asks for.

use std::time::Duration;

use orangui_core::toast::LIFE;

/// Which of the toast stack's looks a toast takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    /// A routine confirmation.
    Info,
    /// Something worth a moment: a goal met.
    Success,
    /// Something went wrong.
    Error,
}

/// A toast a screen asks for: its kind and its text.
///
/// Built only through [`Toast::info`], [`Toast::success`] and
/// [`Toast::error`]. Every kind stays up the kit's `LIFE`, about 10s with
/// the clock held while a finger or pointer is on it, since toasts are kept
/// for the few things nothing on screen can say.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Toast {
    kind: ToastKind,
    text: String,
}

impl Toast {
    /// A routine confirmation.
    pub fn info(text: impl Into<String>) -> Self {
        Self::new(ToastKind::Info, text.into())
    }

    /// A success.
    pub fn success(text: impl Into<String>) -> Self {
        Self::new(ToastKind::Success, text.into())
    }

    /// A failure.
    pub fn error(text: impl Into<String>) -> Self {
        Self::new(ToastKind::Error, text.into())
    }

    fn new(kind: ToastKind, text: String) -> Self {
        Self { kind, text }
    }

    /// Which look it takes.
    pub fn kind(&self) -> ToastKind {
        self.kind
    }

    /// What it says.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// How long it stays up: the kit's `LIFE` for every kind.
    pub fn duration(&self) -> Duration {
        LIFE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_stays_about_ten_seconds() {
        for toast in [Toast::info("a"), Toast::success("a"), Toast::error("a")] {
            assert_eq!(toast.duration(), Duration::from_secs(10), "{toast:?}");
        }
        assert_eq!(Toast::success("a").kind(), ToastKind::Success);
        assert_eq!(Toast::error("b").text(), "b");
    }
}
