use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use tracing::info;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppState {
    pub version: String,
    pub workspaces: Vec<WorkspaceState>,
    pub active_workspace: Option<String>,
    pub settings: AppSettings,
    pub ui_state: UiState,
    pub recent_files: Vec<PathBuf>,
    pub recent_searches: Vec<String>,
    pub recent_commands: Vec<String>,
    pub bookmarks: Vec<Bookmark>,
    pub session_data: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceState {
    pub id: String,
    pub path: PathBuf,
    pub name: String,
    pub opened_files: Vec<OpenedFile>,
    pub active_file: Option<PathBuf>,
    pub expanded_folders: Vec<PathBuf>,
    pub scroll_positions: HashMap<PathBuf, ScrollPosition>,
    pub cursor_positions: HashMap<PathBuf, CursorPosition>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenedFile {
    pub path: PathBuf,
    pub is_dirty: bool,
    pub encoding: String,
    pub language_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScrollPosition {
    pub line: u32,
    pub column: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CursorPosition {
    pub line: u32,
    pub column: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub theme: String,
    pub font_size: u32,
    pub font_family: String,
    pub tab_size: u32,
    pub word_wrap: bool,
    pub show_minimap: bool,
    pub show_line_numbers: bool,
    pub auto_save: bool,
    pub auto_save_delay_ms: u32,
    pub format_on_save: bool,
    pub lint_on_save: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: "dark".to_string(),
            font_size: 14,
            font_family: "JetBrains Mono".to_string(),
            tab_size: 4,
            word_wrap: false,
            show_minimap: true,
            show_line_numbers: true,
            auto_save: true,
            auto_save_delay_ms: 1000,
            format_on_save: true,
            lint_on_save: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiState {
    pub sidebar_width: u32,
    pub panel_height: u32,
    pub sidebar_visible: bool,
    pub panel_visible: bool,
    pub active_panel: String,
    pub active_sidebar_view: String,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            sidebar_width: 250,
            panel_height: 200,
            sidebar_visible: true,
            panel_visible: true,
            active_panel: "terminal".to_string(),
            active_sidebar_view: "explorer".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bookmark {
    pub id: String,
    pub path: PathBuf,
    pub line: u32,
    pub column: u32,
    pub label: Option<String>,
    pub created_at: u64,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            version: "1.0.0".to_string(),
            workspaces: vec![],
            active_workspace: None,
            settings: AppSettings::default(),
            ui_state: UiState::default(),
            recent_files: vec![],
            recent_searches: vec![],
            recent_commands: vec![],
            bookmarks: vec![],
            session_data: HashMap::new(),
        }
    }

    pub fn save(&self, path: &Path) -> anyhow::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        let json = serde_json::to_string_pretty(self)?;
        let mut file = fs::File::create(path)?;
        file.write_all(json.as_bytes())?;

        info!("Saved app state to {:?}", path);
        Ok(())
    }

    pub fn load(path: &Path) -> anyhow::Result<Self> {
        if !path.exists() {
            return Ok(Self::new());
        }

        let mut file = fs::File::open(path)?;
        let mut contents = String::new();
        file.read_to_string(&mut contents)?;

        let state: Self = serde_json::from_str(&contents)?;
        info!("Loaded app state from {:?}", path);
        Ok(state)
    }

    pub fn add_workspace(&mut self, path: PathBuf) -> &mut WorkspaceState {
        let id = uuid::Uuid::new_v4().to_string();
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("workspace")
            .to_string();

        self.workspaces.push(WorkspaceState {
            id: id.clone(),
            path: path.clone(),
            name,
            opened_files: vec![],
            active_file: None,
            expanded_folders: vec![],
            scroll_positions: HashMap::new(),
            cursor_positions: HashMap::new(),
        });

        self.active_workspace = Some(id);
        self.workspaces.last_mut().unwrap()
    }

    pub fn remove_workspace(&mut self, id: &str) {
        self.workspaces.retain(|w| w.id != id);
        if self.active_workspace.as_deref() == Some(id) {
            self.active_workspace = self.workspaces.first().map(|w| w.id.clone());
        }
    }

    pub fn get_active_workspace(&self) -> Option<&WorkspaceState> {
        self.active_workspace
            .as_ref()
            .and_then(|id| self.workspaces.iter().find(|w| w.id == *id))
    }

    pub fn get_active_workspace_mut(&mut self) -> Option<&mut WorkspaceState> {
        self.active_workspace
            .as_ref()
            .and_then(|id| self.workspaces.iter_mut().find(|w| w.id == *id))
    }

    pub fn add_recent_file(&mut self, path: PathBuf) {
        self.recent_files.retain(|p| p != &path);
        self.recent_files.insert(0, path);
        if self.recent_files.len() > 50 {
            self.recent_files.truncate(50);
        }
    }

    pub fn add_recent_search(&mut self, query: String) {
        self.recent_searches.retain(|q| q != &query);
        self.recent_searches.insert(0, query);
        if self.recent_searches.len() > 20 {
            self.recent_searches.truncate(20);
        }
    }

    pub fn add_recent_command(&mut self, command: String) {
        self.recent_commands.retain(|c| c != &command);
        self.recent_commands.insert(0, command);
        if self.recent_commands.len() > 50 {
            self.recent_commands.truncate(50);
        }
    }

    pub fn add_bookmark(
        &mut self,
        path: PathBuf,
        line: u32,
        column: u32,
        label: Option<String>,
    ) -> String {
        let id = uuid::Uuid::new_v4().to_string();
        let created_at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;

        self.bookmarks.push(Bookmark {
            id: id.clone(),
            path,
            line,
            column,
            label,
            created_at,
        });

        id
    }

    pub fn remove_bookmark(&mut self, id: &str) {
        self.bookmarks.retain(|b| b.id != id);
    }

    pub fn set_session_data(&mut self, key: &str, value: serde_json::Value) {
        self.session_data.insert(key.to_string(), value);
    }

    pub fn get_session_data(&self, key: &str) -> Option<&serde_json::Value> {
        self.session_data.get(key)
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_app_state_new() {
        let state = AppState::new();
        assert!(state.workspaces.is_empty());
        assert!(state.active_workspace.is_none());
    }

    #[test]
    fn test_add_workspace() {
        let mut state = AppState::new();
        let ws = state.add_workspace(PathBuf::from("/test/workspace"));
        assert_eq!(ws.path, PathBuf::from("/test/workspace"));
        assert!(state.active_workspace.is_some());
    }

    #[test]
    fn test_remove_workspace() {
        let mut state = AppState::new();
        state.add_workspace(PathBuf::from("/test/workspace"));
        let id = state.active_workspace.clone().unwrap();
        state.remove_workspace(&id);
        assert!(state.workspaces.is_empty());
    }

    #[test]
    fn test_recent_files() {
        let mut state = AppState::new();
        state.add_recent_file(PathBuf::from("/test/file1.rs"));
        state.add_recent_file(PathBuf::from("/test/file2.rs"));
        state.add_recent_file(PathBuf::from("/test/file1.rs"));

        assert_eq!(state.recent_files.len(), 2);
        assert_eq!(state.recent_files[0], PathBuf::from("/test/file1.rs"));
    }

    #[test]
    fn test_recent_searches() {
        let mut state = AppState::new();
        state.add_recent_search("test".to_string());
        state.add_recent_search("another".to_string());

        assert_eq!(state.recent_searches.len(), 2);
    }

    #[test]
    fn test_bookmarks() {
        let mut state = AppState::new();
        let id = state.add_bookmark(
            PathBuf::from("/test/file.rs"),
            10,
            5,
            Some("test bookmark".to_string()),
        );

        assert_eq!(state.bookmarks.len(), 1);
        assert_eq!(state.bookmarks[0].id, id);

        state.remove_bookmark(&id);
        assert!(state.bookmarks.is_empty());
    }

    #[test]
    fn test_save_and_load() {
        let temp_dir = TempDir::new().unwrap();
        let path = temp_dir.path().join("state.json");

        let mut state = AppState::new();
        state.add_workspace(PathBuf::from("/test/workspace"));
        state.settings.font_size = 16;

        state.save(&path).unwrap();
        let loaded = AppState::load(&path).unwrap();

        assert_eq!(loaded.settings.font_size, 16);
        assert_eq!(loaded.workspaces.len(), 1);
    }

    #[test]
    fn test_settings_default() {
        let settings = AppSettings::default();
        assert_eq!(settings.font_size, 14);
        assert!(settings.auto_save);
    }

    #[test]
    fn test_ui_state_default() {
        let ui = UiState::default();
        assert!(ui.sidebar_visible);
        assert!(ui.panel_visible);
    }
}
