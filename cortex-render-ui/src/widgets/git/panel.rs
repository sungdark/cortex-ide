//! Git Panel - Unified Git status and commit interface
//!
//! Design specifications from Figma:
//! - Commit button: ACCENT_LIME (#B2FF22) background
//! - Panel background: BG_PRIMARY (#141415)
//! - File items: Status letter with color coding
//! - Layout: Branch header, staged/unstaged sections, commit area

use crate::theme::tokens::{
    ACCENT_LIME, BG_PRIMARY, BORDER_DEFAULT, FONT_SIZE_CODE, RADIUS_12, RADIUS_8, SPACE_12,
    SPACE_16, SPACE_4, SPACE_8, TEXT_PRIMARY, TEXT_SECONDARY,
};
use iced::widget::{button, checkbox, column, container, row, scrollable, text, text_input};
use iced::{Alignment, Background, Border, Color, Element, Length, Theme};

// =============================================================================
// GIT FILE STATUS TYPES
// =============================================================================

/// Git file status with color mapping
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GitFileStatus {
    Modified,
    Added,
    Deleted,
    Untracked,
    Renamed,
    Copied,
}

impl GitFileStatus {
    /// Single letter status indicator (Git convention)
    pub fn letter(&self) -> &'static str {
        match self {
            GitFileStatus::Modified => "M",
            GitFileStatus::Added => "A",
            GitFileStatus::Deleted => "D",
            GitFileStatus::Untracked => "?",
            GitFileStatus::Renamed => "R",
            GitFileStatus::Copied => "C",
        }
    }

    /// Status color from Figma spec
    pub fn color(&self) -> Color {
        match self {
            GitFileStatus::Modified => Color::from_rgb8(0xFB, 0xBF, 0x24), // Warning yellow
            GitFileStatus::Added => Color::from_rgb8(0x22, 0xC5, 0x5E),    // Success green
            GitFileStatus::Deleted => Color::from_rgb8(0xEF, 0x44, 0x44),  // Error red
            GitFileStatus::Untracked => Color::from_rgb8(0x8C, 0x8D, 0x8F), // Muted gray
            GitFileStatus::Renamed => Color::from_rgb8(0x3B, 0x82, 0xF6),  // Info blue
            GitFileStatus::Copied => Color::from_rgb8(0x22, 0xD3, 0xEE),   // Cyan
        }
    }
}

// =============================================================================
// GIT FILE TYPE
// =============================================================================

/// A file in Git status
#[derive(Debug, Clone)]
pub struct GitFile {
    pub path: String,
    pub status: GitFileStatus,
    pub staged: bool,
}

impl GitFile {
    pub fn new(path: impl Into<String>, status: GitFileStatus) -> Self {
        Self {
            path: path.into(),
            status,
            staged: false,
        }
    }

    pub fn staged(mut self) -> Self {
        self.staged = true;
        self
    }
}

// =============================================================================
// GIT STATUS STATE
// =============================================================================

/// State for Git status view
#[derive(Debug, Clone, Default)]
pub struct GitStatusState {
    pub branch: String,
    pub staged: Vec<GitFile>,
    pub unstaged: Vec<GitFile>,
    pub untracked: Vec<GitFile>,
    pub ahead: u32,
    pub behind: u32,
    pub has_merge_conflicts: bool,
}

impl GitStatusState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn stage_file(&mut self, path: &str) {
        if let Some(pos) = self.unstaged.iter().position(|f| f.path == path) {
            let mut file = self.unstaged.remove(pos);
            file.staged = true;
            self.staged.push(file);
        } else if let Some(pos) = self.untracked.iter().position(|f| f.path == path) {
            let mut file = self.untracked.remove(pos);
            file.staged = true;
            self.staged.push(file);
        }
    }

    pub fn unstage_file(&mut self, path: &str) {
        if let Some(pos) = self.staged.iter().position(|f| f.path == path) {
            let mut file = self.staged.remove(pos);
            file.staged = false;
            match file.status {
                GitFileStatus::Untracked => self.untracked.push(file),
                _ => self.unstaged.push(file),
            }
        }
    }
}

// =============================================================================
// COMMIT STATE
// =============================================================================

/// State for commit message input
#[derive(Debug, Clone)]
pub struct CommitState {
    pub message: String,
    pub has_staged_changes: bool,
}

impl CommitState {
    pub fn new() -> Self {
        Self {
            message: String::new(),
            has_staged_changes: false,
        }
    }

    pub fn set_message(&mut self, msg: impl Into<String>) {
        self.message = msg.into();
    }

    pub fn is_valid(&self) -> bool {
        !self.message.trim().is_empty() && self.has_staged_changes
    }
}

impl Default for CommitState {
    fn default() -> Self {
        Self::new()
    }
}

// =============================================================================
// GIT PANEL MESSAGE
// =============================================================================

/// Messages for Git panel interactions
#[derive(Debug, Clone)]
pub enum GitPanelMessage {
    /// Update commit message text
    UpdateMessage(String),
    /// Submit commit
    SubmitCommit,
    /// Toggle file staging
    ToggleFileStage(String),
    /// Select branch
    SelectBranch,
    /// Refresh status
    Refresh,
}

// =============================================================================
// GIT PANEL
// =============================================================================

/// Git Panel widget - status and commit interface
pub struct GitPanel {
    status: GitStatusState,
    commit: CommitState,
}

impl GitPanel {
    pub fn new() -> Self {
        Self {
            status: GitStatusState::new(),
            commit: CommitState::new(),
        }
    }

    pub fn with_status(mut self, status: GitStatusState) -> Self {
        self.commit.has_staged_changes = !status.staged.is_empty();
        self.status = status;
        self
    }

    pub fn with_commit(mut self, commit: CommitState) -> Self {
        self.commit = commit;
        self
    }

    pub fn status(&self) -> &GitStatusState {
        &self.status
    }

    pub fn status_mut(&mut self) -> &mut GitStatusState {
        &mut self.status
    }

    pub fn commit(&self) -> &CommitState {
        &self.commit
    }

    pub fn commit_mut(&mut self) -> &mut CommitState {
        &mut self.commit
    }

    pub fn update(&mut self, message: GitPanelMessage) {
        match message {
            GitPanelMessage::UpdateMessage(msg) => {
                self.commit.set_message(msg);
            }
            GitPanelMessage::SubmitCommit => {
                if self.commit.is_valid() {
                    // Commit would be processed here
                    self.commit.message.clear();
                    self.status.staged.clear();
                    self.commit.has_staged_changes = false;
                }
            }
            GitPanelMessage::ToggleFileStage(path) => {
                if self.status.staged.iter().any(|f| f.path == path) {
                    self.status.unstage_file(&path);
                } else {
                    self.status.stage_file(&path);
                }
                self.commit.has_staged_changes = !self.status.staged.is_empty();
            }
            GitPanelMessage::SelectBranch | GitPanelMessage::Refresh => {}
        }
    }

    fn view_branch_header(&self) -> Element<'_, GitPanelMessage> {
        let branch_text = if self.status.branch.is_empty() {
            "main"
        } else {
            &self.status.branch
        };

        let branch_icon = text("⎇ ").size(14);
        let branch_label = text(branch_text).size(13);

        let branch_btn = button(
            row![branch_icon, branch_label]
                .spacing(SPACE_8)
                .align_y(Alignment::Center),
        )
        .padding([SPACE_8, SPACE_12])
        .on_press(GitPanelMessage::SelectBranch)
        .style(|_theme: &Theme, _status: button::Status| button::Style {
            background: Some(Background::Color(Color::TRANSPARENT)),
            text_color: crate::theme::tokens::parse_color_or(TEXT_PRIMARY, Color::WHITE),
            border: Border {
                radius: RADIUS_8.into(),
                width: 1.0,
                color: crate::theme::tokens::parse_color_or(
                    BORDER_DEFAULT,
                    Color::from_rgb8(0x2E, 0x2F, 0x31),
                ),
            },
            ..Default::default()
        });

        container(branch_btn)
            .padding([SPACE_4 as u16, 0])
            .width(Length::Fill)
            .into()
    }

    fn view_file_item<'a>(&self, file: &'a GitFile) -> Element<'a, GitPanelMessage> {
        let status_color = file.status.color();
        let status_letter = file.status.letter();

        let cb = checkbox(file.staged)
            .label("")
            .on_toggle(move |_| GitPanelMessage::ToggleFileStage(file.path.clone()))
            .size(14);

        let status_icon = text(status_letter)
            .size(FONT_SIZE_CODE)
            .font(iced::Font::MONOSPACE)
            .color(status_color);

        let filename = text(&file.path).size(FONT_SIZE_CODE);

        row![cb, status_icon, filename]
            .spacing(SPACE_8)
            .align_y(Alignment::Center)
            .padding([SPACE_4 as u16, SPACE_8 as u16])
            .width(Length::Fill)
            .into()
    }

    fn view_section<'a>(
        &self,
        title: &'a str,
        files: &'a [GitFile],
    ) -> Element<'a, GitPanelMessage> {
        let mut content = column![].spacing(SPACE_4);

        let header = text(title)
            .size(11)
            .color(crate::theme::tokens::parse_color_or(
                TEXT_SECONDARY,
                Color::from_rgb8(0x8C, 0x8D, 0x8F),
            ));

        content = content.push(container(header).padding([SPACE_4 as u16, SPACE_8 as u16]));

        if files.is_empty() {
            let empty_text =
                text(format!("No {}", title))
                    .size(11)
                    .color(crate::theme::tokens::parse_color_or(
                        TEXT_SECONDARY,
                        Color::from_rgb8(0x8C, 0x8D, 0x8F),
                    ));
            content = content.push(
                container(empty_text)
                    .padding([SPACE_8, SPACE_16])
                    .width(Length::Fill),
            );
        } else {
            for file in files {
                content = content.push(self.view_file_item(file));
            }
        }

        container(content).padding(0).width(Length::Fill).into()
    }

    fn view_commit_area(&self) -> Element<'_, GitPanelMessage> {
        let message_input = text_input("Commit message...", &self.commit.message)
            .on_input(GitPanelMessage::UpdateMessage)
            .on_submit_maybe(if self.commit.is_valid() {
                Some(GitPanelMessage::SubmitCommit)
            } else {
                None
            })
            .padding([SPACE_8, SPACE_12])
            .width(Length::Fill);

        // ACCENT_LIME commit button - exact Figma spec
        // Enabled: #B2FF22 background with #141415 dark text
        // Disabled: BORDER_DEFAULT background with TEXT_SECONDARY text
        let accent_lime =
            crate::theme::tokens::parse_color_or(ACCENT_LIME, Color::from_rgb8(0xB2, 0xFF, 0x22));
        let dark_text =
            crate::theme::tokens::parse_color_or(BG_PRIMARY, Color::from_rgb8(0x14, 0x14, 0x15));
        let border_default = crate::theme::tokens::parse_color_or(
            BORDER_DEFAULT,
            Color::from_rgb8(0x2E, 0x2F, 0x31),
        );
        let text_secondary = crate::theme::tokens::parse_color_or(
            TEXT_SECONDARY,
            Color::from_rgb8(0x8C, 0x8D, 0x8F),
        );

        let commit_button = button(text("Commit").size(13))
            .on_press_maybe(if self.commit.is_valid() {
                Some(GitPanelMessage::SubmitCommit)
            } else {
                None
            })
            .padding([SPACE_8, SPACE_16])
            .style(move |_theme: &Theme, status: button::Status| {
                match status {
                    button::Status::Disabled => button::Style {
                        background: Some(Background::Color(border_default)),
                        text_color: text_secondary,
                        border: Border {
                            radius: RADIUS_8.into(),
                            width: 0.0,
                            color: Color::TRANSPARENT,
                        },
                        ..Default::default()
                    },
                    button::Status::Hovered => button::Style {
                        background: Some(Background::Color(Color::from_rgb(
                            accent_lime.r * 0.92,
                            accent_lime.g * 0.92,
                            accent_lime.b * 0.92,
                        ))),
                        text_color: dark_text,
                        border: Border {
                            radius: RADIUS_8.into(),
                            width: 0.0,
                            color: Color::TRANSPARENT,
                        },
                        ..Default::default()
                    },
                    button::Status::Pressed => button::Style {
                        background: Some(Background::Color(Color::from_rgb(
                            accent_lime.r * 0.85,
                            accent_lime.g * 0.85,
                            accent_lime.b * 0.85,
                        ))),
                        text_color: dark_text,
                        border: Border {
                            radius: RADIUS_8.into(),
                            width: 0.0,
                            color: Color::TRANSPARENT,
                        },
                        ..Default::default()
                    },
                    _ => button::Style {
                        // Active state - ACCENT_LIME (#B2FF22)
                        background: Some(Background::Color(accent_lime)),
                        text_color: dark_text,
                        border: Border {
                            radius: RADIUS_8.into(),
                            width: 0.0,
                            color: Color::TRANSPARENT,
                        },
                        ..Default::default()
                    },
                }
            });

        column![message_input, commit_button]
            .spacing(SPACE_8)
            .padding(SPACE_12)
            .into()
    }

    pub fn view(&self) -> Element<'_, GitPanelMessage> {
        let header = self.view_branch_header();
        let staged = self.view_section("Staged Changes", &self.status.staged);
        let unstaged = self.view_section("Unstaged Changes", &self.status.unstaged);
        let untracked = self.view_section("Untracked Files", &self.status.untracked);
        let commit = self.view_commit_area();

        let content = column![header, staged, unstaged, untracked, commit]
            .spacing(SPACE_12)
            .padding(0);

        container(scrollable(content))
            .padding(SPACE_12)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_theme: &Theme| container::Style {
                background: Some(Background::Color(crate::theme::tokens::parse_color_or(
                    BG_PRIMARY,
                    Color::from_rgb8(0x14, 0x14, 0x15),
                ))),
                text_color: None,
                border: Border {
                    radius: RADIUS_12.into(),
                    width: 1.0,
                    color: crate::theme::tokens::parse_color_or(
                        BORDER_DEFAULT,
                        Color::from_rgb8(0x2E, 0x2F, 0x31),
                    ),
                },
                shadow: Default::default(),
                snap: true,
            })
            .into()
    }

    /// Create panel with mock data for testing
    pub fn with_mock_data(mut self) -> Self {
        self.status = GitStatusState {
            branch: "main".to_string(),
            staged: vec![
                GitFile::new("src/main.rs", GitFileStatus::Modified).staged(),
                GitFile::new("src/utils.rs", GitFileStatus::Added).staged(),
            ],
            unstaged: vec![
                GitFile::new("src/lib.rs", GitFileStatus::Modified),
                GitFile::new("README.md", GitFileStatus::Modified),
            ],
            untracked: vec![GitFile::new("new_file.rs", GitFileStatus::Untracked)],
            ahead: 2,
            behind: 0,
            has_merge_conflicts: false,
        };
        self.commit.has_staged_changes = true;
        self
    }
}

impl Default for GitPanel {
    fn default() -> Self {
        Self::new()
    }
}

// =============================================================================
// TESTS
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::BG_SURFACE;

    #[test]
    fn git_file_status_letter() {
        assert_eq!(GitFileStatus::Modified.letter(), "M");
        assert_eq!(GitFileStatus::Added.letter(), "A");
        assert_eq!(GitFileStatus::Deleted.letter(), "D");
        assert_eq!(GitFileStatus::Untracked.letter(), "?");
    }

    #[test]
    fn git_file_status_colors() {
        let modified_color = GitFileStatus::Modified.color();
        assert_eq!((modified_color.r * 255.0) as u8, 0xFB);
        assert_eq!((modified_color.g * 255.0) as u8, 0xBF);
        assert_eq!((modified_color.b * 255.0) as u8, 0x24);

        let deleted_color = GitFileStatus::Deleted.color();
        assert_eq!((deleted_color.r * 255.0) as u8, 0xEF);
        assert_eq!((deleted_color.g * 255.0) as u8, 0x44);
        assert_eq!((deleted_color.b * 255.0) as u8, 0x44);
    }

    #[test]
    fn commit_button_uses_accent_lime() {
        assert_eq!(ACCENT_LIME, "#B2FF22");
    }

    #[test]
    fn git_panel_creation() {
        let panel = GitPanel::new();
        assert!(panel.status.staged.is_empty());
        assert!(panel.status.unstaged.is_empty());
        assert!(panel.commit.message.is_empty());
        assert!(!panel.commit.has_staged_changes);
    }

    #[test]
    fn git_panel_with_mock_data() {
        let panel = GitPanel::new().with_mock_data();
        assert_eq!(panel.status.branch, "main");
        assert_eq!(panel.status.staged.len(), 2);
        assert_eq!(panel.status.unstaged.len(), 2);
        assert_eq!(panel.status.untracked.len(), 1);
        assert!(panel.commit.has_staged_changes);
    }

    #[test]
    fn git_panel_toggle_file_staging() {
        let mut panel = GitPanel::new().with_mock_data();
        assert_eq!(panel.status.staged.len(), 2);

        panel.update(GitPanelMessage::ToggleFileStage("src/main.rs".to_string()));
        assert_eq!(panel.status.staged.len(), 1);

        panel.update(GitPanelMessage::ToggleFileStage("src/main.rs".to_string()));
        assert_eq!(panel.status.staged.len(), 2);
    }

    #[test]
    fn commit_state_validation() {
        let mut commit = CommitState::new();
        assert!(!commit.is_valid());

        commit.set_message("Test commit");
        assert!(!commit.is_valid());

        commit.has_staged_changes = true;
        assert!(commit.is_valid());
    }

    #[test]
    fn git_panel_commit_message_update() {
        let mut panel = GitPanel::new().with_mock_data();
        panel.update(GitPanelMessage::UpdateMessage("Test commit".to_string()));
        assert_eq!(panel.commit.message, "Test commit");
    }

    #[test]
    fn git_panel_view_renders() {
        let panel = GitPanel::new().with_mock_data();
        let _view: Element<'_, GitPanelMessage> = panel.view();
    }

    #[test]
    fn git_panel_tokens_match_figma() {
        assert_eq!(BG_PRIMARY, "#141415", "Background must match Figma");
        assert_eq!(BG_SURFACE, "#1C1C1D", "Surface must match Figma");
        assert_eq!(
            ACCENT_LIME, "#B2FF22",
            "Commit button accent must be #B2FF22"
        );
        assert_eq!(BORDER_DEFAULT, "#2E2F31", "Border must match Figma");
        assert_eq!(TEXT_PRIMARY, "#FCFCFC", "Primary text must match Figma");
        assert_eq!(TEXT_SECONDARY, "#8C8D8F", "Secondary text must match Figma");
        assert_eq!(RADIUS_8, 8.0, "Border radius must be 8px");
        assert_eq!(RADIUS_12, 12.0, "Border radius must be 12px");
    }
}
