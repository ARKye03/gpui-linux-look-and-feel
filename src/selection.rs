use std::collections::BTreeSet;

use gpui::Modifiers;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionMode {
    Single,
    Multi,
}

pub struct Selection {
    mode: SelectionMode,
    selected: BTreeSet<usize>,
    anchor: Option<usize>,
}

impl Selection {
    pub fn new(mode: SelectionMode) -> Self {
        Self {
            mode,
            selected: BTreeSet::new(),
            anchor: None,
        }
    }

    pub fn click(&mut self, index: usize, modifiers: Modifiers, len: usize) {
        if index >= len {
            return;
        }
        let multi = self.mode == SelectionMode::Multi;
        if multi && modifiers.control {
            if !self.selected.remove(&index) {
                self.selected.insert(index);
            }
            self.anchor = Some(index);
        } else if multi && modifiers.shift {
            // The list may have shrunk since the anchor was set.
            let anchor = (*self.anchor.get_or_insert(index)).min(len - 1);
            self.selected = (anchor.min(index)..=anchor.max(index)).collect();
        } else {
            self.selected = BTreeSet::from([index]);
            self.anchor = Some(index);
        }
    }

    pub fn retain_below(&mut self, len: usize) {
        self.selected.retain(|&i| i < len);
        self.anchor = self.anchor.filter(|&a| a < len);
    }

    pub fn is_selected(&self, index: usize) -> bool {
        self.selected.contains(&index)
    }

    pub fn selected(&self) -> Vec<usize> {
        self.selected.iter().copied().collect()
    }

    pub fn clear(&mut self) {
        self.selected.clear();
        self.anchor = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctrl() -> Modifiers {
        Modifiers {
            control: true,
            ..Default::default()
        }
    }

    fn shift() -> Modifiers {
        Modifiers {
            shift: true,
            ..Default::default()
        }
    }

    #[test]
    fn single_click_replaces() {
        let mut s = Selection::new(SelectionMode::Multi);
        s.click(1, Modifiers::default(), 5);
        s.click(3, Modifiers::default(), 5);
        assert_eq!(s.selected(), vec![3]);
        assert!(s.is_selected(3) && !s.is_selected(1));
    }

    #[test]
    fn ctrl_toggles_in_multi() {
        let mut s = Selection::new(SelectionMode::Multi);
        s.click(1, Modifiers::default(), 5);
        s.click(3, ctrl(), 5);
        assert_eq!(s.selected(), vec![1, 3]);
        s.click(1, ctrl(), 5);
        assert_eq!(s.selected(), vec![3]);
    }

    #[test]
    fn shift_selects_range() {
        let mut s = Selection::new(SelectionMode::Multi);
        s.click(1, Modifiers::default(), 5);
        s.click(3, shift(), 5);
        assert_eq!(s.selected(), vec![1, 2, 3]);
    }

    #[test]
    fn single_mode_ignores_modifiers() {
        let mut s = Selection::new(SelectionMode::Single);
        s.click(1, Modifiers::default(), 5);
        s.click(3, ctrl(), 5);
        assert_eq!(s.selected(), vec![3]);
        s.click(0, shift(), 5);
        assert_eq!(s.selected(), vec![0]);
    }

    #[test]
    fn out_of_range_click_is_noop() {
        let mut s = Selection::new(SelectionMode::Multi);
        s.click(1, Modifiers::default(), 5);
        s.click(5, Modifiers::default(), 5);
        s.click(0, Modifiers::default(), 0);
        assert_eq!(s.selected(), vec![1]);
    }

    #[test]
    fn shift_after_shrink_clamps_anchor() {
        let mut s = Selection::new(SelectionMode::Multi);
        s.click(9, Modifiers::default(), 10);
        s.click(
            2,
            Modifiers {
                shift: true,
                ..Default::default()
            },
            5,
        );
        assert_eq!(s.selected(), vec![2, 3, 4]);
    }

    #[test]
    fn shift_without_anchor_sets_it() {
        let mut s = Selection::new(SelectionMode::Multi);
        s.click(2, shift(), 6);
        assert_eq!(s.selected(), vec![2]);
        s.click(4, shift(), 6);
        assert_eq!(s.selected(), vec![2, 3, 4]);
    }

    #[test]
    fn retain_below_drops_stale_indices_and_anchor() {
        let mut s = Selection::new(SelectionMode::Multi);
        s.click(1, Modifiers::default(), 6);
        s.click(4, ctrl(), 6);
        s.retain_below(3);
        assert_eq!(s.selected(), vec![1]);
        s.click(0, shift(), 3);
        assert_eq!(s.selected(), vec![0]);
    }

    #[test]
    fn clear_empties() {
        let mut s = Selection::new(SelectionMode::Multi);
        s.click(1, Modifiers::default(), 5);
        s.clear();
        assert!(s.selected().is_empty());
    }
}
