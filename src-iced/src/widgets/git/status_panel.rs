//! Git status list panel

use crate::theme::{CortexTheme, ThemeColors};
use cortex_git_ui::status::{
    FileStatus as CrateFileStatus, GitStatusState as CrateGitStatusState, WorktreeStatus,
};
use iced::widget::{button, column, container, row, scrollable, text};
use iced::{Color, Element, Length};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GitFileStatus {
    Unmodified,
    Modified,
    Added,
    Deleted,
    Renamed,
    Copied,
    Untracked,
    Ignored,
    Conflicted,
}

impl GitFileStatus {
    pub fn icon(&self) -> &'static str {
        match self {
            GitFileStatus::Unmodified => " ",
            GitFileStatus::Modified => "M",
            GitFileStatus::Added => "A",
            GitFileStatus::Deleted => "D",
            GitFileStatus::Renamed => "R",
            GitFileStatus::Copied => "C",
            GitFileStatus::Untracked => "U",
            GitFileStatus::Ignored => "!",
            GitFileStatus::Conflicted => "!",
        }
    }

    pub fn color(&self, colors: &ThemeColors) -> Color {
        match self {
            GitFileStatus::Modified => colors.warning,
            GitFileStatus::Added => colors.success,
            GitFileStatus::Deleted => colors.error,
            GitFileStatus::Renamed => colors.info,
            GitFileStatus::Copied => colors.info,
            GitFileStatus::Untracked => colors.text_muted,
            GitFileStatus::Ignored => colors.text_muted,
            GitFileStatus::Conflicted => colors.error,
            GitFileStatus::Unmodified => colors.text_muted,
        }
    }

    pub fn letter(&self) -> &'static str {
        match self {
            GitFileStatus::Unmodified => " ",
            GitFileStatus::Modified => "M",
            GitFileStatus::Added => "A",
            GitFileStatus::Deleted => "D",
            GitFileStatus::Renamed => "R",
            GitFileStatus::Copied => "C",
            GitFileStatus::Untracked => "?",
            GitFileStatus::Ignored => "!",
            GitFileStatus::Conflicted => "X",
        }
    }

    pub fn from_crate(status: CrateFileStatus) -> Self {
        match status {
            CrateFileStatus::Unmodified => GitFileStatus::Unmodified,
            CrateFileStatus::Modified => GitFileStatus::Modified,
            CrateFileStatus::Added => GitFileStatus::Added,
            CrateFileStatus::Deleted => GitFileStatus::Deleted,
            CrateFileStatus::Renamed => GitFileStatus::Renamed,
            CrateFileStatus::Copied => GitFileStatus::Copied,
            CrateFileStatus::Untracked => GitFileStatus::Untracked,
            CrateFileStatus::Ignored => GitFileStatus::Ignored,
            CrateFileStatus::Conflicted => GitFileStatus::Conflicted,
        }
    }

    pub fn to_crate(self) -> CrateFileStatus {
        match self {
            GitFileStatus::Unmodified => CrateFileStatus::Unmodified,
            GitFileStatus::Modified => CrateFileStatus::Modified,
            GitFileStatus::Added => CrateFileStatus::Added,
            GitFileStatus::Deleted => CrateFileStatus::Deleted,
            GitFileStatus::Renamed => CrateFileStatus::Renamed,
            GitFileStatus::Copied => CrateFileStatus::Copied,
            GitFileStatus::Untracked => CrateFileStatus::Untracked,
            GitFileStatus::Ignored => CrateFileStatus::Ignored,
            GitFileStatus::Conflicted => CrateFileStatus::Conflicted,
        }
    }
}

#[derive(Debug, Clone)]
pub struct GitFile {
    pub path: String,
    pub status: GitFileStatus,
    pub staged: bool,
    pub has_conflicts: bool,
    pub old_path: Option<String>,
}

impl GitFile {
    pub fn new(path: impl Into<String>, status: GitFileStatus) -> Self {
        Self {
            path: path.into(),
            status,
            staged: false,
            has_conflicts: status == GitFileStatus::Conflicted,
            old_path: None,
        }
    }

    pub fn staged(mut self) -> Self {
        self.staged = true;
        self
    }

    pub fn with_old_path(mut self, old_path: impl Into<String>) -> Self {
        self.old_path = Some(old_path.into());
        self
    }

    pub fn from_worktree_status(ws: &WorktreeStatus) -> Self {
        let status = if ws.worktree_status != CrateFileStatus::Unmodified {
            GitFileStatus::from_crate(ws.worktree_status)
        } else if ws.index_status != CrateFileStatus::Unmodified {
            GitFileStatus::from_crate(ws.index_status)
        } else {
            GitFileStatus::from_crate(ws.head_status)
        };

        Self {
            path: ws.path.clone(),
            status,
            staged: ws.has_staged_changes(),
            has_conflicts: ws.worktree_status == CrateFileStatus::Conflicted,
            old_path: None,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct GitStatusState {
    pub staged: Vec<GitFile>,
    pub unstaged: Vec<GitFile>,
    pub untracked: Vec<GitFile>,
    pub branch: String,
    pub ahead: usize,
    pub behind: usize,
    pub has_merge_conflicts: bool,
    pub selected_file: Option<String>,
    pub(crate) inner: Option<CrateGitStatusState>,
}

impl GitStatusState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_branch(mut self, branch: impl Into<String>) -> Self {
        self.branch = branch.into();
        self
    }

    pub fn from_crate(state: CrateGitStatusState) -> Self {
        let mut staged = Vec::new();
        let mut unstaged = Vec::new();
        let mut untracked = Vec::new();
        let mut has_merge_conflicts = false;

        for file in &state.files {
            let git_file = GitFile::from_worktree_status(file);
            if git_file.status == GitFileStatus::Conflicted {
                has_merge_conflicts = true;
            }

            if git_file.staged {
                staged.push(git_file);
            } else if git_file.status == GitFileStatus::Untracked {
                untracked.push(git_file);
            } else {
                unstaged.push(git_file);
            }
        }

        Self {
            staged,
            unstaged,
            untracked,
            branch: state.branch.name.clone(),
            ahead: state.ahead as usize,
            behind: state.behind as usize,
            has_merge_conflicts,
            selected_file: None,
            inner: Some(state),
        }
    }

    pub fn set_files(
        &mut self,
        staged: Vec<GitFile>,
        unstaged: Vec<GitFile>,
        untracked: Vec<GitFile>,
    ) {
        self.staged = staged;
        self.unstaged = unstaged;
        self.untracked = untracked;
        self.has_merge_conflicts = self
            .staged
            .iter()
            .chain(self.unstaged.iter())
            .any(|f| f.has_conflicts);
    }

    pub fn stage_file(&mut self, path: &str) {
        if let Some(pos) = self.unstaged.iter().position(|f| f.path == path) {
            let mut file = self.unstaged.remove(pos);
            file.staged = true;
            self.staged.push(file);
        } else if let Some(pos) = self.untracked.iter().position(|f| f.path == path) {
            let mut file = self.untracked.remove(pos);
            file.staged = true;
            file.status = GitFileStatus::Added;
            self.staged.push(file);
        }
    }

    pub fn unstage_file(&mut self, path: &str) {
        if let Some(pos) = self.staged.iter().position(|f| f.path == path) {
            let mut file = self.staged.remove(pos);
            file.staged = false;
            match file.status {
                GitFileStatus::Added => {
                    file.status = GitFileStatus::Untracked;
                    self.untracked.push(file);
                }
                _ => {
                    file.status = GitFileStatus::Modified;
                    self.unstaged.push(file);
                }
            }
        }
    }

    pub fn stage_all(&mut self) {
        let unstaged: Vec<_> = self
            .unstaged
            .drain(..)
            .map(|mut f| {
                f.staged = true;
                f
            })
            .collect();
        let untracked: Vec<_> = self
            .untracked
            .drain(..)
            .map(|mut f| {
                f.staged = true;
                f.status = GitFileStatus::Added;
                f
            })
            .collect();
        self.staged.extend(unstaged);
        self.staged.extend(untracked);
    }

    pub fn unstage_all(&mut self) {
        let staged: Vec<_> = self.staged.drain(..).collect();
        for mut file in staged {
            file.staged = false;
            match file.status {
                GitFileStatus::Added => self.untracked.push(file),
                _ => self.unstaged.push(file),
            }
        }
    }

    pub fn staged_count(&self) -> usize {
        self.staged.len()
    }

    pub fn unstaged_count(&self) -> usize {
        self.unstaged.len() + self.untracked.len()
    }

    pub fn total_changes(&self) -> usize {
        self.staged.len() + self.unstaged.len() + self.untracked.len()
    }

    pub fn inner(&self) -> Option<&CrateGitStatusState> {
        self.inner.as_ref()
    }
}

#[derive(Debug, Clone)]
pub enum GitStatusMessage {
    StageFile(String),
    UnstageFile(String),
    StageAll,
    UnstageAll,
    SelectFile(String),
    DiscardFile(String),
    Refresh,
    OpenFile(String),
}

pub struct GitStatusPanel {
    state: GitStatusState,
    theme: CortexTheme,
}

impl GitStatusPanel {
    pub fn new(state: GitStatusState) -> Self {
        Self {
            state,
            theme: CortexTheme::default(),
        }
    }

    pub fn with_theme(mut self, theme: CortexTheme) -> Self {
        self.theme = theme;
        self
    }

    pub fn state(&self) -> &GitStatusState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut GitStatusState {
        &mut self.state
    }

    pub fn update(&mut self, message: GitStatusMessage) -> Option<String> {
        match message {
            GitStatusMessage::StageFile(path) => {
                self.state.stage_file(&path);
                None
            }
            GitStatusMessage::UnstageFile(path) => {
                self.state.unstage_file(&path);
                None
            }
            GitStatusMessage::StageAll => {
                self.state.stage_all();
                None
            }
            GitStatusMessage::UnstageAll => {
                self.state.unstage_all();
                None
            }
            GitStatusMessage::SelectFile(path) => {
                self.state.selected_file = Some(path.clone());
                Some(path)
            }
            GitStatusMessage::DiscardFile(path) => {
                self.state.unstaged.retain(|f| f.path != path);
                self.state.untracked.retain(|f| f.path != path);
                None
            }
            GitStatusMessage::Refresh => None,
            GitStatusMessage::OpenFile(path) => Some(path),
        }
    }

    fn file_item<'a>(
        &self,
        file: &'a GitFile,
        colors: &ThemeColors,
    ) -> Element<'a, GitStatusMessage> {
        let item = row![
            text(file.status.letter())
                .size(12)
                .color(file.status.color(colors)),
            text(&file.path).size(12),
        ]
        .spacing(8)
        .align_y(iced::Alignment::Center);

        container(item).padding([4, 8]).width(Length::Fill).into()
    }

    pub fn view(&self) -> Element<'_, GitStatusMessage> {
        let colors = ThemeColors::from_theme(self.theme);

        let mut content = column![].spacing(0);

        if !self.state.staged.is_empty() {
            let staged_header = row![
                text("Staged Changes").size(11).color(colors.text_muted),
                button(text("+").size(10))
                    .on_press(GitStatusMessage::StageAll)
                    .padding([2, 6]),
            ]
            .spacing(8)
            .align_y(iced::Alignment::Center);

            content = content.push(container(staged_header).padding([4, 8]).width(Length::Fill));

            for file in &self.state.staged {
                content = content.push(self.file_item(file, &colors));
            }
        }

        if !self.state.unstaged.is_empty() {
            let unstaged_header =
                row![text("Changes").size(11).color(colors.text_muted),].spacing(8);

            content = content.push(
                container(unstaged_header)
                    .padding([4, 8])
                    .width(Length::Fill),
            );

            for file in &self.state.unstaged {
                content = content.push(self.file_item(file, &colors));
            }
        }

        if !self.state.untracked.is_empty() {
            let untracked_header = text("Untracked Files").size(11).color(colors.text_muted);

            content = content.push(
                container(untracked_header)
                    .padding([4, 8])
                    .width(Length::Fill),
            );

            for file in &self.state.untracked {
                content = content.push(self.file_item(file, &colors));
            }
        }

        if self.state.total_changes() == 0 {
            content = content.push(
                container(text("No changes").size(12).color(colors.text_muted))
                    .padding(16)
                    .width(Length::Fill)
                    .align_x(iced::alignment::Horizontal::Center),
            );
        }

        container(scrollable(content))
            .padding(0)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

impl Default for GitStatusPanel {
    fn default() -> Self {
        Self::new(GitStatusState::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_git_file_status_icon() {
        assert_eq!(GitFileStatus::Modified.icon(), "M");
        assert_eq!(GitFileStatus::Added.icon(), "A");
        assert_eq!(GitFileStatus::Deleted.icon(), "D");
    }

    #[test]
    fn test_git_file_creation() {
        let file = GitFile::new("src/main.rs", GitFileStatus::Modified);
        assert_eq!(file.path, "src/main.rs");
        assert!(!file.staged);
    }

    #[test]
    fn test_git_file_staged() {
        let file = GitFile::new("test.rs", GitFileStatus::Modified).staged();
        assert!(file.staged);
    }

    #[test]
    fn test_git_status_state_default() {
        let state = GitStatusState::default();
        assert!(state.staged.is_empty());
        assert!(state.branch.is_empty());
    }

    #[test]
    fn test_git_status_stage_file() {
        let mut state = GitStatusState::new();
        state
            .unstaged
            .push(GitFile::new("test.rs", GitFileStatus::Modified));
        state.stage_file("test.rs");
        assert_eq!(state.staged.len(), 1);
        assert!(state.unstaged.is_empty());
    }

    #[test]
    fn test_git_status_unstage_file() {
        let mut state = GitStatusState::new();
        state
            .staged
            .push(GitFile::new("test.rs", GitFileStatus::Added).staged());
        state.unstage_file("test.rs");
        assert!(state.staged.is_empty());
        assert_eq!(state.untracked.len(), 1);
    }

    #[test]
    fn test_git_status_stage_all() {
        let mut state = GitStatusState::new();
        state
            .unstaged
            .push(GitFile::new("a.rs", GitFileStatus::Modified));
        state
            .untracked
            .push(GitFile::new("b.rs", GitFileStatus::Untracked));
        state.stage_all();
        assert_eq!(state.staged.len(), 2);
        assert!(state.unstaged.is_empty());
        assert!(state.untracked.is_empty());
    }

    #[test]
    fn test_git_status_panel_creation() {
        let panel = GitStatusPanel::new(GitStatusState::new());
        assert_eq!(panel.state().total_changes(), 0);
    }

    #[test]
    fn test_git_status_panel_update_stage() {
        let mut panel = GitStatusPanel::new(GitStatusState::new());
        panel
            .state_mut()
            .unstaged
            .push(GitFile::new("test.rs", GitFileStatus::Modified));
        panel.update(GitStatusMessage::StageFile("test.rs".to_string()));
        assert_eq!(panel.state().staged_count(), 1);
    }

    #[test]
    fn test_git_status_panel_view() {
        let panel = GitStatusPanel::new(GitStatusState::new());
        let _view = panel.view();
    }

    #[test]
    fn test_git_file_status_from_crate() {
        assert_eq!(
            GitFileStatus::from_crate(CrateFileStatus::Modified),
            GitFileStatus::Modified
        );
        assert_eq!(
            GitFileStatus::from_crate(CrateFileStatus::Added),
            GitFileStatus::Added
        );
        assert_eq!(
            GitFileStatus::from_crate(CrateFileStatus::Untracked),
            GitFileStatus::Untracked
        );
    }

    #[test]
    fn test_git_file_status_to_crate() {
        assert_eq!(
            GitFileStatus::Modified.to_crate(),
            CrateFileStatus::Modified
        );
        assert_eq!(GitFileStatus::Added.to_crate(), CrateFileStatus::Added);
    }

    #[test]
    fn test_git_status_state_from_crate() {
        let mut crate_state = CrateGitStatusState::new();
        crate_state.files.push(WorktreeStatus {
            path: "test.rs".into(),
            head_status: CrateFileStatus::Unmodified,
            index_status: CrateFileStatus::Added,
            worktree_status: CrateFileStatus::Unmodified,
        });
        crate_state.branch.name = "main".into();
        crate_state.ahead = 2;

        let ui_state = GitStatusState::from_crate(crate_state);
        assert_eq!(ui_state.branch, "main");
        assert_eq!(ui_state.ahead, 2);
        assert_eq!(ui_state.staged.len(), 1);
        assert!(ui_state.staged[0].staged);
    }
}
