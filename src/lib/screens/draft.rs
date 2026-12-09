//! A pick held in a sheet until Save: Settings' Mark, Goal animation and
//! Rest days, and the App icon sheet.
//!
//! Each open snapshots what is set. Picking changes only the draft, so
//! tapping through the options to see them costs nothing; Save is off while
//! the draft matches the snapshot; Back, or a tap outside, throws the pick
//! away without a word, since the setting on screen already shows it unchanged.

/// A setting's value as set, and the pick a sheet holds over it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Draft<T> {
    saved: T,
    shown: T,
}

impl<T: Clone + PartialEq> Draft<T> {
    /// A draft over `saved`.
    pub fn new(saved: T) -> Self {
        Self {
            shown: saved.clone(),
            saved,
        }
    }

    /// The sheet opened: start from what is set now.
    pub fn open(&mut self, saved: T) {
        self.shown = saved.clone();
        self.saved = saved;
    }

    /// A tap on an option.
    pub fn pick(&mut self, value: T) {
        self.shown = value;
    }

    /// The pick the sheet shows.
    pub fn shown(&self) -> &T {
        &self.shown
    }

    /// Whether Save does anything.
    pub fn can_save(&self) -> bool {
        self.shown != self.saved
    }

    /// Save: the value to write, `None` when nothing changed.
    pub fn save(&self) -> Option<T> {
        self.can_save().then(|| self.shown.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_untouched_draft_has_nothing_to_save() {
        let d = Draft::new(3);
        assert_eq!(*d.shown(), 3);
        assert!(!d.can_save());
        assert_eq!(d.save(), None);
    }

    #[test]
    fn a_pick_turns_save_on() {
        let mut d = Draft::new(3);
        d.pick(5);
        assert_eq!(*d.shown(), 5);
        assert!(d.can_save());
        assert_eq!(d.save(), Some(5));
    }

    #[test]
    fn picking_back_to_the_saved_value_is_no_change() {
        let mut d = Draft::new(3);
        d.pick(5);
        d.pick(3);
        assert!(!d.can_save());
    }

    #[test]
    fn each_open_starts_from_what_is_set() {
        let mut d = Draft::new(3);
        d.pick(5);
        d.open(7);
        assert_eq!(*d.shown(), 7);
        assert!(!d.can_save());
        d.pick(3);
        assert_eq!(d.save(), Some(3), "compared with the new snapshot");
    }

    #[test]
    fn match_theme_is_a_value_like_any_other() {
        let mut d: Draft<Option<String>> = Draft::new(Some("nord".to_owned()));
        d.pick(None);
        assert_eq!(d.save(), Some(None));
    }
}
