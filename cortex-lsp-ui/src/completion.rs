use crate::{CompletionItem, CompletionItemKind};

/// Completion dropdown state
pub struct CompletionDropdown {
    items: Vec<CompletionItem>,
    filtered_items: Vec<(usize, CompletionItem)>,
    selected_index: usize,
    query: String,
    visible: bool,
}

impl CompletionDropdown {
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            filtered_items: Vec::new(),
            selected_index: 0,
            query: String::new(),
            visible: false,
        }
    }

    pub fn set_items(&mut self, items: Vec<CompletionItem>) {
        self.items = items;
        self.apply_filter();
    }

    pub fn set_query(&mut self, query: &str) {
        self.query = query.to_lowercase();
        self.apply_filter();
    }

    pub fn select_next(&mut self) {
        if !self.filtered_items.is_empty() {
            self.selected_index = (self.selected_index + 1) % self.filtered_items.len();
        }
    }

    pub fn select_previous(&mut self) {
        if !self.filtered_items.is_empty() {
            self.selected_index = self.selected_index.saturating_sub(1);
        }
    }

    pub fn selected_item(&self) -> Option<&CompletionItem> {
        self.filtered_items
            .get(self.selected_index)
            .map(|(_, item)| item)
    }

    pub fn filtered_items(&self) -> impl Iterator<Item = &CompletionItem> {
        self.filtered_items.iter().map(|(_, item)| item)
    }

    pub fn filtered_len(&self) -> usize {
        self.filtered_items.len()
    }

    pub fn selected_index(&self) -> usize {
        self.selected_index
    }

    pub fn is_visible(&self) -> bool {
        self.visible && !self.filtered_items.is_empty()
    }

    pub fn show(&mut self) {
        self.visible = true;
    }

    pub fn hide(&mut self) {
        self.visible = false;
        self.query.clear();
        self.selected_index = 0;
    }

    fn apply_filter(&mut self) {
        let query = &self.query;
        self.filtered_items = self
            .items
            .iter()
            .enumerate()
            .filter(|(_, item)| self.matches_filter(&item.label))
            .map(|(i, item)| (i, item.clone()))
            .collect();

        let scored: Vec<_> = self
            .filtered_items
            .iter()
            .map(|(i, item)| (*i, Self::score_item_static(query, item)))
            .collect();

        self.filtered_items.sort_by(|a, b| {
            let score_a = scored
                .iter()
                .find(|(i, _)| *i == a.0)
                .map(|(_, s)| *s)
                .unwrap_or(0);
            let score_b = scored
                .iter()
                .find(|(i, _)| *i == b.0)
                .map(|(_, s)| *s)
                .unwrap_or(0);
            score_b.cmp(&score_a)
        });

        self.selected_index = 0;
    }

    fn matches_filter(&self, label: &str) -> bool {
        if self.query.is_empty() {
            return true;
        }

        let label_lower = label.to_lowercase();

        label_lower.starts_with(&self.query)
            || label_lower.contains(&self.query)
            || self.fuzzy_match(&label_lower, &self.query)
    }

    fn fuzzy_match(&self, text: &str, query: &str) -> bool {
        let mut text_chars = text.chars();
        for query_char in query.chars() {
            loop {
                match text_chars.next() {
                    Some(c) if c == query_char => break,
                    Some(_) => continue,
                    None => return false,
                }
            }
        }
        true
    }

    fn score_item_static(query: &str, item: &CompletionItem) -> usize {
        let mut score = 0;

        if item.label.to_lowercase().starts_with(query) {
            score += 100;
        }

        score += match item.kind {
            CompletionItemKind::Function => 50,
            CompletionItemKind::Method => 45,
            CompletionItemKind::Variable => 40,
            CompletionItemKind::Field => 35,
            CompletionItemKind::Class => 30,
            CompletionItemKind::Keyword => 20,
            _ => 10,
        };

        score
    }
}

impl Default for CompletionDropdown {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_item(label: &str, kind: CompletionItemKind) -> CompletionItem {
        CompletionItem {
            label: label.to_string(),
            kind,
            detail: None,
            documentation: None,
            insert_text: None,
        }
    }

    #[test]
    fn test_filter_prefix_match() {
        let mut dropdown = CompletionDropdown::new();
        dropdown.set_items(vec![
            make_item("hello", CompletionItemKind::Function),
            make_item("world", CompletionItemKind::Function),
            make_item("help", CompletionItemKind::Function),
        ]);

        dropdown.set_query("he");
        assert_eq!(dropdown.filtered_len(), 2);
    }

    #[test]
    fn test_filter_empty_query() {
        let mut dropdown = CompletionDropdown::new();
        dropdown.set_items(vec![
            make_item("hello", CompletionItemKind::Function),
            make_item("world", CompletionItemKind::Function),
        ]);

        dropdown.set_query("");
        assert_eq!(dropdown.filtered_len(), 2);
    }

    #[test]
    fn test_fuzzy_match() {
        let mut dropdown = CompletionDropdown::new();
        dropdown.set_items(vec![make_item(
            "handleSubmit",
            CompletionItemKind::Function,
        )]);

        dropdown.set_query("hsm");
        assert_eq!(dropdown.filtered_len(), 1);
    }

    #[test]
    fn test_navigation() {
        let mut dropdown = CompletionDropdown::new();
        dropdown.set_items(vec![
            make_item("a", CompletionItemKind::Function),
            make_item("b", CompletionItemKind::Function),
            make_item("c", CompletionItemKind::Function),
        ]);
        dropdown.show();

        assert!(dropdown.is_visible());
        assert_eq!(dropdown.selected_index(), 0);

        dropdown.select_next();
        assert_eq!(dropdown.selected_index(), 1);

        dropdown.select_next();
        assert_eq!(dropdown.selected_index(), 2);

        dropdown.select_next();
        assert_eq!(dropdown.selected_index(), 0);
    }

    #[test]
    fn test_navigation_single_item() {
        let mut dropdown = CompletionDropdown::new();
        dropdown.set_items(vec![make_item("a", CompletionItemKind::Function)]);
        dropdown.show();

        dropdown.select_next();
        assert_eq!(dropdown.selected_index(), 0);
    }

    #[test]
    fn test_navigation_previous() {
        let mut dropdown = CompletionDropdown::new();
        dropdown.set_items(vec![
            make_item("a", CompletionItemKind::Function),
            make_item("b", CompletionItemKind::Function),
        ]);
        dropdown.show();

        dropdown.select_next();
        assert_eq!(dropdown.selected_index(), 1);

        dropdown.select_previous();
        assert_eq!(dropdown.selected_index(), 0);

        dropdown.select_previous();
        assert_eq!(dropdown.selected_index(), 0);
    }

    #[test]
    fn test_visibility() {
        let mut dropdown = CompletionDropdown::new();
        dropdown.set_items(vec![make_item("a", CompletionItemKind::Function)]);
        assert!(!dropdown.is_visible());

        dropdown.show();
        assert!(dropdown.is_visible());

        dropdown.hide();
        assert!(!dropdown.is_visible());
    }

    #[test]
    fn test_hide_clears_state() {
        let mut dropdown = CompletionDropdown::new();
        dropdown.set_items(vec![make_item("a", CompletionItemKind::Function)]);
        dropdown.set_query("test");
        dropdown.select_next();
        dropdown.show();

        dropdown.hide();
        assert!(!dropdown.is_visible());
        assert!(dropdown.query.is_empty());
        assert_eq!(dropdown.selected_index(), 0);
    }

    #[test]
    fn test_selected_item() {
        let mut dropdown = CompletionDropdown::new();
        dropdown.set_items(vec![
            make_item("alpha", CompletionItemKind::Function),
            make_item("beta", CompletionItemKind::Function),
        ]);
        dropdown.show();

        let item = dropdown.selected_item();
        assert!(item.is_some());
        assert_eq!(item.unwrap().label, "alpha");

        dropdown.select_next();
        let item = dropdown.selected_item();
        assert_eq!(item.unwrap().label, "beta");
    }

    #[test]
    fn test_ranking_by_kind() {
        let mut dropdown = CompletionDropdown::new();
        dropdown.set_items(vec![
            make_item("test_keyword", CompletionItemKind::Keyword),
            make_item("test_func", CompletionItemKind::Function),
            make_item("test_var", CompletionItemKind::Variable),
        ]);

        dropdown.set_query("test");
        let items: Vec<_> = dropdown.filtered_items().collect();

        assert_eq!(items[0].label, "test_func");
    }

    #[test]
    fn test_prefix_score_higher() {
        let mut dropdown = CompletionDropdown::new();
        dropdown.set_items(vec![
            make_item("myFunction", CompletionItemKind::Function),
            make_item("anotherFunction", CompletionItemKind::Function),
        ]);

        dropdown.set_query("my");
        let items: Vec<_> = dropdown.filtered_items().collect();

        assert_eq!(items.first().unwrap().label, "myFunction");
    }

    #[test]
    fn test_empty_items() {
        let mut dropdown = CompletionDropdown::new();
        dropdown.show();

        assert!(!dropdown.is_visible());
        assert_eq!(dropdown.filtered_len(), 0);
        assert!(dropdown.selected_item().is_none());
    }
}
