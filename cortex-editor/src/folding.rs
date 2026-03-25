#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoldRegion {
    pub start_line: usize,
    pub end_line: usize,
    pub folded: bool,
}

#[derive(Debug, Clone, Default)]
pub struct FoldingState {
    regions: Vec<FoldRegion>,
}

impl FoldingState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_regions(&mut self, regions: Vec<(usize, usize)>) {
        self.regions = regions
            .into_iter()
            .map(|(start, end)| FoldRegion {
                start_line: start,
                end_line: end,
                folded: false,
            })
            .collect();
    }

    pub fn toggle_fold_at(&mut self, line: usize) {
        if let Some(region) = self.get_region_at_mut(line) {
            region.folded = !region.folded;
        }
    }

    pub fn fold_at(&mut self, line: usize) {
        if let Some(region) = self.get_region_at_mut(line) {
            region.folded = true;
        }
    }

    pub fn unfold_at(&mut self, line: usize) {
        if let Some(region) = self.get_region_at_mut(line) {
            region.folded = false;
        }
    }

    pub fn is_foldable(&self, line: usize) -> bool {
        self.regions.iter().any(|r| r.start_line == line)
    }

    pub fn is_folded(&self, line: usize) -> bool {
        self.regions
            .iter()
            .any(|r| r.folded && line > r.start_line && line <= r.end_line)
    }

    pub fn get_region_at(&self, line: usize) -> Option<&FoldRegion> {
        self.regions
            .iter()
            .find(|r| line >= r.start_line && line <= r.end_line)
    }

    fn get_region_at_mut(&mut self, line: usize) -> Option<&mut FoldRegion> {
        self.regions
            .iter_mut()
            .find(|r| line >= r.start_line && line <= r.end_line)
    }

    pub fn visible_line_count(&self, total_lines: usize) -> usize {
        let folded_count: usize = self
            .regions
            .iter()
            .filter(|r| r.folded)
            .map(|r| r.end_line.saturating_sub(r.start_line))
            .sum();
        total_lines.saturating_sub(folded_count)
    }

    pub fn display_to_actual(&self, display_line: usize) -> usize {
        let mut actual = display_line;

        for region in &self.regions {
            if region.folded && actual > region.start_line {
                let hidden_count = region.end_line.saturating_sub(region.start_line);
                actual += hidden_count;
            }
        }
        actual
    }

    pub fn actual_to_display(&self, actual_line: usize) -> usize {
        let mut display = actual_line;

        for region in &self.regions {
            if region.folded && actual_line > region.end_line {
                let region_size = region.end_line.saturating_sub(region.start_line);
                display = display.saturating_sub(region_size);
            }
        }
        display
    }

    pub fn regions(&self) -> &[FoldRegion] {
        &self.regions
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fold_unfold_toggle() {
        let mut state = FoldingState::new();
        state.set_regions(vec![(0, 5), (10, 15)]);

        assert!(!state.regions()[0].folded);
        state.toggle_fold_at(0);
        assert!(state.regions()[0].folded);
        state.toggle_fold_at(0);
        assert!(!state.regions()[0].folded);
    }

    #[test]
    fn test_fold_at_line() {
        let mut state = FoldingState::new();
        state.set_regions(vec![(5, 10)]);

        state.fold_at(5);
        assert!(state.regions()[0].folded);

        state.unfold_at(5);
        assert!(!state.regions()[0].folded);
    }

    #[test]
    fn test_is_foldable() {
        let mut state = FoldingState::new();
        state.set_regions(vec![(0, 5), (10, 15)]);

        assert!(state.is_foldable(0));
        assert!(state.is_foldable(10));
        assert!(!state.is_foldable(3));
        assert!(!state.is_foldable(7));
    }

    #[test]
    fn test_is_folded() {
        let mut state = FoldingState::new();
        state.set_regions(vec![(5, 10)]);

        assert!(!state.is_folded(6));
        state.fold_at(5);
        assert!(state.is_folded(6));
        assert!(state.is_folded(10));
        assert!(!state.is_folded(5));
        assert!(!state.is_folded(11));
    }

    #[test]
    fn test_visible_line_count() {
        let mut state = FoldingState::new();
        state.set_regions(vec![(0, 5), (10, 20)]);

        assert_eq!(state.visible_line_count(30), 30);

        state.fold_at(0);
        assert_eq!(state.visible_line_count(30), 25);

        state.fold_at(10);
        assert_eq!(state.visible_line_count(30), 15);
    }

    #[test]
    fn test_line_mapping() {
        let mut state = FoldingState::new();
        state.set_regions(vec![(5, 10)]);

        assert_eq!(state.actual_to_display(0), 0);
        assert_eq!(state.actual_to_display(5), 5);
        assert_eq!(state.actual_to_display(12), 12);

        state.fold_at(5);

        assert_eq!(state.actual_to_display(0), 0);
        assert_eq!(state.actual_to_display(5), 5);
        assert_eq!(state.actual_to_display(12), 7);

        assert_eq!(state.display_to_actual(0), 0);
        assert_eq!(state.display_to_actual(5), 5);
        assert_eq!(state.display_to_actual(7), 12);
    }

    #[test]
    fn test_get_region_at() {
        let mut state = FoldingState::new();
        state.set_regions(vec![(10, 20)]);

        assert!(state.get_region_at(10).is_some());
        assert!(state.get_region_at(15).is_some());
        assert!(state.get_region_at(20).is_some());
        assert!(state.get_region_at(5).is_none());
        assert!(state.get_region_at(25).is_none());
    }
}
