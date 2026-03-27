use crate::Cell;

/// Search match result
#[derive(Debug, Clone)]
pub struct SearchResult {
    pub row: usize,
    pub start_col: usize,
    pub end_col: usize,
}

/// Terminal search state
pub struct TerminalSearch {
    query: String,
    results: Vec<SearchResult>,
    current_index: usize,
    case_sensitive: bool,
    active: bool,
}

impl TerminalSearch {
    pub fn new() -> Self {
        Self {
            query: String::new(),
            results: Vec::new(),
            current_index: 0,
            case_sensitive: false,
            active: false,
        }
    }

    pub fn search(&mut self, query: &str, lines: &[Vec<Cell>]) {
        self.query = query.to_string();
        self.results.clear();
        self.current_index = 0;

        if query.is_empty() {
            self.active = false;
            return;
        }

        let search_query = if self.case_sensitive {
            query.to_string()
        } else {
            query.to_lowercase()
        };

        for (row, line) in lines.iter().enumerate() {
            let line_text: String = line.iter().map(|c| c.char).collect();
            let search_line = if self.case_sensitive {
                line_text.clone()
            } else {
                line_text.to_lowercase()
            };

            let mut col = 0;
            while let Some(pos) = search_line[col..].find(&search_query) {
                let start_col = col + pos;
                let end_col = start_col + search_query.len();
                self.results.push(SearchResult {
                    row,
                    start_col,
                    end_col,
                });
                col = end_col;
            }
        }

        self.active = !self.results.is_empty();
    }

    pub fn find_next(&mut self) -> Option<&SearchResult> {
        if self.results.is_empty() {
            return None;
        }

        self.current_index = (self.current_index + 1) % self.results.len();
        self.results.get(self.current_index)
    }

    pub fn find_previous(&mut self) -> Option<&SearchResult> {
        if self.results.is_empty() {
            return None;
        }

        if self.current_index == 0 {
            self.current_index = self.results.len() - 1;
        } else {
            self.current_index -= 1;
        }
        self.results.get(self.current_index)
    }

    pub fn current(&self) -> Option<&SearchResult> {
        self.results.get(self.current_index)
    }

    pub fn result_count(&self) -> usize {
        self.results.len()
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    pub fn clear(&mut self) {
        self.query.clear();
        self.results.clear();
        self.current_index = 0;
        self.active = false;
    }

    pub fn set_case_sensitive(&mut self, sensitive: bool) {
        self.case_sensitive = sensitive;
    }

    pub fn query(&self) -> &str {
        &self.query
    }
}

impl Default for TerminalSearch {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CellStyle, Color};

    fn make_cell(c: char) -> Cell {
        Cell {
            char: c,
            fg: Color::WHITE,
            bg: Color::BLACK,
            style: CellStyle::default(),
        }
    }

    fn make_line(text: &str) -> Vec<Cell> {
        text.chars().map(make_cell).collect()
    }

    #[test]
    fn test_basic_search() {
        let mut search = TerminalSearch::new();
        let lines = vec![make_line("hello world"), make_line("hello again")];

        search.search("hello", &lines);
        assert_eq!(search.result_count(), 2);
    }

    #[test]
    fn test_find_next() {
        let mut search = TerminalSearch::new();
        let lines = vec![make_line("test one test two")];

        search.search("test", &lines);

        let first = search.current().unwrap();
        assert_eq!(first.start_col, 0);

        search.find_next();
        let second = search.current().unwrap();
        assert_eq!(second.start_col, 9);
    }

    #[test]
    fn test_case_insensitive() {
        let mut search = TerminalSearch::new();
        let lines = vec![make_line("Hello HELLO hello")];

        search.search("hello", &lines);
        assert_eq!(search.result_count(), 3);
    }
}
