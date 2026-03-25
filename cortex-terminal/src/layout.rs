use std::sync::atomic::{AtomicU32, Ordering};

static PANE_ID_COUNTER: AtomicU32 = AtomicU32::new(0);

fn next_pane_id() -> u32 {
    PANE_ID_COUNTER.fetch_add(1, Ordering::SeqCst)
}

/// Pane identifier
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PaneId(pub u32);

/// Split direction
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplitDirection {
    Horizontal, // Side by side
    Vertical,   // Top and bottom
}

/// A terminal pane (leaf node)
#[derive(Debug, Clone)]
pub struct TerminalPane {
    pub id: PaneId,
    pub active: bool,
}

impl TerminalPane {
    pub fn new() -> Self {
        Self {
            id: PaneId(next_pane_id()),
            active: false,
        }
    }
}

impl Default for TerminalPane {
    fn default() -> Self {
        Self::new()
    }
}

/// A split containing two child nodes
#[derive(Debug, Clone)]
pub struct Split {
    pub direction: SplitDirection,
    pub ratio: f32, // 0.0 to 1.0 (position of split)
    pub first: PaneNode,
    pub second: PaneNode,
}

/// A node in the layout tree
#[derive(Debug, Clone)]
pub enum PaneNode {
    Pane(TerminalPane),
    Split(Box<Split>),
}

impl PaneNode {
    pub fn new_pane() -> Self {
        PaneNode::Pane(TerminalPane::new())
    }

    pub fn pane_count(&self) -> usize {
        match self {
            PaneNode::Pane(_) => 1,
            PaneNode::Split(split) => split.first.pane_count() + split.second.pane_count(),
        }
    }

    pub fn find_pane(&self, id: PaneId) -> Option<&TerminalPane> {
        match self {
            PaneNode::Pane(pane) if pane.id == id => Some(pane),
            PaneNode::Pane(_) => None,
            PaneNode::Split(split) => split
                .first
                .find_pane(id)
                .or_else(|| split.second.find_pane(id)),
        }
    }

    pub fn find_pane_mut(&mut self, id: PaneId) -> Option<&mut TerminalPane> {
        match self {
            PaneNode::Pane(pane) if pane.id == id => Some(pane),
            PaneNode::Pane(_) => None,
            PaneNode::Split(split) => split
                .first
                .find_pane_mut(id)
                .or_else(|| split.second.find_pane_mut(id)),
        }
    }

    pub fn active_pane(&self) -> Option<&TerminalPane> {
        match self {
            PaneNode::Pane(pane) if pane.active => Some(pane),
            PaneNode::Pane(_) => None,
            PaneNode::Split(split) => split
                .first
                .active_pane()
                .or_else(|| split.second.active_pane()),
        }
    }

    pub fn panes(&self) -> Vec<&TerminalPane> {
        match self {
            PaneNode::Pane(pane) => vec![pane],
            PaneNode::Split(split) => {
                let mut panes = split.first.panes();
                panes.extend(split.second.panes());
                panes
            }
        }
    }
}

/// Terminal layout manager
pub struct TerminalLayout {
    root: PaneNode,
}

impl TerminalLayout {
    pub fn new() -> Self {
        let mut pane = TerminalPane::new();
        pane.active = true;
        Self {
            root: PaneNode::Pane(pane),
        }
    }

    pub fn root(&self) -> &PaneNode {
        &self.root
    }

    pub fn root_mut(&mut self) -> &mut PaneNode {
        &mut self.root
    }

    pub fn active_pane(&self) -> Option<&TerminalPane> {
        self.root.active_pane()
    }

    pub fn active_pane_mut(&mut self, id: PaneId) -> Option<&mut TerminalPane> {
        self.root.find_pane_mut(id)
    }

    pub fn set_active(&mut self, id: PaneId) {
        let pane_ids: Vec<PaneId> = self.root.panes().iter().map(|p| p.id).collect();
        for pane_id in pane_ids {
            if let Some(p) = self.root.find_pane_mut(pane_id) {
                p.active = pane_id == id;
            }
        }
    }

    pub fn pane_count(&self) -> usize {
        self.root.pane_count()
    }
}

impl Default for TerminalLayout {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_single_pane() {
        let layout = TerminalLayout::new();
        assert_eq!(layout.pane_count(), 1);
        assert!(layout.active_pane().is_some());
    }

    #[test]
    fn test_pane_count() {
        let pane = PaneNode::new_pane();
        assert_eq!(pane.pane_count(), 1);

        let split = PaneNode::Split(Box::new(Split {
            direction: SplitDirection::Horizontal,
            ratio: 0.5,
            first: PaneNode::new_pane(),
            second: PaneNode::new_pane(),
        }));
        assert_eq!(split.pane_count(), 2);
    }

    #[test]
    fn test_find_pane() {
        let pane = PaneNode::new_pane();
        let id = match &pane {
            PaneNode::Pane(p) => p.id,
            _ => panic!("expected pane"),
        };

        assert!(pane.find_pane(id).is_some());
    }
}
