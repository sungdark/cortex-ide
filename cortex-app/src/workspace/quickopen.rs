use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum QuickOpenKind {
    File,
    Symbol,
    Command,
    Recent,
    Line,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuickOpenItem {
    pub id: String,
    pub label: String,
    pub description: Option<String>,
    pub detail: Option<String>,
    pub kind: QuickOpenKind,
    pub path: Option<PathBuf>,
    pub score: Option<f64>,
    pub matches: Vec<(usize, usize)>,
}

impl QuickOpenItem {
    pub fn new(id: String, label: String, kind: QuickOpenKind) -> Self {
        Self {
            id,
            label,
            description: None,
            detail: None,
            kind,
            path: None,
            score: None,
            matches: Vec::new(),
        }
    }

    pub fn file(label: String, path: PathBuf) -> Self {
        Self {
            id: format!("file-{}", label),
            label,
            description: Some(path.to_string_lossy().to_string()),
            detail: None,
            kind: QuickOpenKind::File,
            path: Some(path),
            score: None,
            matches: Vec::new(),
        }
    }

    pub fn symbol(label: String, detail: String) -> Self {
        Self {
            id: format!("sym-{}", label),
            label,
            description: None,
            detail: Some(detail),
            kind: QuickOpenKind::Symbol,
            path: None,
            score: None,
            matches: Vec::new(),
        }
    }

    pub fn command(label: String, description: String) -> Self {
        Self {
            id: format!("cmd-{}", label),
            label,
            description: Some(description),
            detail: None,
            kind: QuickOpenKind::Command,
            path: None,
            score: None,
            matches: Vec::new(),
        }
    }

    pub fn recent(label: String, path: PathBuf) -> Self {
        Self {
            id: format!("recent-{}", label),
            label,
            description: Some(path.to_string_lossy().to_string()),
            detail: None,
            kind: QuickOpenKind::Recent,
            path: Some(path),
            score: None,
            matches: Vec::new(),
        }
    }

    pub fn line(line_number: u32, content: String) -> Self {
        Self {
            id: format!("line-{}", line_number),
            label: content,
            description: Some(format!("Line {}", line_number)),
            detail: None,
            kind: QuickOpenKind::Line,
            path: None,
            score: None,
            matches: Vec::new(),
        }
    }

    pub fn with_score(mut self, score: f64) -> Self {
        self.score = Some(score);
        self
    }

    pub fn with_matches(mut self, matches: Vec<(usize, usize)>) -> Self {
        self.matches = matches;
        self
    }

    pub fn with_description(mut self, desc: String) -> Self {
        self.description = Some(desc);
        self
    }

    pub fn with_detail(mut self, detail: String) -> Self {
        self.detail = Some(detail);
        self
    }
}

impl Default for QuickOpenItem {
    fn default() -> Self {
        Self::new(String::new(), String::new(), QuickOpenKind::File)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuickOpenState {
    pub query: String,
    pub items: Vec<QuickOpenItem>,
    pub filtered_items: Vec<QuickOpenItem>,
    pub selected_index: usize,
    pub is_open: bool,
    pub mode: QuickOpenKind,
    pub max_results: usize,
}

impl QuickOpenState {
    pub fn new() -> Self {
        Self {
            query: String::new(),
            items: Vec::new(),
            filtered_items: Vec::new(),
            selected_index: 0,
            is_open: false,
            mode: QuickOpenKind::File,
            max_results: 50,
        }
    }

    pub fn with_items(mut self, items: Vec<QuickOpenItem>) -> Self {
        self.items = items;
        self
    }

    pub fn open(&mut self) {
        self.is_open = true;
        self.query.clear();
        self.selected_index = 0;
    }

    pub fn close(&mut self) {
        self.is_open = false;
        self.query.clear();
        self.filtered_items.clear();
        self.selected_index = 0;
    }

    pub fn toggle(&mut self) {
        if self.is_open {
            self.close();
        } else {
            self.open();
        }
    }

    pub fn set_query(&mut self, query: String) {
        self.query = query;
        self.filter();
    }

    pub fn set_mode(&mut self, mode: QuickOpenKind) {
        self.mode = mode;
        self.query.clear();
        self.filter();
    }

    pub fn add_items(&mut self, items: Vec<QuickOpenItem>) {
        self.items.extend(items);
    }

    pub fn clear_items(&mut self) {
        self.items.clear();
        self.filtered_items.clear();
    }

    pub fn filter(&mut self) {
        if self.query.is_empty() {
            self.filtered_items = self.items.iter().take(self.max_results).cloned().collect();
        } else {
            let query_lower = self.query.to_lowercase();
            let mut scored: Vec<_> = self
                .items
                .iter()
                .filter_map(|item| {
                    let label_lower = item.label.to_lowercase();
                    if let Some(score) = Self::fuzzy_match(&label_lower, &query_lower) {
                        Some((item.clone(), score))
                    } else {
                        None
                    }
                })
                .collect();

            scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
            self.filtered_items = scored
                .into_iter()
                .take(self.max_results)
                .map(|(item, _)| item)
                .collect();
        }
        self.selected_index = 0;
    }

    fn fuzzy_match(text: &str, query: &str) -> Option<f64> {
        let query_chars: Vec<char> = query.chars().collect();
        let text_chars: Vec<char> = text.chars().collect();

        if query_chars.is_empty() {
            return Some(1.0);
        }

        let mut query_idx = 0;
        let mut consecutive_bonus = 0.0;
        let mut total_score = 0.0;

        for (i, &ch) in text_chars.iter().enumerate() {
            if query_idx < query_chars.len() && ch == query_chars[query_idx] {
                let pos_bonus = 1.0 / (i + 1) as f64;
                let word_start_bonus = if i == 0
                    || text_chars[i - 1].is_whitespace()
                    || text_chars[i - 1].is_uppercase()
                {
                    0.5
                } else {
                    0.0
                };
                total_score += pos_bonus + consecutive_bonus + word_start_bonus;
                consecutive_bonus = 0.1;
                query_idx += 1;
            } else {
                consecutive_bonus = 0.0;
            }
        }

        if query_idx == query_chars.len() {
            Some(total_score / query_chars.len() as f64)
        } else {
            None
        }
    }

    pub fn select_next(&mut self) {
        if !self.filtered_items.is_empty() {
            self.selected_index = (self.selected_index + 1) % self.filtered_items.len();
        }
    }

    pub fn select_prev(&mut self) {
        if !self.filtered_items.is_empty() {
            self.selected_index = if self.selected_index == 0 {
                self.filtered_items.len() - 1
            } else {
                self.selected_index - 1
            };
        }
    }

    pub fn select_first(&mut self) {
        self.selected_index = 0;
    }

    pub fn select_last(&mut self) {
        if !self.filtered_items.is_empty() {
            self.selected_index = self.filtered_items.len() - 1;
        }
    }

    pub fn get_selected(&self) -> Option<&QuickOpenItem> {
        self.filtered_items.get(self.selected_index)
    }

    pub fn result_count(&self) -> usize {
        self.filtered_items.len()
    }
}

impl Default for QuickOpenState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_quick_open_item_file() {
        let item = QuickOpenItem::file("main.rs".into(), PathBuf::from("/src/main.rs"));
        assert_eq!(item.label, "main.rs");
        assert_eq!(item.kind, QuickOpenKind::File);
        assert!(item.path.is_some());
    }

    #[test]
    fn test_quick_open_item_symbol() {
        let item = QuickOpenItem::symbol("main".into(), "fn main()".into());
        assert_eq!(item.kind, QuickOpenKind::Symbol);
        assert_eq!(item.detail, Some("fn main()".into()));
    }

    #[test]
    fn test_quick_open_state_filter() {
        let mut state = QuickOpenState::new();
        state = state.with_items(vec![
            QuickOpenItem::file("main.rs".into(), PathBuf::from("/main.rs")),
            QuickOpenItem::file("lib.rs".into(), PathBuf::from("/lib.rs")),
            QuickOpenItem::file("test.rs".into(), PathBuf::from("/test.rs")),
        ]);
        state.set_query("main".into());
        assert!(!state.filtered_items.is_empty());
    }

    #[test]
    fn test_quick_open_state_navigation() {
        let mut state = QuickOpenState::new();
        state = state.with_items(vec![
            QuickOpenItem::file("a.rs".into(), PathBuf::from("/a.rs")),
            QuickOpenItem::file("b.rs".into(), PathBuf::from("/b.rs")),
        ]);
        state.filter();
        state.select_next();
        assert_eq!(state.selected_index, 1);
        state.select_next();
        assert_eq!(state.selected_index, 0);
    }

    #[test]
    fn test_quick_open_state_toggle() {
        let mut state = QuickOpenState::new();
        assert!(!state.is_open);
        state.toggle();
        assert!(state.is_open);
        state.toggle();
        assert!(!state.is_open);
    }

    #[test]
    fn test_fuzzy_match() {
        let score = QuickOpenState::fuzzy_match("main.rs", "main");
        assert!(score.is_some());
        let no_match = QuickOpenState::fuzzy_match("test.rs", "xyz");
        assert!(no_match.is_none());
    }

    #[test]
    fn test_quick_open_get_selected() {
        let mut state = QuickOpenState::new();
        state = state.with_items(vec![
            QuickOpenItem::file("a.rs".into(), PathBuf::from("/a.rs")),
            QuickOpenItem::file("b.rs".into(), PathBuf::from("/b.rs")),
        ]);
        state.filter();
        let selected = state.get_selected();
        assert!(selected.is_some());
        assert_eq!(selected.unwrap().label, "a.rs");
        state.select_next();
        assert_eq!(state.get_selected().unwrap().label, "b.rs");
    }

    #[test]
    fn test_quick_open_max_results() {
        let mut state = QuickOpenState::new();
        state.max_results = 2;
        let items: Vec<_> = (0..10)
            .map(|i| {
                QuickOpenItem::file(
                    format!("file{}.rs", i),
                    PathBuf::from(format!("/file{}.rs", i)),
                )
            })
            .collect();
        state = state.with_items(items);
        state.filter();
        assert_eq!(state.filtered_items.len(), 2);
    }
}
