use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TabKind {
    Editor,
    Terminal,
    Preview,
    Diff,
    Notebook,
    Settings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tab {
    pub id: String,
    pub title: String,
    pub path: Option<PathBuf>,
    pub kind: TabKind,
    pub is_dirty: bool,
    pub is_pinned: bool,
    pub is_preview: bool,
    pub view_state: Option<serde_json::Value>,
}

impl Tab {
    pub fn new(id: String, title: String, kind: TabKind) -> Self {
        Self {
            id,
            title,
            path: None,
            kind,
            is_dirty: false,
            is_pinned: false,
            is_preview: false,
            view_state: None,
        }
    }

    pub fn editor(id: String, path: PathBuf) -> Self {
        let title = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Untitled")
            .to_string();
        Self {
            id,
            title,
            path: Some(path),
            kind: TabKind::Editor,
            is_dirty: false,
            is_pinned: false,
            is_preview: false,
            view_state: None,
        }
    }

    pub fn terminal(id: String, title: String) -> Self {
        Self::new(id, title, TabKind::Terminal)
    }

    pub fn with_path(mut self, path: PathBuf) -> Self {
        self.path = Some(path);
        self
    }

    pub fn dirty(mut self) -> Self {
        self.is_dirty = true;
        self
    }

    pub fn pinned(mut self) -> Self {
        self.is_pinned = true;
        self
    }

    pub fn preview(mut self) -> Self {
        self.is_preview = true;
        self
    }

    pub fn set_dirty(&mut self, dirty: bool) {
        self.is_dirty = dirty;
    }

    pub fn set_pinned(&mut self, pinned: bool) {
        self.is_pinned = pinned;
    }

    pub fn update_title(&mut self, title: String) {
        self.title = title;
    }
}

impl Default for Tab {
    fn default() -> Self {
        Self::new(String::new(), "Untitled".into(), TabKind::Editor)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TabGroup {
    pub id: String,
    pub tabs: Vec<Tab>,
    pub active_tab_id: Option<String>,
}

impl TabGroup {
    pub fn new(id: String) -> Self {
        Self {
            id,
            tabs: Vec::new(),
            active_tab_id: None,
        }
    }

    pub fn add_tab(&mut self, tab: Tab) {
        if !self.tabs.iter().any(|t| t.id == tab.id) {
            self.tabs.push(tab);
        }
    }

    pub fn remove_tab(&mut self, id: &str) -> Option<Tab> {
        if let Some(pos) = self.tabs.iter().position(|t| t.id == id) {
            let removed = self.tabs.remove(pos);
            if self.active_tab_id.as_deref() == Some(id) {
                self.active_tab_id = self
                    .tabs
                    .get(pos)
                    .or_else(|| self.tabs.last())
                    .map(|t| t.id.clone());
            }
            Some(removed)
        } else {
            None
        }
    }

    pub fn set_active(&mut self, id: &str) -> bool {
        if self.tabs.iter().any(|t| t.id == id) {
            self.active_tab_id = Some(id.to_string());
            true
        } else {
            false
        }
    }

    pub fn get_active(&self) -> Option<&Tab> {
        self.active_tab_id
            .as_ref()
            .and_then(|id| self.tabs.iter().find(|t| &t.id == id))
    }

    pub fn get_tab(&self, id: &str) -> Option<&Tab> {
        self.tabs.iter().find(|t| t.id == id)
    }

    pub fn get_tab_mut(&mut self, id: &str) -> Option<&mut Tab> {
        self.tabs.iter_mut().find(|t| t.id == id)
    }

    pub fn has_tab(&self, id: &str) -> bool {
        self.tabs.iter().any(|t| t.id == id)
    }

    pub fn reorder(&mut self, from_idx: usize, to_idx: usize) {
        if from_idx < self.tabs.len() && to_idx < self.tabs.len() {
            let tab = self.tabs.remove(from_idx);
            self.tabs.insert(to_idx, tab);
        }
    }
}

impl Default for TabGroup {
    fn default() -> Self {
        Self::new(String::new())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TabState {
    pub groups: Vec<TabGroup>,
    pub active_group_id: Option<String>,
    pub recently_closed: VecDeque<Tab>,
}

impl TabState {
    pub fn new() -> Self {
        Self {
            groups: Vec::new(),
            active_group_id: None,
            recently_closed: VecDeque::with_capacity(20),
        }
    }

    pub fn with_group(mut self, group: TabGroup) -> Self {
        self.groups.push(group);
        self
    }

    pub fn add_group(&mut self, group: TabGroup) {
        let group_id = group.id.clone();
        if !self.groups.iter().any(|g| g.id == group_id) {
            self.groups.push(group);
            if self.active_group_id.is_none() {
                self.active_group_id = Some(group_id);
            }
        }
    }

    pub fn remove_group(&mut self, id: &str) -> Option<TabGroup> {
        if let Some(pos) = self.groups.iter().position(|g| g.id == id) {
            let removed = self.groups.remove(pos);
            if self.active_group_id.as_deref() == Some(id) {
                self.active_group_id = self.groups.first().map(|g| g.id.clone());
            }
            Some(removed)
        } else {
            None
        }
    }

    pub fn set_active_group(&mut self, id: &str) -> bool {
        if self.groups.iter().any(|g| g.id == id) {
            self.active_group_id = Some(id.to_string());
            true
        } else {
            false
        }
    }

    pub fn get_active_group(&self) -> Option<&TabGroup> {
        self.active_group_id
            .as_ref()
            .and_then(|id| self.groups.iter().find(|g| &g.id == id))
    }

    pub fn get_active_group_mut(&mut self) -> Option<&mut TabGroup> {
        self.active_group_id
            .as_ref()
            .and_then(|id| self.groups.iter_mut().find(|g| &g.id == id))
    }

    pub fn get_group(&self, id: &str) -> Option<&TabGroup> {
        self.groups.iter().find(|g| g.id == id)
    }

    pub fn get_group_mut(&mut self, id: &str) -> Option<&mut TabGroup> {
        self.groups.iter_mut().find(|g| g.id == id)
    }

    pub fn open_tab(&mut self, group_id: &str, tab: Tab) {
        if let Some(group) = self.get_group_mut(group_id) {
            group.add_tab(tab.clone());
            group.set_active(&tab.id);
        }
    }

    pub fn close_tab(&mut self, group_id: &str, tab_id: &str) -> Option<Tab> {
        if let Some(group) = self.get_group_mut(group_id) {
            if let Some(tab) = group.remove_tab(tab_id) {
                self.recently_closed.push_front(tab.clone());
                if self.recently_closed.len() > 20 {
                    self.recently_closed.pop_back();
                }
                Some(tab)
            } else {
                None
            }
        } else {
            None
        }
    }

    pub fn reopen_last_closed(&mut self) -> Option<Tab> {
        self.recently_closed.pop_front()
    }

    pub fn find_tab_by_path(&self, path: &PathBuf) -> Option<(&TabGroup, &Tab)> {
        for group in &self.groups {
            if let Some(tab) = group.tabs.iter().find(|t| t.path.as_ref() == Some(path)) {
                return Some((group, tab));
            }
        }
        None
    }

    pub fn total_tabs(&self) -> usize {
        self.groups.iter().map(|g| g.tabs.len()).sum()
    }

    pub fn group_count(&self) -> usize {
        self.groups.len()
    }
}

impl Default for TabState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tab_creation() {
        let tab = Tab::new("tab-1".into(), "main.rs".into(), TabKind::Editor);
        assert_eq!(tab.id, "tab-1");
        assert_eq!(tab.title, "main.rs");
        assert_eq!(tab.kind, TabKind::Editor);
        assert!(!tab.is_dirty);
    }

    #[test]
    fn test_tab_editor_factory() {
        let tab = Tab::editor("tab-1".into(), PathBuf::from("/src/main.rs"));
        assert_eq!(tab.title, "main.rs");
        assert_eq!(tab.path, Some(PathBuf::from("/src/main.rs")));
    }

    #[test]
    fn test_tab_group_operations() {
        let mut group = TabGroup::new("group-1".into());
        let tab = Tab::editor("tab-1".into(), PathBuf::from("/main.rs"));
        group.add_tab(tab);
        assert_eq!(group.tabs.len(), 1);
        assert!(group.set_active("tab-1"));
        assert!(group.get_active().is_some());
    }

    #[test]
    fn test_tab_group_remove() {
        let mut group = TabGroup::new("group-1".into());
        group.add_tab(Tab::editor("t1".into(), PathBuf::from("/a.rs")));
        group.add_tab(Tab::editor("t2".into(), PathBuf::from("/b.rs")));
        group.set_active("t1");
        let removed = group.remove_tab("t1");
        assert!(removed.is_some());
        assert_eq!(group.active_tab_id, Some("t2".into()));
    }

    #[test]
    fn test_tab_state_groups() {
        let mut state = TabState::new();
        state.add_group(TabGroup::new("g1".into()));
        state.add_group(TabGroup::new("g2".into()));
        assert_eq!(state.group_count(), 2);
    }

    #[test]
    fn test_tab_state_find_by_path() {
        let mut state = TabState::new();
        let mut group = TabGroup::new("g1".into());
        group.add_tab(Tab::editor("t1".into(), PathBuf::from("/src/main.rs")));
        state.add_group(group);
        let found = state.find_tab_by_path(&PathBuf::from("/src/main.rs"));
        assert!(found.is_some());
    }

    #[test]
    fn test_tab_state_close_and_reopen() {
        let mut state = TabState::new();
        let mut group = TabGroup::new("g1".into());
        group.add_tab(Tab::editor("t1".into(), PathBuf::from("/main.rs")));
        state.add_group(group);
        state.close_tab("g1", "t1");
        assert_eq!(state.recently_closed.len(), 1);
        let reopened = state.reopen_last_closed();
        assert!(reopened.is_some());
        assert_eq!(reopened.unwrap().id, "t1");
    }

    #[test]
    fn test_tab_dirty_flag() {
        let mut tab = Tab::editor("t1".into(), PathBuf::from("/main.rs"));
        assert!(!tab.is_dirty);
        tab.set_dirty(true);
        assert!(tab.is_dirty);
    }
}
