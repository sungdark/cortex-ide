use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BreadcrumbKind {
    Root,
    Directory,
    File,
    Symbol,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BreadcrumbSegment {
    pub id: String,
    pub label: String,
    pub path: PathBuf,
    pub kind: BreadcrumbKind,
    pub icon: Option<String>,
    pub is_last: bool,
}

impl BreadcrumbSegment {
    pub fn new(id: String, label: String, path: PathBuf, kind: BreadcrumbKind) -> Self {
        Self {
            id,
            label,
            path,
            kind,
            icon: None,
            is_last: false,
        }
    }

    pub fn root(label: String, path: PathBuf) -> Self {
        Self::new(format!("root-{}", label), label, path, BreadcrumbKind::Root)
    }

    pub fn directory(label: String, path: PathBuf) -> Self {
        Self::new(
            format!("dir-{}", label),
            label,
            path,
            BreadcrumbKind::Directory,
        )
    }

    pub fn file(label: String, path: PathBuf) -> Self {
        Self::new(format!("file-{}", label), label, path, BreadcrumbKind::File)
    }

    pub fn symbol(label: String, path: PathBuf) -> Self {
        Self::new(
            format!("sym-{}", label),
            label,
            path,
            BreadcrumbKind::Symbol,
        )
    }

    pub fn with_icon(mut self, icon: String) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn set_last(&mut self, is_last: bool) {
        self.is_last = is_last;
    }

    pub fn is_navigable(&self) -> bool {
        matches!(
            self.kind,
            BreadcrumbKind::Root | BreadcrumbKind::Directory | BreadcrumbKind::File
        )
    }
}

impl Default for BreadcrumbSegment {
    fn default() -> Self {
        Self {
            id: String::new(),
            label: String::new(),
            path: PathBuf::new(),
            kind: BreadcrumbKind::File,
            icon: None,
            is_last: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BreadcrumbState {
    pub segments: Vec<BreadcrumbSegment>,
    pub active_index: Option<usize>,
    pub show_symbols: bool,
    pub symbol_segments: Vec<BreadcrumbSegment>,
}

impl BreadcrumbState {
    pub fn new() -> Self {
        Self {
            segments: Vec::new(),
            active_index: None,
            show_symbols: true,
            symbol_segments: Vec::new(),
        }
    }

    pub fn from_path(path: &PathBuf, root_name: Option<&str>) -> Self {
        let mut state = Self::new();

        if let Some(name) = root_name {
            state
                .segments
                .push(BreadcrumbSegment::root(name.to_string(), path.clone()));
        }

        let ancestors: Vec<_> = path.ancestors().collect();
        for ancestor in ancestors.into_iter().rev() {
            if ancestor == PathBuf::new() {
                continue;
            }
            if let Some(name) = ancestor.file_name().and_then(|n| n.to_str()) {
                if !state.segments.iter().any(|s| s.label == name) {
                    let kind = if path == ancestor {
                        BreadcrumbKind::File
                    } else {
                        BreadcrumbKind::Directory
                    };
                    state.segments.push(BreadcrumbSegment::new(
                        format!("seg-{}", name),
                        name.to_string(),
                        ancestor.to_path_buf(),
                        kind,
                    ));
                }
            }
        }

        if let Some(last) = state.segments.last_mut() {
            last.is_last = true;
        }

        state
    }

    pub fn with_segment(mut self, segment: BreadcrumbSegment) -> Self {
        for s in &mut self.segments {
            s.is_last = false;
        }
        let mut segment = segment;
        segment.is_last = true;
        self.segments.push(segment);
        self
    }

    pub fn clear(&mut self) {
        self.segments.clear();
        self.symbol_segments.clear();
        self.active_index = None;
    }

    pub fn set_path(&mut self, path: &PathBuf, root_name: Option<&str>) {
        *self = Self::from_path(path, root_name);
    }

    pub fn set_symbols(&mut self, symbols: Vec<BreadcrumbSegment>) {
        self.symbol_segments = symbols;
        if let Some(last) = self.symbol_segments.last_mut() {
            last.is_last = true;
        }
    }

    pub fn set_active(&mut self, index: usize) -> bool {
        if index < self.segments.len() {
            self.active_index = Some(index);
            true
        } else {
            false
        }
    }

    pub fn clear_active(&mut self) {
        self.active_index = None;
    }

    pub fn get_full_path(&self) -> Option<PathBuf> {
        self.segments.last().map(|s| s.path.clone())
    }

    pub fn get_active_segment(&self) -> Option<&BreadcrumbSegment> {
        self.active_index.and_then(|i| self.segments.get(i))
    }

    pub fn all_segments(&self) -> Vec<&BreadcrumbSegment> {
        let mut all = Vec::new();
        all.extend(self.segments.iter());
        if self.show_symbols && !self.symbol_segments.is_empty() {
            all.extend(self.symbol_segments.iter());
        }
        all
    }

    pub fn separator(&self) -> &'static str {
        if cfg!(windows) {
            "\\"
        } else {
            "/"
        }
    }

    pub fn to_string_path(&self) -> String {
        self.segments
            .iter()
            .map(|s| s.label.as_str())
            .collect::<Vec<_>>()
            .join(self.separator())
    }
}

impl Default for BreadcrumbState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_breadcrumb_segment_creation() {
        let seg = BreadcrumbSegment::file("main.rs".into(), PathBuf::from("/src/main.rs"));
        assert_eq!(seg.label, "main.rs");
        assert_eq!(seg.kind, BreadcrumbKind::File);
        assert!(seg.is_navigable());
    }

    #[test]
    fn test_breadcrumb_segment_symbol() {
        let seg = BreadcrumbSegment::symbol("main".into(), PathBuf::from("/src/main.rs"));
        assert_eq!(seg.kind, BreadcrumbKind::Symbol);
        assert!(!seg.is_navigable());
    }

    #[test]
    fn test_breadcrumb_state_from_path() {
        let path = PathBuf::from("/home/user/project/src/main.rs");
        let state = BreadcrumbState::from_path(&path, Some("project"));
        assert!(!state.segments.is_empty());
        assert!(state.segments.first().unwrap().kind == BreadcrumbKind::Root);
    }

    #[test]
    fn test_breadcrumb_state_last_flag() {
        let mut state = BreadcrumbState::new();
        state = state
            .with_segment(BreadcrumbSegment::directory(
                "src".into(),
                PathBuf::from("/src"),
            ))
            .with_segment(BreadcrumbSegment::file(
                "main.rs".into(),
                PathBuf::from("/src/main.rs"),
            ));
        if let Some(last) = state.segments.last() {
            assert!(last.is_last);
        }
    }

    #[test]
    fn test_breadcrumb_state_set_active() {
        let mut state = BreadcrumbState::new();
        state = state
            .with_segment(BreadcrumbSegment::directory(
                "src".into(),
                PathBuf::from("/src"),
            ))
            .with_segment(BreadcrumbSegment::file(
                "main.rs".into(),
                PathBuf::from("/src/main.rs"),
            ));
        assert!(state.set_active(1));
        assert_eq!(state.active_index, Some(1));
    }

    #[test]
    fn test_breadcrumb_state_get_full_path() {
        let mut state = BreadcrumbState::new();
        state = state.with_segment(BreadcrumbSegment::file(
            "main.rs".into(),
            PathBuf::from("/src/main.rs"),
        ));
        let path = state.get_full_path();
        assert_eq!(path, Some(PathBuf::from("/src/main.rs")));
    }

    #[test]
    fn test_breadcrumb_state_symbols() {
        let mut state = BreadcrumbState::new();
        state.set_symbols(vec![BreadcrumbSegment::symbol(
            "main".into(),
            PathBuf::from("/tmp"),
        )]);
        assert_eq!(state.symbol_segments.len(), 1);
    }

    #[test]
    fn test_breadcrumb_state_to_string_path() {
        let mut state = BreadcrumbState::new();
        state = state
            .with_segment(BreadcrumbSegment::directory(
                "src".into(),
                PathBuf::from("/src"),
            ))
            .with_segment(BreadcrumbSegment::file(
                "main.rs".into(),
                PathBuf::from("/src/main.rs"),
            ));
        let path_str = state.to_string_path();
        assert!(path_str.contains("src"));
        assert!(path_str.contains("main.rs"));
    }
}
