//! Git Full Panel - Complete Git interface with multiple views
//!
//! Design from Figma (node 166:2186):
//! - Panel container: 1543x944px (Git), 1543x920px (Difference), 1543x925px (History)
//! - Background: #141415 (BG_PRIMARY)
//! - Border: 1px #2E2F31 (BORDER_DEFAULT)
//! - Corner radius: 24px (RADIUS_24)
//! - Views: Git status, Diff viewer, History timeline, Branch dropdown

use crate::theme::tokens::{
    parse_color_or, ACCENT_LIME, BG_PRIMARY, BG_SURFACE, BORDER_DEFAULT, FONT_SIZE_BODY,
    FONT_SIZE_CAPTION, FONT_SIZE_CODE, RADIUS_12, RADIUS_24, RADIUS_8, SPACE_12, SPACE_16, SPACE_4,
    SPACE_8, TEXT_PRIMARY, TEXT_SECONDARY,
};
use crate::widgets::git::{CommitState, GitFile, GitFileStatus};
use iced::widget::{button, column, container, row, scrollable, text, text_input};
use iced::{Alignment, Background, Border, Color, Element, Length, Theme};

use super::{DiffMessage, DiffState, DiffViewer, HistoryMessage, HistoryState, HistoryTimeline};

pub const HEADER_HEIGHT: f32 = 56.0;
pub const FOOTER_HEIGHT: f32 = 42.0;
pub const SIDEBAR_WIDTH: f32 = 320.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GitPanelView {
    #[default]
    Status,
    Difference,
    History,
    Dropdown,
}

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

    pub fn total_changes(&self) -> usize {
        self.staged.len() + self.unstaged.len() + self.untracked.len()
    }

    pub fn with_mock_data() -> Self {
        Self {
            branch: "main".to_string(),
            staged: vec![
                GitFile::new("src/main.rs", GitFileStatus::Modified).staged(),
                GitFile::new("src/utils.rs", GitFileStatus::Added).staged(),
            ],
            unstaged: vec![
                GitFile::new("src/lib.rs", GitFileStatus::Modified),
                GitFile::new("README.md", GitFileStatus::Modified),
                GitFile::new("Cargo.toml", GitFileStatus::Deleted),
            ],
            untracked: vec![GitFile::new("new_file.rs", GitFileStatus::Untracked)],
            ahead: 2,
            behind: 0,
            has_merge_conflicts: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct BranchSelector {
    pub branches: Vec<String>,
    pub current_branch: String,
    pub is_open: bool,
}

impl BranchSelector {
    pub fn new(current_branch: impl Into<String>) -> Self {
        Self {
            branches: vec![
                "main".to_string(),
                "develop".to_string(),
                "feature/auth".to_string(),
            ],
            current_branch: current_branch.into(),
            is_open: false,
        }
    }

    pub fn toggle(&mut self) {
        self.is_open = !self.is_open;
    }

    pub fn select(&mut self, branch: String) {
        self.current_branch = branch;
        self.is_open = false;
    }
}

#[derive(Debug, Clone)]
pub struct GitToolbar {
    pub items: Vec<String>,
    pub active_index: usize,
}

impl GitToolbar {
    pub fn new() -> Self {
        Self {
            items: vec![
                "Changes".to_string(),
                "History".to_string(),
                "Stash".to_string(),
            ],
            active_index: 0,
        }
    }

    pub fn select(&mut self, index: usize) {
        if index < self.items.len() {
            self.active_index = index;
        }
    }
}

impl Default for GitToolbar {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub enum GitPanelMessage {
    ChangeView(GitPanelView),
    ToggleBranchSelector,
    SelectBranch(String),
    ToggleFileStage(String),
    UpdateCommitMessage(String),
    SubmitCommit,
    Refresh,
    DiffNextFile,
    DiffPrevFile,
    DiffToggleView,
    HistorySelectCommit(usize),
    HistoryToggleView,
}

pub struct GitFullPanel {
    current_view: GitPanelView,
    status: GitStatusState,
    commit: CommitState,
    branch_selector: BranchSelector,
    toolbar: GitToolbar,
    diff_viewer: DiffViewer,
    history: HistoryTimeline,
}

impl GitFullPanel {
    pub fn new() -> Self {
        Self {
            current_view: GitPanelView::Status,
            status: GitStatusState::new(),
            commit: CommitState::new(),
            branch_selector: BranchSelector::new("main"),
            toolbar: GitToolbar::new(),
            diff_viewer: DiffViewer::new(DiffState::new()),
            history: HistoryTimeline::new(HistoryState::new()),
        }
    }

    pub fn current_view(&self) -> GitPanelView {
        self.current_view
    }

    pub fn set_view(&mut self, view: GitPanelView) {
        self.current_view = view;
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

    pub fn diff_viewer(&self) -> &DiffViewer {
        &self.diff_viewer
    }

    pub fn diff_viewer_mut(&mut self) -> &mut DiffViewer {
        &mut self.diff_viewer
    }

    pub fn history(&self) -> &HistoryTimeline {
        &self.history
    }

    pub fn history_mut(&mut self) -> &mut HistoryTimeline {
        &mut self.history
    }

    pub fn update(&mut self, message: GitPanelMessage) {
        match message {
            GitPanelMessage::ChangeView(view) => {
                self.current_view = view;
            }
            GitPanelMessage::ToggleBranchSelector => {
                self.branch_selector.toggle();
            }
            GitPanelMessage::SelectBranch(branch) => {
                self.branch_selector.select(branch);
                self.status.branch = self.branch_selector.current_branch.clone();
            }
            GitPanelMessage::ToggleFileStage(path) => {
                if self.status.staged.iter().any(|f| f.path == path) {
                    if let Some(pos) = self.status.staged.iter().position(|f| f.path == path) {
                        let mut file = self.status.staged.remove(pos);
                        file.staged = false;
                        match file.status {
                            GitFileStatus::Untracked => self.status.untracked.push(file),
                            _ => self.status.unstaged.push(file),
                        }
                    }
                } else {
                    if let Some(pos) = self.status.unstaged.iter().position(|f| f.path == path) {
                        let mut file = self.status.unstaged.remove(pos);
                        file.staged = true;
                        self.status.staged.push(file);
                    } else if let Some(pos) =
                        self.status.untracked.iter().position(|f| f.path == path)
                    {
                        let mut file = self.status.untracked.remove(pos);
                        file.staged = true;
                        self.status.staged.push(file);
                    }
                }
                self.commit.has_staged_changes = !self.status.staged.is_empty();
            }
            GitPanelMessage::UpdateCommitMessage(msg) => {
                self.commit.set_message(msg);
            }
            GitPanelMessage::SubmitCommit => {
                if self.commit.is_valid() {
                    self.commit.message.clear();
                    self.status.staged.clear();
                    self.commit.has_staged_changes = false;
                }
            }
            GitPanelMessage::Refresh => {}
            GitPanelMessage::DiffNextFile => {
                self.diff_viewer.update(DiffMessage::NextFile);
            }
            GitPanelMessage::DiffPrevFile => {
                self.diff_viewer.update(DiffMessage::PrevFile);
            }
            GitPanelMessage::DiffToggleView => {
                self.diff_viewer.update(DiffMessage::ToggleViewMode);
            }
            GitPanelMessage::HistorySelectCommit(idx) => {
                self.history.update(HistoryMessage::SelectCommit(idx));
            }
            GitPanelMessage::HistoryToggleView => {
                self.history.update(HistoryMessage::ToggleViewMode);
            }
        }
    }

    fn view_header(&self) -> Element<'_, GitPanelMessage> {
        let branch_icon = text("⎇")
            .size(14)
            .color(crate::theme::tokens::parse_color_or(
                TEXT_SECONDARY,
                Color::from_rgb8(0x8C, 0x8D, 0x8F),
            ));

        let branch_text = text(&self.branch_selector.current_branch)
            .size(FONT_SIZE_BODY)
            .color(crate::theme::tokens::parse_color_or(
                TEXT_PRIMARY,
                Color::WHITE,
            ));

        let branch_btn = button(
            row![branch_icon, branch_text]
                .spacing(SPACE_8)
                .align_y(Alignment::Center),
        )
        .padding([SPACE_8, SPACE_12])
        .on_press(GitPanelMessage::ToggleBranchSelector)
        .style(
            move |_theme: &Theme, _status: button::Status| button::Style {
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
            },
        );

        let sync_text = if self.status.ahead > 0 || self.status.behind > 0 {
            format!("↑{} ↓{}", self.status.ahead, self.status.behind)
        } else {
            "Synced".to_string()
        };

        let sync_label =
            text(sync_text)
                .size(FONT_SIZE_CAPTION)
                .color(crate::theme::tokens::parse_color_or(
                    TEXT_SECONDARY,
                    Color::from_rgb8(0x8C, 0x8D, 0x8F),
                ));

        let pull_btn = button(text("Pull").size(FONT_SIZE_CAPTION))
            .padding([SPACE_4, SPACE_8])
            .style(|_theme: &Theme, _status| button::Style {
                background: Some(Background::Color(Color::TRANSPARENT)),
                text_color: crate::theme::tokens::parse_color_or(
                    TEXT_SECONDARY,
                    Color::from_rgb8(0x8C, 0x8D, 0x8F),
                ),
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

        let push_btn = button(text("Push").size(FONT_SIZE_CAPTION))
            .padding([SPACE_4, SPACE_8])
            .style(|_theme: &Theme, _status| button::Style {
                background: Some(Background::Color(Color::TRANSPARENT)),
                text_color: crate::theme::tokens::parse_color_or(
                    TEXT_SECONDARY,
                    Color::from_rgb8(0x8C, 0x8D, 0x8F),
                ),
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

        container(
            row![
                branch_btn,
                sync_label,
                pull_btn,
                push_btn,
                text(""),
                button(text("↻").size(14))
                    .padding([SPACE_4, SPACE_8])
                    .on_press(GitPanelMessage::Refresh)
                    .style(|_theme: &Theme, _status| button::Style {
                        background: Some(Background::Color(Color::TRANSPARENT)),
                        text_color: parse_color_or(
                            TEXT_SECONDARY,
                            Color::from_rgb8(0x8C, 0x8D, 0x8F)
                        ),
                        border: Border {
                            radius: RADIUS_8.into(),
                            width: 0.0,
                            color: Color::TRANSPARENT,
                        },
                        ..Default::default()
                    }),
            ]
            .spacing(SPACE_8)
            .align_y(Alignment::Center),
        )
        .padding([SPACE_12, SPACE_16])
        .width(Length::Fill)
        .height(HEADER_HEIGHT)
        .style(move |_theme: &Theme| container::Style {
            background: Some(Background::Color(crate::theme::tokens::parse_color_or(
                BG_SURFACE,
                Color::from_rgb8(0x1C, 0x1C, 0x1D),
            ))),
            border: Border {
                radius: 0.0.into(),
                width: 0.0,
                color: Color::TRANSPARENT,
            },
            ..Default::default()
        })
        .into()
    }

    fn view_file_item<'a>(&self, file: &'a GitFile) -> Element<'a, GitPanelMessage> {
        let status_color = file.status.color();
        let status_letter = file.status.letter();

        let checkbox = text(if file.staged { "☑" } else { "☐" }).size(14).color(
            crate::theme::tokens::parse_color_or(
                TEXT_SECONDARY,
                Color::from_rgb8(0x8C, 0x8D, 0x8F),
            ),
        );

        let status_icon = text(status_letter)
            .size(FONT_SIZE_CODE)
            .font(iced::Font::MONOSPACE)
            .color(status_color);

        let filename =
            text(&file.path)
                .size(FONT_SIZE_CODE)
                .color(crate::theme::tokens::parse_color_or(
                    TEXT_PRIMARY,
                    Color::WHITE,
                ));

        button(
            row![checkbox, status_icon, filename]
                .spacing(SPACE_8)
                .align_y(Alignment::Center),
        )
        .padding([SPACE_4, SPACE_8])
        .width(Length::Fill)
        .on_press(GitPanelMessage::ToggleFileStage(file.path.clone()))
        .style(
            move |_theme: &Theme, _status: button::Status| button::Style {
                background: Some(Background::Color(Color::TRANSPARENT)),
                text_color: crate::theme::tokens::parse_color_or(TEXT_PRIMARY, Color::WHITE),
                border: Border {
                    radius: RADIUS_8.into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..Default::default()
            },
        )
        .into()
    }

    fn view_section<'a>(
        &self,
        title: &'a str,
        files: &'a [GitFile],
    ) -> Element<'a, GitPanelMessage> {
        let mut content = column![].spacing(SPACE_4);

        let header = text(format!("{} ({})", title, files.len()))
            .size(FONT_SIZE_CAPTION)
            .color(crate::theme::tokens::parse_color_or(
                TEXT_SECONDARY,
                Color::from_rgb8(0x8C, 0x8D, 0x8F),
            ));

        content = content.push(container(header).padding([SPACE_4, SPACE_8]));

        for file in files {
            content = content.push(self.view_file_item(file));
        }

        container(content)
            .padding(0)
            .width(Length::Fill)
            .style(move |_theme: &Theme| container::Style {
                background: Some(Background::Color(Color::TRANSPARENT)),
                ..Default::default()
            })
            .into()
    }

    fn view_commit_area(&self) -> Element<'_, GitPanelMessage> {
        let message_input = text_input("Commit message...", &self.commit.message)
            .on_input(GitPanelMessage::UpdateCommitMessage)
            .on_submit_maybe(if self.commit.is_valid() {
                Some(GitPanelMessage::SubmitCommit)
            } else {
                None
            })
            .padding([SPACE_8, SPACE_12])
            .width(Length::Fill);

        let accent_lime =
            crate::theme::tokens::parse_color_or(ACCENT_LIME, Color::from_rgb8(0xB2, 0xFF, 0x22));
        let dark_text =
            crate::theme::tokens::parse_color_or(BG_PRIMARY, Color::from_rgb8(0x14, 0x14, 0x15));

        let commit_button = button(text("Commit").size(FONT_SIZE_BODY))
            .on_press_maybe(if self.commit.is_valid() {
                Some(GitPanelMessage::SubmitCommit)
            } else {
                None
            })
            .padding([SPACE_8, SPACE_16])
            .style(move |_theme: &Theme, status: button::Status| {
                let bg = match status {
                    button::Status::Hovered => Color::from_rgb(
                        accent_lime.r * 0.92,
                        accent_lime.g * 0.92,
                        accent_lime.b * 0.92,
                    ),
                    button::Status::Pressed => Color::from_rgb(
                        accent_lime.r * 0.85,
                        accent_lime.g * 0.85,
                        accent_lime.b * 0.85,
                    ),
                    _ => accent_lime,
                };

                button::Style {
                    background: Some(Background::Color(bg)),
                    text_color: dark_text,
                    border: Border {
                        radius: RADIUS_8.into(),
                        width: 0.0,
                        color: Color::TRANSPARENT,
                    },
                    ..Default::default()
                }
            });

        container(column![message_input, commit_button].spacing(SPACE_8))
            .padding(SPACE_12)
            .width(Length::Fill)
            .style(move |_theme: &Theme| container::Style {
                background: Some(Background::Color(crate::theme::tokens::parse_color_or(
                    BG_SURFACE,
                    Color::from_rgb8(0x1C, 0x1C, 0x1D),
                ))),
                border: Border {
                    radius: RADIUS_12.into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..Default::default()
            })
            .into()
    }

    fn view_status(&self) -> Element<'_, GitPanelMessage> {
        let staged = self.view_section("Staged Changes", &self.status.staged);
        let unstaged = self.view_section("Unstaged Changes", &self.status.unstaged);
        let untracked = self.view_section("Untracked Files", &self.status.untracked);
        let commit = self.view_commit_area();

        scrollable(column![staged, unstaged, untracked, commit].spacing(SPACE_12))
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    fn view_difference(&self) -> Element<'_, GitPanelMessage> {
        self.diff_viewer.view().map(|m| match m {
            DiffMessage::NextFile => GitPanelMessage::DiffNextFile,
            DiffMessage::PrevFile => GitPanelMessage::DiffPrevFile,
            DiffMessage::ToggleViewMode => GitPanelMessage::DiffToggleView,
            DiffMessage::SelectFile(_) => GitPanelMessage::DiffNextFile,
            DiffMessage::Scroll(_) => GitPanelMessage::DiffToggleView,
        })
    }

    fn view_history(&self) -> Element<'_, GitPanelMessage> {
        self.history.view().map(|m| match m {
            HistoryMessage::SelectCommit(idx) => GitPanelMessage::HistorySelectCommit(idx),
            HistoryMessage::ClearSelection => GitPanelMessage::HistoryToggleView,
            HistoryMessage::ToggleViewMode => GitPanelMessage::HistoryToggleView,
            HistoryMessage::SetSearch(_) => GitPanelMessage::HistoryToggleView,
            HistoryMessage::Scroll(_) => GitPanelMessage::HistoryToggleView,
            HistoryMessage::ViewCommitDiff(_) => GitPanelMessage::HistoryToggleView,
        })
    }

    pub fn view(&self) -> Element<'_, GitPanelMessage> {
        let header = self.view_header();

        let content: Element<'_, GitPanelMessage> = match self.current_view {
            GitPanelView::Status => self.view_status(),
            GitPanelView::Difference => self.view_difference(),
            GitPanelView::History => self.view_history(),
            GitPanelView::Dropdown => self.view_status(),
        };

        container(column![header, content].spacing(0))
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_theme: &Theme| container::Style {
                background: Some(Background::Color(crate::theme::tokens::parse_color_or(
                    BG_PRIMARY,
                    Color::from_rgb8(0x14, 0x14, 0x15),
                ))),
                border: Border {
                    radius: RADIUS_24.into(),
                    width: 1.0,
                    color: crate::theme::tokens::parse_color_or(
                        BORDER_DEFAULT,
                        Color::from_rgb8(0x2E, 0x2F, 0x31),
                    ),
                },
                ..Default::default()
            })
            .into()
    }

    pub fn with_mock_data() -> Self {
        let mut panel = Self::new();
        panel.status = GitStatusState::with_mock_data();
        panel.commit.has_staged_changes = !panel.status.staged.is_empty();
        panel.diff_viewer = DiffViewer::with_mock_data();
        panel.history = HistoryTimeline::with_mock_data();
        panel
    }
}

impl Default for GitFullPanel {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn git_status_state_total_changes() {
        let state = GitStatusState::with_mock_data();
        assert!(state.total_changes() > 0);
    }

    #[test]
    fn branch_selector_toggle() {
        let mut selector = BranchSelector::new("main");
        assert!(!selector.is_open);

        selector.toggle();
        assert!(selector.is_open);

        selector.toggle();
        assert!(!selector.is_open);
    }

    #[test]
    fn git_toolbar_creation() {
        let toolbar = GitToolbar::new();
        assert_eq!(toolbar.items.len(), 3);
        assert_eq!(toolbar.active_index, 0);
    }

    #[test]
    fn git_full_panel_creation() {
        let panel = GitFullPanel::new();
        assert_eq!(panel.current_view(), GitPanelView::Status);
        assert!(panel.status().staged.is_empty());
    }

    #[test]
    fn git_full_panel_with_mock_data() {
        let panel = GitFullPanel::with_mock_data();
        assert!(!panel.status().staged.is_empty());
        assert!(panel.commit().has_staged_changes);
    }

    #[test]
    fn git_full_panel_view_change() {
        let mut panel = GitFullPanel::new();
        panel.set_view(GitPanelView::History);
        assert_eq!(panel.current_view(), GitPanelView::History);

        panel.set_view(GitPanelView::Difference);
        assert_eq!(panel.current_view(), GitPanelView::Difference);
    }

    #[test]
    fn git_full_panel_file_staging() {
        let mut panel = GitFullPanel::with_mock_data();
        let initial_staged = panel.status().staged.len();

        panel.update(GitPanelMessage::ToggleFileStage("src/main.rs".to_string()));
        assert_eq!(panel.status().staged.len(), initial_staged - 1);

        panel.update(GitPanelMessage::ToggleFileStage("src/main.rs".to_string()));
        assert_eq!(panel.status().staged.len(), initial_staged);
    }

    #[test]
    fn git_full_panel_commit_message() {
        let mut panel = GitFullPanel::with_mock_data();
        panel.update(GitPanelMessage::UpdateCommitMessage(
            "Test commit".to_string(),
        ));
        assert_eq!(panel.commit().message, "Test commit");
    }

    #[test]
    fn git_full_panel_view_renders() {
        let panel = GitFullPanel::with_mock_data();
        let _view: Element<'_, GitPanelMessage> = panel.view();
    }

    #[test]
    fn git_full_panel_dimensions_match_figma() {
        assert_eq!(HEADER_HEIGHT, 56.0, "Header height must be 56px from Figma");
        assert_eq!(FOOTER_HEIGHT, 42.0, "Footer height must be 42px from Figma");
        assert_eq!(RADIUS_24, 24.0, "Panel radius must be 24px from Figma");
    }
}
