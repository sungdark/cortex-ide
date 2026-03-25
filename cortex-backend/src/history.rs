use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};
use tracing::{debug, info};

const MAX_HISTORY_SIZE: usize = 100;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub path: PathBuf,
    pub accessed_at: u64,
    pub open_count: u32,
    pub last_cursor_line: Option<u32>,
    pub last_cursor_column: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectHistory {
    pub path: PathBuf,
    pub name: String,
    pub accessed_at: u64,
    pub open_count: u32,
    pub last_active_file: Option<PathBuf>,
    pub expanded_folders: Vec<PathBuf>,
}

pub struct History {
    files: VecDeque<HistoryEntry>,
    projects: VecDeque<ProjectHistory>,
    max_files: usize,
    max_projects: usize,
}

impl History {
    pub fn new() -> Self {
        Self {
            files: VecDeque::with_capacity(MAX_HISTORY_SIZE),
            projects: VecDeque::with_capacity(MAX_HISTORY_SIZE),
            max_files: 50,
            max_projects: 20,
        }
    }

    pub fn with_capacity(max_files: usize, max_projects: usize) -> Self {
        Self {
            files: VecDeque::with_capacity(max_files),
            projects: VecDeque::with_capacity(max_projects),
            max_files,
            max_projects,
        }
    }

    fn current_timestamp() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64
    }

    pub fn record_file_access(&mut self, path: &Path) {
        self.record_file_access_with_cursor(path, None, None)
    }

    pub fn record_file_access_with_cursor(
        &mut self,
        path: &Path,
        cursor_line: Option<u32>,
        cursor_column: Option<u32>,
    ) {
        let timestamp = Self::current_timestamp();

        if let Some(pos) = self.files.iter().position(|e| e.path == path) {
            let entry = &mut self.files[pos];
            entry.accessed_at = timestamp;
            entry.open_count += 1;
            if let Some(line) = cursor_line {
                entry.last_cursor_line = Some(line);
            }
            if let Some(col) = cursor_column {
                entry.last_cursor_column = Some(col);
            }

            let entry = self.files.remove(pos).unwrap();
            self.files.push_front(entry);
        } else {
            let entry = HistoryEntry {
                path: path.to_path_buf(),
                accessed_at: timestamp,
                open_count: 1,
                last_cursor_line: cursor_line,
                last_cursor_column: cursor_column,
            };
            self.files.push_front(entry);
        }

        while self.files.len() > self.max_files {
            self.files.pop_back();
        }

        debug!("Recorded file access: {:?}", path);
    }

    pub fn record_project_access(&mut self, path: &Path, active_file: Option<&Path>) {
        let timestamp = Self::current_timestamp();
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("project")
            .to_string();

        if let Some(pos) = self.projects.iter().position(|p| p.path == path) {
            let project = &mut self.projects[pos];
            project.accessed_at = timestamp;
            project.open_count += 1;
            if let Some(file) = active_file {
                project.last_active_file = Some(file.to_path_buf());
            }

            let project = self.projects.remove(pos).unwrap();
            self.projects.push_front(project);
        } else {
            let project = ProjectHistory {
                path: path.to_path_buf(),
                name,
                accessed_at: timestamp,
                open_count: 1,
                last_active_file: active_file.map(|p| p.to_path_buf()),
                expanded_folders: vec![],
            };
            self.projects.push_front(project);
        }

        while self.projects.len() > self.max_projects {
            self.projects.pop_back();
        }

        debug!("Recorded project access: {:?}", path);
    }

    pub fn get_recent_files(&self, limit: usize) -> Vec<&HistoryEntry> {
        self.files.iter().take(limit).collect()
    }

    pub fn get_recent_projects(&self, limit: usize) -> Vec<&ProjectHistory> {
        self.projects.iter().take(limit).collect()
    }

    pub fn get_file_entry(&self, path: &Path) -> Option<&HistoryEntry> {
        self.files.iter().find(|e| e.path == path)
    }

    pub fn get_project_entry(&self, path: &Path) -> Option<&ProjectHistory> {
        self.projects.iter().find(|p| p.path == path)
    }

    pub fn update_expanded_folders(&mut self, path: &Path, folders: Vec<PathBuf>) {
        if let Some(project) = self.projects.iter_mut().find(|p| p.path == path) {
            project.expanded_folders = folders;
        }
    }

    pub fn remove_file(&mut self, path: &Path) {
        self.files.retain(|e| e.path != path);
    }

    pub fn remove_project(&mut self, path: &Path) {
        self.projects.retain(|p| p.path != path);
    }

    pub fn clear_files(&mut self) {
        self.files.clear();
    }

    pub fn clear_projects(&mut self) {
        self.projects.clear();
    }

    pub fn clear(&mut self) {
        self.clear_files();
        self.clear_projects();
    }

    pub fn file_count(&self) -> usize {
        self.files.len()
    }

    pub fn project_count(&self) -> usize {
        self.projects.len()
    }

    pub fn save(&self, path: &Path) -> anyhow::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        let data = HistoryData {
            files: self.files.iter().cloned().collect(),
            projects: self.projects.iter().cloned().collect(),
        };

        let json = serde_json::to_string(&data)?;
        fs::write(path, json)?;

        info!("Saved history to {:?}", path);
        Ok(())
    }

    pub fn load(&mut self, path: &Path) -> anyhow::Result<()> {
        if !path.exists() {
            return Ok(());
        }

        let contents = fs::read_to_string(path)?;
        let data: HistoryData = serde_json::from_str(&contents)?;

        self.files = data.files.into_iter().collect();
        self.projects = data.projects.into_iter().collect();

        info!("Loaded history from {:?}", path);
        Ok(())
    }

    pub fn cleanup_nonexistent(&mut self) {
        self.files.retain(|e| e.path.exists());
        self.projects.retain(|p| p.path.exists());
    }

    pub fn search_files(&self, query: &str) -> Vec<&HistoryEntry> {
        let query_lower = query.to_lowercase();
        self.files
            .iter()
            .filter(|e| {
                e.path
                    .to_string_lossy()
                    .to_lowercase()
                    .contains(&query_lower)
            })
            .collect()
    }

    pub fn search_projects(&self, query: &str) -> Vec<&ProjectHistory> {
        let query_lower = query.to_lowercase();
        self.projects
            .iter()
            .filter(|p| {
                p.name.to_lowercase().contains(&query_lower)
                    || p.path
                        .to_string_lossy()
                        .to_lowercase()
                        .contains(&query_lower)
            })
            .collect()
    }
}

impl Default for History {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct HistoryData {
    files: Vec<HistoryEntry>,
    projects: Vec<ProjectHistory>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_history_new() {
        let history = History::new();
        assert!(history.file_count() == 0);
        assert!(history.project_count() == 0);
    }

    #[test]
    fn test_record_file_access() {
        let mut history = History::new();
        history.record_file_access(Path::new("/test/file.rs"));

        assert_eq!(history.file_count(), 1);

        history.record_file_access(Path::new("/test/file.rs"));
        let entry = history.get_file_entry(Path::new("/test/file.rs")).unwrap();
        assert_eq!(entry.open_count, 2);
    }

    #[test]
    fn test_record_file_with_cursor() {
        let mut history = History::new();
        history.record_file_access_with_cursor(Path::new("/test/file.rs"), Some(10), Some(5));

        let entry = history.get_file_entry(Path::new("/test/file.rs")).unwrap();
        assert_eq!(entry.last_cursor_line, Some(10));
        assert_eq!(entry.last_cursor_column, Some(5));
    }

    #[test]
    fn test_record_project_access() {
        let mut history = History::new();
        history.record_project_access(
            Path::new("/test/project"),
            Some(Path::new("/test/project/main.rs")),
        );

        assert_eq!(history.project_count(), 1);
    }

    #[test]
    fn test_recent_files_limit() {
        let mut history = History::with_capacity(3, 3);

        history.record_file_access(Path::new("/test/file1.rs"));
        history.record_file_access(Path::new("/test/file2.rs"));
        history.record_file_access(Path::new("/test/file3.rs"));
        history.record_file_access(Path::new("/test/file4.rs"));

        assert_eq!(history.file_count(), 3);
    }

    #[test]
    fn test_remove_file() {
        let mut history = History::new();
        history.record_file_access(Path::new("/test/file.rs"));
        history.remove_file(Path::new("/test/file.rs"));

        assert_eq!(history.file_count(), 0);
    }

    #[test]
    fn test_search_files() {
        let mut history = History::new();
        history.record_file_access(Path::new("/test/main.rs"));
        history.record_file_access(Path::new("/test/lib.rs"));

        let results = history.search_files("main");
        assert_eq!(results.len(), 1);
    }

    #[test]
    fn test_save_and_load() {
        let temp_dir = TempDir::new().unwrap();
        let path = temp_dir.path().join("history.json");

        let mut history = History::new();
        history.record_file_access(Path::new("/test/file.rs"));
        history.record_project_access(Path::new("/test/project"), None);

        history.save(&path).unwrap();

        let mut loaded = History::new();
        loaded.load(&path).unwrap();

        assert_eq!(loaded.file_count(), 1);
        assert_eq!(loaded.project_count(), 1);
    }

    #[test]
    fn test_update_expanded_folders() {
        let mut history = History::new();
        history.record_project_access(Path::new("/test/project"), None);

        history.update_expanded_folders(
            Path::new("/test/project"),
            vec![PathBuf::from("/test/project/src")],
        );

        let project = history
            .get_project_entry(Path::new("/test/project"))
            .unwrap();
        assert_eq!(project.expanded_folders.len(), 1);
    }

    #[test]
    fn test_cleanup_nonexistent() {
        let temp_dir = TempDir::new().unwrap();
        let existing_file = temp_dir.path().join("exists.txt");
        fs::write(&existing_file, "").unwrap();

        let mut history = History::new();
        history.record_file_access(&existing_file);
        history.record_file_access(Path::new("/nonexistent/file.txt"));

        history.cleanup_nonexistent();

        assert_eq!(history.file_count(), 1);
    }
}
