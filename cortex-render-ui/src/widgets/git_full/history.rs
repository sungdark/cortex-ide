//! History Timeline - Git commit history visualization
//!
//! Layout from Figma (Show history for File_Name.tsx variant):
//! - Panel: 1543x925px
//! - Timeline with commit dots connected by vertical line
//! - Commit info: hash, message, author, timestamp

use crate::theme::tokens::{
    ACCENT_BLUE, ACCENT_LIME, BG_PRIMARY, BG_SURFACE, BORDER_DEFAULT, FONT_SIZE_BODY,
    FONT_SIZE_CAPTION, FONT_SIZE_CODE, RADIUS_8, RADIUS_16, SPACE_4, SPACE_8, SPACE_12, SPACE_16,
    TERMINAL_YELLOW, TEXT_PRIMARY, TEXT_SECONDARY, parse_color_or,
};
use iced::widget::{button, column, container, row, scrollable, text};
use iced::{Alignment, Background, Border, Color, Element, Length, Theme};

pub const COMMIT_DOT_SIZE: f32 = 12.0;
pub const LINE_WIDTH: f32 = 2.0;

#[derive(Debug, Clone)]
pub struct CommitAuthor {
    pub name: String,
    pub email: String,
    pub avatar_url: Option<String>,
}

impl CommitAuthor {
    pub fn new(name: impl Into<String>, email: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            email: email.into(),
            avatar_url: None,
        }
    }

    pub fn display_name(&self) -> &str {
        &self.name
    }
}

#[derive(Debug, Clone)]
pub struct CommitInfo {
    pub hash: String,
    pub short_hash: String,
    pub message: String,
    pub author: CommitAuthor,
    pub timestamp: i64,
    pub is_head: bool,
    pub is_merge: bool,
    pub branch: Option<String>,
}

impl CommitInfo {
    pub fn new(
        hash: impl Into<String>,
        message: impl Into<String>,
        author: CommitAuthor,
        timestamp: i64,
    ) -> Self {
        let hash_str = hash.into();
        let short = if hash_str.len() > 7 {
            hash_str[..7].to_string()
        } else {
            hash_str.clone()
        };

        Self {
            hash: hash_str,
            short_hash: short,
            message: message.into(),
            author,
            timestamp,
            is_head: false,
            is_merge: false,
            branch: None,
        }
    }

    pub fn head(mut self) -> Self {
        self.is_head = true;
        self
    }

    pub fn merge(mut self) -> Self {
        self.is_merge = true;
        self
    }

    pub fn branch(mut self, branch: impl Into<String>) -> Self {
        self.branch = Some(branch.into());
        self
    }

    pub fn format_timestamp(&self) -> String {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as i64;
        let diff = now - self.timestamp;

        if diff < 60 {
            "just now".to_string()
        } else if diff < 3600 {
            format!("{}m ago", diff / 60)
        } else if diff < 86400 {
            format!("{}h ago", diff / 3600)
        } else if diff < 604800 {
            format!("{}d ago", diff / 86400)
        } else {
            format!("{}w ago", diff / 604800)
        }
    }

    pub fn with_mock_data() -> Vec<Self> {
        vec![
            CommitInfo::new(
                "a1b2c3d4e5f6789012345678901234567890abcd",
                "feat: Add new authentication system",
                CommitAuthor::new("John Doe", "john@example.com"),
                1709500000,
            )
            .head()
            .branch("main"),
            CommitInfo::new(
                "b2c3d4e5f6789012345678901234567890abcde1",
                "fix: Resolve memory leak in parser",
                CommitAuthor::new("Jane Smith", "jane@example.com"),
                1709400000,
            ),
            CommitInfo::new(
                "c3d4e5f6789012345678901234567890abcde2",
                "Merge branch 'feature/auth' into main",
                CommitAuthor::new("John Doe", "john@example.com"),
                1709300000,
            )
            .merge(),
            CommitInfo::new(
                "d4e5f6789012345678901234567890abcde3",
                "refactor: Clean up utility functions",
                CommitAuthor::new("Bob Wilson", "bob@example.com"),
                1709200000,
            ),
            CommitInfo::new(
                "e5f6789012345678901234567890abcde4",
                "docs: Update README with new setup instructions",
                CommitAuthor::new("Alice Brown", "alice@example.com"),
                1709100000,
            ),
        ]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HistoryViewMode {
    #[default]
    Timeline,
    List,
    Graph,
}

#[derive(Debug, Clone)]
pub struct HistoryState {
    pub commits: Vec<CommitInfo>,
    pub selected_index: Option<usize>,
    pub scroll_offset: f32,
    pub view_mode: HistoryViewMode,
    pub file_filter: Option<String>,
    pub author_filter: Option<String>,
    pub search_query: String,
}

impl HistoryState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_commits(&mut self, commits: Vec<CommitInfo>) {
        self.commits = commits;
        self.selected_index = None;
        self.scroll_offset = 0.0;
    }

    pub fn select_commit(&mut self, index: usize) {
        if index < self.commits.len() {
            self.selected_index = Some(index);
        }
    }

    pub fn clear_selection(&mut self) {
        self.selected_index = None;
    }

    pub fn selected_commit(&self) -> Option<&CommitInfo> {
        self.selected_index.and_then(|i| self.commits.get(i))
    }

    pub fn toggle_view_mode(&mut self) {
        self.view_mode = match self.view_mode {
            HistoryViewMode::Timeline => HistoryViewMode::List,
            HistoryViewMode::List => HistoryViewMode::Graph,
            HistoryViewMode::Graph => HistoryViewMode::Timeline,
        }
    }

    pub fn set_search(&mut self, query: String) {
        self.search_query = query;
    }

    pub fn filtered_commits(&self) -> Vec<(usize, &CommitInfo)> {
        self.commits
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                if self.search_query.is_empty() {
                    true
                } else {
                    let q = self.search_query.to_lowercase();
                    c.message.to_lowercase().contains(&q)
                        || c.short_hash.to_lowercase().contains(&q)
                        || c.author.name.to_lowercase().contains(&q)
                }
            })
            .collect()
    }

    pub fn with_mock_data() -> Self {
        let mut state = Self::new();
        state.set_commits(CommitInfo::with_mock_data());
        state
    }
}

impl Default for HistoryState {
    fn default() -> Self {
        Self {
            commits: Vec::new(),
            selected_index: None,
            scroll_offset: 0.0,
            view_mode: HistoryViewMode::Timeline,
            file_filter: None,
            author_filter: None,
            search_query: String::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum HistoryMessage {
    SelectCommit(usize),
    ClearSelection,
    ToggleViewMode,
    SetSearch(String),
    Scroll(f32),
    ViewCommitDiff(usize),
}

pub struct HistoryTimeline {
    state: HistoryState,
}

impl HistoryTimeline {
    pub fn new(state: HistoryState) -> Self {
        Self { state }
    }

    pub fn state(&self) -> &HistoryState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut HistoryState {
        &mut self.state
    }

    pub fn update(&mut self, message: HistoryMessage) {
        match message {
            HistoryMessage::SelectCommit(idx) => self.state.select_commit(idx),
            HistoryMessage::ClearSelection => self.state.clear_selection(),
            HistoryMessage::ToggleViewMode => self.state.toggle_view_mode(),
            HistoryMessage::SetSearch(query) => self.state.set_search(query),
            HistoryMessage::Scroll(offset) => {
                self.state.scroll_offset = (self.state.scroll_offset + offset).max(0.0);
            }
            HistoryMessage::ViewCommitDiff(_idx) => {}
        }
    }

    fn view_commit_item<'a>(
        &self,
        index: usize,
        commit: &'a CommitInfo,
        is_selected: bool,
    ) -> Element<'a, HistoryMessage> {
        let _dot_color = if commit.is_head {
            crate::theme::tokens::parse_color_or(ACCENT_LIME, Color::from_rgb8(0xB2, 0xFF, 0x22))
        } else if commit.is_merge {
            crate::theme::tokens::parse_color_or(ACCENT_BLUE, Color::from_rgb8(0x26, 0x6F, 0xCF))
        } else {
            crate::theme::tokens::parse_color_or(TEXT_SECONDARY, Color::from_rgb8(0x8C, 0x8D, 0x8F))
        };

        let bg_color = if is_selected {
            crate::theme::tokens::parse_color_or(BG_SURFACE, Color::from_rgb8(0x1C, 0x1C, 0x1D))
        } else {
            Color::TRANSPARENT
        };

        let hash_text = text(&commit.short_hash)
            .size(FONT_SIZE_CODE)
            .font(iced::Font::MONOSPACE)
            .color(crate::theme::tokens::parse_color_or(
                TERMINAL_YELLOW,
                Color::from_rgb8(0xFB, 0xBF, 0x24),
            ));

        let message_text =
            text(&commit.message)
                .size(FONT_SIZE_BODY)
                .color(crate::theme::tokens::parse_color_or(
                    TEXT_PRIMARY,
                    Color::WHITE,
                ));

        let author_text = text(commit.author.display_name())
            .size(FONT_SIZE_CAPTION)
            .color(crate::theme::tokens::parse_color_or(
                TEXT_SECONDARY,
                Color::from_rgb8(0x8C, 0x8D, 0x8F),
            ));

        let time_text = text(commit.format_timestamp())
            .size(FONT_SIZE_CAPTION)
            .color(crate::theme::tokens::parse_color_or(
                TEXT_SECONDARY,
                Color::from_rgb8(0x8C, 0x8D, 0x8F),
            ));

        let branch_badge = if let Some(ref branch) = commit.branch {
            Some(
                container(text(branch).size(FONT_SIZE_CAPTION))
                    .padding([SPACE_4, SPACE_8])
                    .style(move |_theme: &Theme| container::Style {
                        background: Some(Background::Color(crate::theme::tokens::parse_color_or(
                            ACCENT_BLUE,
                            Color::from_rgb8(0x26, 0x6F, 0xCF),
                        ))),
                        text_color: Some(Color::WHITE),
                        border: Border {
                            radius: RADIUS_8.into(),
                            width: 0.0,
                            color: Color::TRANSPARENT,
                        },
                        ..Default::default()
                    }),
            )
        } else {
            None
        };

        let mut content_row = row![hash_text, message_text, author_text, time_text]
            .spacing(SPACE_12)
            .align_y(Alignment::Center);

        if let Some(badge) = branch_badge {
            content_row = content_row.push(badge);
        }

        button(content_row)
            .padding([SPACE_8, SPACE_16])
            .width(Length::Fill)
            .on_press(HistoryMessage::SelectCommit(index))
            .style(
                move |_theme: &Theme, _status: button::Status| button::Style {
                    background: Some(Background::Color(bg_color)),
                    text_color: crate::theme::tokens::parse_color_or(TEXT_PRIMARY, Color::WHITE),
                    border: Border {
                        radius: RADIUS_8.into(),
                        width: if is_selected { 1.0 } else { 0.0 },
                        color: crate::theme::tokens::parse_color_or(
                            BORDER_DEFAULT,
                            Color::from_rgb8(0x2E, 0x2F, 0x31),
                        ),
                    },
                    ..Default::default()
                },
            )
            .into()
    }

    pub fn view(&self) -> Element<'_, HistoryMessage> {
        let filtered = self.state.filtered_commits();

        let items: Vec<Element<'_, HistoryMessage>> = if filtered.is_empty() {
            vec![
                container(
                    text("No commits found")
                        .size(FONT_SIZE_BODY)
                        .color(parse_color_or(
                            TEXT_SECONDARY,
                            Color::from_rgb8(0x8C, 0x8D, 0x8F),
                        )),
                )
                .width(Length::Fill)
                .padding(SPACE_16)
                .align_x(iced::Alignment::Center)
                .align_y(iced::Alignment::Center)
                .into(),
            ]
        } else {
            filtered
                .into_iter()
                .map(|(idx, commit)| {
                    let is_selected = self.state.selected_index == Some(idx);
                    self.view_commit_item(idx, commit, is_selected)
                })
                .collect()
        };

        let content = scrollable(column(items).spacing(SPACE_4))
            .width(Length::Fill)
            .height(Length::Fill);

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(SPACE_12)
            .style(move |_theme: &Theme| container::Style {
                background: Some(Background::Color(crate::theme::tokens::parse_color_or(
                    BG_PRIMARY,
                    Color::from_rgb8(0x14, 0x14, 0x15),
                ))),
                border: Border {
                    radius: RADIUS_16.into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..Default::default()
            })
            .into()
    }

    pub fn with_mock_data() -> Self {
        Self::new(HistoryState::with_mock_data())
    }
}

impl Default for HistoryTimeline {
    fn default() -> Self {
        Self::new(HistoryState::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commit_author_creation() {
        let author = CommitAuthor::new("Test User", "test@example.com");
        assert_eq!(author.name, "Test User");
        assert_eq!(author.email, "test@example.com");
    }

    #[test]
    fn commit_info_short_hash() {
        let commit = CommitInfo::new(
            "a1b2c3d4e5f6789012345678901234567890abcd",
            "test",
            CommitAuthor::new("Test", "test@test.com"),
            0,
        );
        assert_eq!(commit.short_hash, "a1b2c3d");
    }

    #[test]
    fn commit_info_timestamp_format() {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64;

        let just_now = CommitInfo::new("hash", "msg", CommitAuthor::new("a", "b"), now);
        assert_eq!(just_now.format_timestamp(), "just now");

        let mins_ago = CommitInfo::new("hash", "msg", CommitAuthor::new("a", "b"), now - 120);
        assert_eq!(mins_ago.format_timestamp(), "2m ago");

        let hours_ago = CommitInfo::new("hash", "msg", CommitAuthor::new("a", "b"), now - 7200);
        assert_eq!(hours_ago.format_timestamp(), "2h ago");
    }

    #[test]
    fn history_state_creation() {
        let state = HistoryState::new();
        assert!(state.commits.is_empty());
        assert!(state.selected_index.is_none());
    }

    #[test]
    fn history_state_selection() {
        let mut state = HistoryState::with_mock_data();
        state.select_commit(0);
        assert_eq!(state.selected_index, Some(0));

        state.clear_selection();
        assert!(state.selected_index.is_none());
    }

    #[test]
    fn history_state_view_mode_toggle() {
        let mut state = HistoryState::new();
        assert_eq!(state.view_mode, HistoryViewMode::Timeline);

        state.toggle_view_mode();
        assert_eq!(state.view_mode, HistoryViewMode::List);

        state.toggle_view_mode();
        assert_eq!(state.view_mode, HistoryViewMode::Graph);

        state.toggle_view_mode();
        assert_eq!(state.view_mode, HistoryViewMode::Timeline);
    }

    #[test]
    fn history_state_filter() {
        let state = HistoryState::with_mock_data();
        let filtered = state.filtered_commits();
        assert_eq!(filtered.len(), state.commits.len());

        let mut state = HistoryState::with_mock_data();
        state.set_search("fix".to_string());
        let filtered = state.filtered_commits();
        assert_eq!(filtered.len(), 1);
        assert!(filtered[0].1.message.contains("fix"));
    }

    #[test]
    fn history_timeline_creation() {
        let timeline = HistoryTimeline::with_mock_data();
        assert!(!timeline.state().commits.is_empty());
    }

    #[test]
    fn history_timeline_view_renders() {
        let timeline = HistoryTimeline::with_mock_data();
        let _view: Element<'_, HistoryMessage> = timeline.view();
    }
}
