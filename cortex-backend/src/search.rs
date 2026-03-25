use anyhow::Result;
use regex::Regex;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Debug, Clone)]
pub struct SearchMatch {
    pub path: PathBuf,
    pub line_number: u64,
    pub line_content: String,
    pub start: usize,
    pub end: usize,
}

pub struct ContentSearch;

impl ContentSearch {
    pub fn new() -> Self {
        ContentSearch
    }

    pub fn search(pattern: &str, path: &Path) -> Result<Vec<SearchMatch>> {
        let regex = Regex::new(pattern)?;
        Self::search_with_regex(&regex, path)
    }

    pub fn search_with_regex(regex: &Regex, path: &Path) -> Result<Vec<SearchMatch>> {
        let mut matches = Vec::new();

        for entry in WalkDir::new(path).into_iter().filter_map(|e| e.ok()) {
            if entry.file_type().is_file() {
                let file_matches = Self::search_file(regex, entry.path())?;
                matches.extend(file_matches);
            }
        }

        Ok(matches)
    }

    fn search_file(regex: &Regex, path: &Path) -> Result<Vec<SearchMatch>> {
        use std::fs::File;
        use std::io::{BufRead, BufReader};

        let file = File::open(path)?;
        let reader = BufReader::new(file);
        let mut matches = Vec::new();

        for (idx, line_result) in reader.lines().enumerate() {
            let line = line_result?;
            for cap in regex.find_iter(&line) {
                matches.push(SearchMatch {
                    path: path.to_path_buf(),
                    line_number: (idx + 1) as u64,
                    line_content: line.clone(),
                    start: cap.start(),
                    end: cap.end(),
                });
            }
        }

        Ok(matches)
    }

    pub fn search_regex(pattern: &str, path: &Path) -> Result<Vec<SearchMatch>> {
        Self::search(pattern, path)
    }

    pub fn search_in_file(pattern: &str, file_path: &Path) -> Result<Vec<SearchMatch>> {
        let regex = Regex::new(pattern)?;
        Self::search_file(&regex, file_path)
    }

    pub fn search_with_context(
        pattern: &str,
        path: &Path,
        context_lines: usize,
    ) -> Result<Vec<SearchMatchWithContext>> {
        use std::fs::File;
        use std::io::{BufRead, BufReader};

        let regex = Regex::new(pattern)?;
        let mut results = Vec::new();

        for entry in WalkDir::new(path).into_iter().filter_map(|e| e.ok()) {
            if !entry.file_type().is_file() {
                continue;
            }

            let file = File::open(entry.path())?;
            let reader = BufReader::new(file);
            let lines: Vec<String> = reader.lines().filter_map(|l| l.ok()).collect();

            for (idx, line) in lines.iter().enumerate() {
                if regex.find(line).is_some() {
                    let start = idx.saturating_sub(context_lines);
                    let end = (idx + context_lines + 1).min(lines.len());

                    let context: Vec<(usize, String)> = lines[start..end]
                        .iter()
                        .enumerate()
                        .map(|(i, l)| (start + i + 1, l.clone()))
                        .collect();

                    results.push(SearchMatchWithContext {
                        path: entry.path().to_path_buf(),
                        line_number: idx as u64 + 1,
                        line_content: line.clone(),
                        context,
                    });
                }
            }
        }

        Ok(results)
    }
}

impl Default for ContentSearch {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub struct SearchMatchWithContext {
    pub path: PathBuf,
    pub line_number: u64,
    pub line_content: String,
    pub context: Vec<(usize, String)>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn test_search_in_file() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("test.rs");

        fs::write(
            &file_path,
            "fn main() {}\nfn test() {}\nfn main_test() {}\n",
        )
        .unwrap();

        let matches = ContentSearch::search_in_file("fn main", &file_path).unwrap();

        assert!(!matches.is_empty());
        assert_eq!(matches[0].line_number, 1);
    }

    #[test]
    fn test_search_directory() {
        let dir = tempdir().unwrap();
        let file1 = dir.path().join("a.rs");
        let file2 = dir.path().join("b.rs");

        fs::write(&file1, "fn hello() {}\n").unwrap();
        fs::write(&file2, "fn world() {}\n").unwrap();

        let matches = ContentSearch::search("fn", dir.path()).unwrap();
        assert_eq!(matches.len(), 2);
    }
}
