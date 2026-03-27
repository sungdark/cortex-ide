use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SplitDirection {
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaneSplit {
    pub id: String,
    pub direction: SplitDirection,
    pub first: Box<PaneLayout>,
    pub second: Box<PaneLayout>,
    pub split_ratio: f32,
}

impl PaneSplit {
    pub fn new(
        id: String,
        direction: SplitDirection,
        first: PaneLayout,
        second: PaneLayout,
    ) -> Self {
        Self {
            id,
            direction,
            first: Box::new(first),
            second: Box::new(second),
            split_ratio: 0.5,
        }
    }

    pub fn horizontal(id: String, first: PaneLayout, second: PaneLayout) -> Self {
        Self::new(id, SplitDirection::Horizontal, first, second)
    }

    pub fn vertical(id: String, first: PaneLayout, second: PaneLayout) -> Self {
        Self::new(id, SplitDirection::Vertical, first, second)
    }

    pub fn with_ratio(mut self, ratio: f32) -> Self {
        self.split_ratio = ratio.clamp(0.1, 0.9);
        self
    }

    pub fn set_ratio(&mut self, ratio: f32) {
        self.split_ratio = ratio.clamp(0.1, 0.9);
    }

    pub fn swap(&mut self) {
        std::mem::swap(&mut self.first, &mut self.second);
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaneLeaf {
    pub id: String,
    pub tab_group_id: String,
    pub is_active: bool,
    pub size: Option<(f32, f32)>,
}

impl PaneLeaf {
    pub fn new(id: String, tab_group_id: String) -> Self {
        Self {
            id,
            tab_group_id,
            is_active: false,
            size: None,
        }
    }

    pub fn active(mut self) -> Self {
        self.is_active = true;
        self
    }

    pub fn with_size(mut self, width: f32, height: f32) -> Self {
        self.size = Some((width, height));
        self
    }

    pub fn set_active(&mut self, active: bool) {
        self.is_active = active;
    }
}

impl Default for PaneLeaf {
    fn default() -> Self {
        Self {
            id: String::new(),
            tab_group_id: String::new(),
            is_active: false,
            size: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PaneLayout {
    Leaf(PaneLeaf),
    Split(PaneSplit),
}

impl PaneLayout {
    pub fn leaf(id: String, tab_group_id: String) -> Self {
        PaneLayout::Leaf(PaneLeaf::new(id, tab_group_id))
    }

    pub fn split(
        id: String,
        direction: SplitDirection,
        first: PaneLayout,
        second: PaneLayout,
    ) -> Self {
        PaneLayout::Split(PaneSplit::new(id, direction, first, second))
    }

    pub fn is_leaf(&self) -> bool {
        matches!(self, PaneLayout::Leaf(_))
    }

    pub fn is_split(&self) -> bool {
        matches!(self, PaneLayout::Split(_))
    }

    pub fn find_leaf(&self, id: &str) -> Option<&PaneLeaf> {
        match self {
            PaneLayout::Leaf(leaf) if leaf.id == id => Some(leaf),
            PaneLayout::Leaf(_) => None,
            PaneLayout::Split(split) => split
                .first
                .find_leaf(id)
                .or_else(|| split.second.find_leaf(id)),
        }
    }

    pub fn find_leaf_mut(&mut self, id: &str) -> Option<&mut PaneLeaf> {
        match self {
            PaneLayout::Leaf(leaf) if leaf.id == id => Some(leaf),
            PaneLayout::Leaf(_) => None,
            PaneLayout::Split(split) => split
                .first
                .find_leaf_mut(id)
                .or_else(|| split.second.find_leaf_mut(id)),
        }
    }

    pub fn find_split(&self, id: &str) -> Option<&PaneSplit> {
        match self {
            PaneLayout::Leaf(_) => None,
            PaneLayout::Split(split) if split.id == id => Some(split),
            PaneLayout::Split(split) => split
                .first
                .find_split(id)
                .or_else(|| split.second.find_split(id)),
        }
    }

    pub fn find_split_mut(&mut self, id: &str) -> Option<&mut PaneSplit> {
        match self {
            PaneLayout::Leaf(_) => None,
            PaneLayout::Split(split) => {
                if split.id == id {
                    return Some(split);
                }
                if let Some(found) = split.first.find_split_mut(id) {
                    return Some(found);
                }
                split.second.find_split_mut(id)
            }
        }
    }

    pub fn leaf_active(id: String, tab_group_id: String) -> Self {
        let mut leaf = PaneLeaf::new(id, tab_group_id);
        leaf.is_active = true;
        PaneLayout::Leaf(leaf)
    }

    pub fn leaf_count(&self) -> usize {
        match self {
            PaneLayout::Leaf(_) => 1,
            PaneLayout::Split(split) => split.first.leaf_count() + split.second.leaf_count(),
        }
    }

    pub fn collect_leaves(&self) -> Vec<&PaneLeaf> {
        let mut leaves = Vec::new();
        self.collect_leaves_into(&mut leaves);
        leaves
    }

    fn collect_leaves_into<'a>(&'a self, leaves: &mut Vec<&'a PaneLeaf>) {
        match self {
            PaneLayout::Leaf(leaf) => leaves.push(leaf),
            PaneLayout::Split(split) => {
                split.first.collect_leaves_into(leaves);
                split.second.collect_leaves_into(leaves);
            }
        }
    }

    pub fn set_active_leaf(&mut self, id: &str) -> bool {
        let mut found = false;
        self.set_active_leaf_recursive(id, &mut found);
        found
    }

    fn set_active_leaf_recursive(&mut self, id: &str, found: &mut bool) {
        match self {
            PaneLayout::Leaf(leaf) => {
                if leaf.id == id {
                    leaf.is_active = true;
                    *found = true;
                } else {
                    leaf.is_active = false;
                }
            }
            PaneLayout::Split(split) => {
                split.first.set_active_leaf_recursive(id, found);
                if !*found {
                    split.second.set_active_leaf_recursive(id, found);
                }
            }
        }
    }

    pub fn get_active_leaf(&self) -> Option<&PaneLeaf> {
        self.collect_leaves().into_iter().find(|l| l.is_active)
    }
}

impl Default for PaneLayout {
    fn default() -> Self {
        PaneLayout::Leaf(PaneLeaf::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pane_leaf_creation() {
        let leaf = PaneLeaf::new("pane-1".into(), "group-1".into());
        assert_eq!(leaf.id, "pane-1");
        assert_eq!(leaf.tab_group_id, "group-1");
        assert!(!leaf.is_active);
    }

    #[test]
    fn test_pane_split_creation() {
        let first = PaneLayout::leaf("p1".into(), "g1".into());
        let second = PaneLayout::leaf("p2".into(), "g2".into());
        let split = PaneSplit::horizontal("split-1".into(), first, second);
        assert_eq!(split.direction, SplitDirection::Horizontal);
        assert_eq!(split.split_ratio, 0.5);
    }

    #[test]
    fn test_pane_split_ratio() {
        let first = PaneLayout::leaf("p1".into(), "g1".into());
        let second = PaneLayout::leaf("p2".into(), "g2".into());
        let split = PaneSplit::horizontal("s1".into(), first, second).with_ratio(0.7);
        assert_eq!(split.split_ratio, 0.7);
    }

    #[test]
    fn test_pane_split_ratio_clamped() {
        let first = PaneLayout::leaf("p1".into(), "g1".into());
        let second = PaneLayout::leaf("p2".into(), "g2".into());
        let split = PaneSplit::horizontal("s1".into(), first, second).with_ratio(1.5);
        assert_eq!(split.split_ratio, 0.9);
    }

    #[test]
    fn test_pane_layout_find_leaf() {
        let layout = PaneLayout::leaf("pane-1".into(), "group-1".into());
        let found = layout.find_leaf("pane-1");
        assert!(found.is_some());
        let not_found = layout.find_leaf("pane-2");
        assert!(not_found.is_none());
    }

    #[test]
    fn test_pane_layout_nested_find() {
        let first = PaneLayout::leaf("p1".into(), "g1".into());
        let second = PaneLayout::leaf("p2".into(), "g2".into());
        let layout = PaneLayout::split("s1".into(), SplitDirection::Vertical, first, second);
        assert!(layout.find_leaf("p1").is_some());
        assert!(layout.find_leaf("p2").is_some());
        assert!(layout.find_leaf("p3").is_none());
    }

    #[test]
    fn test_pane_layout_leaf_count() {
        let first = PaneLayout::leaf("p1".into(), "g1".into());
        let second = PaneLayout::leaf("p2".into(), "g2".into());
        let third = PaneLayout::leaf("p3".into(), "g3".into());
        let inner = PaneLayout::split("s1".into(), SplitDirection::Vertical, first, second);
        let layout = PaneLayout::split("s2".into(), SplitDirection::Horizontal, inner, third);
        assert_eq!(layout.leaf_count(), 3);
    }

    #[test]
    fn test_pane_layout_set_active() {
        let mut layout = PaneLayout::split(
            "s1".into(),
            SplitDirection::Vertical,
            PaneLayout::leaf_active("p1".into(), "g1".into()),
            PaneLayout::leaf("p2".into(), "g2".into()),
        );
        assert!(layout.set_active_leaf("p2"));
        let active = layout.get_active_leaf();
        assert!(active.is_some());
        assert_eq!(active.unwrap().id, "p2");
    }

    #[test]
    fn test_pane_split_swap() {
        let first = PaneLayout::leaf("p1".into(), "g1".into());
        let second = PaneLayout::leaf("p2".into(), "g2".into());
        let mut split = PaneSplit::horizontal("s1".into(), first, second);
        split.swap();
        assert_eq!(split.first.find_leaf("p2").unwrap().id, "p2");
    }
}
