use crate::editor_buffer::EditorBuffer;

/// Search match result
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Match {
    pub line: usize,
    pub start_col: usize,
    pub end_col: usize,
}

/// Search options
#[derive(Debug, Clone)]
pub struct SearchOptions {
    pub case_sensitive: bool,
    pub whole_word: bool,
    pub use_regex: bool,
}

impl Default for SearchOptions {
    fn default() -> Self {
        Self {
            case_sensitive: false,
            whole_word: false,
            use_regex: false,
        }
    }
}

impl EditorBuffer {
    /// Find next occurrence of pattern starting from cursor position.
    /// Wraps around to beginning if not found after cursor.
    pub fn find_next(&self, pattern: &str, options: &SearchOptions) -> Option<Match> {
        let cursor = self.cursor();
        let text = self.text();
        let lines: Vec<&str> = text.lines().collect();

        if let Some(m) = self.search_from(&lines, pattern, options, cursor.line, cursor.column) {
            return Some(m);
        }

        self.search_from(&lines, pattern, options, 0, 0)
            .filter(|m| {
                m.line < cursor.line || (m.line == cursor.line && m.start_col < cursor.column)
            })
    }

    /// Find previous occurrence of pattern from cursor position.
    /// Wraps around to end if not found before cursor.
    pub fn find_previous(&self, pattern: &str, options: &SearchOptions) -> Option<Match> {
        let cursor = self.cursor();
        let text = self.text();
        let lines: Vec<&str> = text.lines().collect();
        let matches = self.collect_all_matches(&lines, pattern, options);

        let mut prev_match: Option<Match> = None;
        let mut fallback: Option<Match> = None;

        for m in matches {
            if m.line < cursor.line || (m.line == cursor.line && m.start_col < cursor.column) {
                prev_match = Some(m);
            } else if fallback.is_none() {
                fallback = Some(m);
            }
        }

        prev_match.or(fallback)
    }

    /// Find all occurrences of pattern
    pub fn find_all(&self, pattern: &str, options: &SearchOptions) -> Vec<Match> {
        let text = self.text();
        let lines: Vec<&str> = text.lines().collect();
        self.collect_all_matches(&lines, pattern, options)
    }

    /// Replace next match, returns true if replacement was made.
    pub fn replace_next(
        &mut self,
        pattern: &str,
        replacement: &str,
        options: &SearchOptions,
    ) -> bool {
        if let Some(m) = self.find_next(pattern, options) {
            self.replace_match(m, replacement);
            true
        } else {
            false
        }
    }

    /// Replace all matches, returns count of replacements.
    pub fn replace_all(
        &mut self,
        pattern: &str,
        replacement: &str,
        options: &SearchOptions,
    ) -> usize {
        let matches = self.find_all(pattern, options);
        let count = matches.len();
        for m in matches.into_iter().rev() {
            self.replace_match(m, replacement);
        }
        count
    }

    fn search_from(
        &self,
        lines: &[&str],
        pattern: &str,
        options: &SearchOptions,
        start_line: usize,
        start_col: usize,
    ) -> Option<Match> {
        let pattern_len = pattern.len();
        if pattern_len == 0 {
            return None;
        }

        for (line_idx, &line_text) in lines.iter().enumerate() {
            if line_idx < start_line {
                continue;
            }

            let search_start = if line_idx == start_line { start_col } else { 0 };
            let matches = Self::search_text(line_text, pattern, options);

            for (start, end) in matches {
                if start >= search_start {
                    return Some(Match {
                        line: line_idx,
                        start_col: start,
                        end_col: end,
                    });
                }
            }
        }

        None
    }

    fn search_text(text: &str, pattern: &str, options: &SearchOptions) -> Vec<(usize, usize)> {
        let mut results = Vec::new();
        let pattern_len = pattern.len();

        if pattern_len == 0 {
            return results;
        }

        if options.use_regex {
            let pattern = if options.case_sensitive {
                regex::Regex::new(pattern).ok()
            } else {
                regex::RegexBuilder::new(pattern)
                    .case_insensitive(true)
                    .build()
                    .ok()
            };

            if let Some(re) = pattern {
                for cap in re.find_iter(text) {
                    let start = cap.start();
                    let end = cap.end();
                    if options.whole_word && !Self::is_whole_word(text, start, end) {
                        continue;
                    }
                    results.push((start, end));
                }
            }
        } else {
            let search_text = if options.case_sensitive {
                text.to_string()
            } else {
                text.to_lowercase()
            };
            let search_pattern = if options.case_sensitive {
                pattern.to_string()
            } else {
                pattern.to_lowercase()
            };

            let mut pos = 0;
            while let Some(offset) = search_text[pos..].find(&search_pattern) {
                let start = pos + offset;
                let end = start + pattern_len;

                if options.whole_word && !Self::is_whole_word(text, start, end) {
                    pos = end;
                    continue;
                }

                results.push((start, end));
                pos = end;
            }
        }

        results
    }

    fn is_whole_word(text: &str, start: usize, end: usize) -> bool {
        let is_word_char = |c: char| c.is_alphanumeric() || c == '_';

        let before_ok = start == 0
            || text
                .chars()
                .nth(start.saturating_sub(1))
                .map_or(true, |c| !is_word_char(c));

        let after_ok =
            end >= text.len() || text.chars().nth(end).map_or(true, |c| !is_word_char(c));

        before_ok && after_ok
    }

    fn collect_all_matches(
        &self,
        lines: &[&str],
        pattern: &str,
        options: &SearchOptions,
    ) -> Vec<Match> {
        let mut matches = Vec::new();

        for (line_idx, &line_text) in lines.iter().enumerate() {
            let positions = Self::search_text(line_text, pattern, options);
            for (start, end) in positions {
                matches.push(Match {
                    line: line_idx,
                    start_col: start,
                    end_col: end,
                });
            }
        }

        matches
    }

    fn replace_match(&mut self, m: Match, replacement: &str) {
        let text = self.text();
        let lines: Vec<&str> = text.lines().collect();

        if let Some(line_text) = lines.get(m.line) {
            let before = &line_text[..m.start_col];
            let after = &line_text[m.end_col..];
            let new_line = format!("{}{}{}", before, replacement, after);

            let mut new_lines: Vec<String> = lines.iter().map(|&s| s.to_string()).collect();
            new_lines[m.line] = new_line;
            let new_text = new_lines.join("\n");

            self.set_text(&new_text);
            self.set_cursor_position(m.line, m.start_col + replacement.len());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_next_basic() {
        let buf = EditorBuffer::from_text("Hello World\nHello Rust");
        let options = SearchOptions::default();

        let m = buf.find_next("Hello", &options);
        assert_eq!(
            m,
            Some(Match {
                line: 0,
                start_col: 0,
                end_col: 5
            })
        );

        let mut buf2 = EditorBuffer::from_text("Hello World\nHello Rust");
        buf2.set_cursor_position(0, 6);
        let m2 = buf2.find_next("Hello", &options);
        assert_eq!(
            m2,
            Some(Match {
                line: 1,
                start_col: 0,
                end_col: 5
            })
        );
    }

    #[test]
    fn test_find_next_wrap_around() {
        let mut buf = EditorBuffer::from_text("Hello World");
        buf.set_cursor_position(0, 10);
        let options = SearchOptions::default();

        let m = buf.find_next("Hello", &options);
        assert_eq!(
            m,
            Some(Match {
                line: 0,
                start_col: 0,
                end_col: 5
            })
        );
    }

    #[test]
    fn test_find_previous() {
        let mut buf = EditorBuffer::from_text("Hello World\nHello Rust");
        buf.set_cursor_position(1, 5);
        let options = SearchOptions::default();

        let m = buf.find_previous("Hello", &options);
        assert_eq!(
            m,
            Some(Match {
                line: 1,
                start_col: 0,
                end_col: 5
            })
        );

        let mut buf2 = EditorBuffer::from_text("Hello World\nHello Rust");
        buf2.set_cursor_position(1, 0);
        let m2 = buf2.find_previous("Hello", &options);
        assert_eq!(
            m2,
            Some(Match {
                line: 0,
                start_col: 0,
                end_col: 5
            })
        );
    }

    #[test]
    fn test_find_all() {
        let buf = EditorBuffer::from_text("Hello World\nHello Rust\nHello Test");
        let options = SearchOptions::default();

        let matches = buf.find_all("Hello", &options);
        assert_eq!(matches.len(), 3);
        assert_eq!(matches[0].line, 0);
        assert_eq!(matches[1].line, 1);
        assert_eq!(matches[2].line, 2);
    }

    #[test]
    fn test_case_insensitive() {
        let buf = EditorBuffer::from_text("hello WORLD");
        let options = SearchOptions {
            case_sensitive: false,
            whole_word: false,
            use_regex: false,
        };

        let m = buf.find_next("HELLO", &options);
        assert_eq!(
            m,
            Some(Match {
                line: 0,
                start_col: 0,
                end_col: 5
            })
        );

        let m2 = buf.find_next("world", &options);
        assert_eq!(
            m2,
            Some(Match {
                line: 0,
                start_col: 6,
                end_col: 11
            })
        );
    }

    #[test]
    fn test_case_sensitive() {
        let buf = EditorBuffer::from_text("Hello hello HELLO");
        let options = SearchOptions {
            case_sensitive: true,
            whole_word: false,
            use_regex: false,
        };

        let m = buf.find_next("hello", &options);
        assert_eq!(
            m,
            Some(Match {
                line: 0,
                start_col: 6,
                end_col: 11
            })
        );
    }

    #[test]
    fn test_whole_word() {
        let buf = EditorBuffer::from_text("Hello HelloWorld hello");
        let options = SearchOptions {
            case_sensitive: false,
            whole_word: true,
            use_regex: false,
        };

        let matches = buf.find_all("hello", &options);
        assert_eq!(matches.len(), 2);
        assert_eq!(matches[0].start_col, 0);
        assert_eq!(matches[1].start_col, 17);
    }

    #[test]
    fn test_replace_next() {
        let mut buf = EditorBuffer::from_text("Hello World");
        let options = SearchOptions::default();

        let replaced = buf.replace_next("World", "Rust", &options);
        assert!(replaced);
        assert_eq!(buf.text(), "Hello Rust");
        assert_eq!(buf.cursor().column, 10);
    }

    #[test]
    fn test_replace_all() {
        let mut buf = EditorBuffer::from_text("foo bar foo baz foo");
        let options = SearchOptions::default();

        let count = buf.replace_all("foo", "qux", &options);
        assert_eq!(count, 3);
        assert_eq!(buf.text(), "qux bar qux baz qux");
    }

    #[test]
    fn test_regex_search() {
        let buf = EditorBuffer::from_text("test123 abc456");
        let options = SearchOptions {
            case_sensitive: false,
            whole_word: false,
            use_regex: true,
        };

        let m = buf.find_next(r"\d+", &options);
        assert_eq!(
            m,
            Some(Match {
                line: 0,
                start_col: 4,
                end_col: 7
            })
        );
    }

    #[test]
    fn test_empty_pattern() {
        let buf = EditorBuffer::from_text("Hello World");
        let options = SearchOptions::default();

        let m = buf.find_next("", &options);
        assert_eq!(m, None);
    }

    #[test]
    fn test_not_found() {
        let buf = EditorBuffer::from_text("Hello World");
        let options = SearchOptions::default();

        let m = buf.find_next("Rust", &options);
        assert_eq!(m, None);
    }
}
