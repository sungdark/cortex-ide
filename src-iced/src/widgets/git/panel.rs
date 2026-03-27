//! Git Panel - Unified Git status and commit interface

use crate::theme::tokens::{
    ACCENT_LIME, BG_PRIMARY, RADIUS_8, SPACE_12, SPACE_16, SPACE_4, SPACE_8,
};
use crate::theme::{CortexTheme, ThemeColors};
use crate::widgets::git::{
    CommitMessage, CommitPanel, CommitState, GitFile, GitFileStatus, GitStatusMessage,
    GitStatusPanel, GitStatusState,
};
use iced::widget::{button, checkbox, column, container, row, scrollable, text, text_input};
use iced::{Alignment, Background, Border, Color, Element, Length, Theme};

#[derive(Debug, Clone)]
pub enum GitPanelMessage {
    Status(GitStatusMessage),
    Commit(CommitMessage),
    ToggleFileStage(String),
    SelectBranch,
}

pub struct GitPanel {
    status_state: GitStatusState,
    commit_state: CommitState,
    theme: CortexTheme,
}

impl GitPanel {
    pub fn new() -> Self {
        Self {
            status_state: GitStatusState::default(),
            commit_state: CommitState::new(),
            theme: CortexTheme::default(),
        }
    }

    pub fn with_state(status: GitStatusState, commit: CommitState) -> Self {
        Self {
            status_state: status,
            commit_state: commit,
            theme: CortexTheme::default(),
        }
    }

    pub fn with_theme(mut self, theme: CortexTheme) -> Self {
        self.theme = theme;
        self
    }

    pub fn status(&self) -> &GitStatusState {
        &self.status_state
    }

    pub fn status_mut(&mut self) -> &mut GitStatusState {
        &mut self.status_state
    }

    pub fn commit(&self) -> &CommitState {
        &self.commit_state
    }

    pub fn commit_mut(&mut self) -> &mut CommitState {
        &mut self.commit_state
    }

    pub fn update(&mut self, message: GitPanelMessage) -> Option<String> {
        match message {
            GitPanelMessage::Status(msg) => {
                let mut panel = GitStatusPanel::new(self.status_state.clone());
                let result = panel.update(msg);
                self.status_state = panel.state().clone();
                result
            }
            GitPanelMessage::Commit(msg) => {
                let mut panel = CommitPanel::new(self.commit_state.clone());
                let result = panel.update(msg);
                self.commit_state = panel.state().clone();
                result
            }
            GitPanelMessage::ToggleFileStage(path) => {
                if self.status_state.staged.iter().any(|f| f.path == path) {
                    self.status_state.unstage_file(&path);
                } else {
                    self.status_state.stage_file(&path);
                }
                self.sync_staged_state();
                None
            }
            GitPanelMessage::SelectBranch => None,
        }
    }

    fn sync_staged_state(&mut self) {
        self.commit_state.has_staged_changes = !self.status_state.staged.is_empty();
    }

    fn branch_header(&self, colors: &ThemeColors) -> Element<'_, GitPanelMessage> {
        let branch_text = if self.status_state.branch.is_empty() {
            "main".to_string()
        } else {
            self.status_state.branch.clone()
        };

        let text_color = colors.text;
        let muted_color = colors.text_muted;
        let border_color = colors.border;

        let branch_label = text(branch_text).size(13).color(text_color);

        let branch_icon = text("⎇ ").size(14).color(muted_color);

        let branch_button = button(
            row![branch_icon, branch_label]
                .spacing(SPACE_8 as f32)
                .align_y(Alignment::Center),
        )
        .padding([SPACE_8, SPACE_12])
        .on_press(GitPanelMessage::SelectBranch)
        .style(
            move |_theme: &Theme, _status: button::Status| button::Style {
                background: Some(Background::Color(Color::TRANSPARENT)),
                text_color,
                border: Border {
                    radius: RADIUS_8.into(),
                    width: 1.0,
                    color: border_color,
                },
                ..Default::default()
            },
        );

        container(branch_button)
            .padding([SPACE_4 as u16, 0])
            .width(Length::Fill)
            .into()
    }

    fn file_item<'a>(
        &self,
        file: &'a GitFile,
        _colors: &ThemeColors,
    ) -> Element<'a, GitPanelMessage> {
        let status_color = file.status.color(&ThemeColors::dark());
        let status_letter = file.status.letter();

        let cb = checkbox(file.staged)
            .label("")
            .on_toggle(move |_| GitPanelMessage::ToggleFileStage(file.path.clone()))
            .size(14);

        let status_icon = text(status_letter)
            .size(12)
            .font(iced::Font::MONOSPACE)
            .color(status_color);

        let filename = text(&file.path).size(12);

        row![cb, status_icon, filename]
            .spacing(SPACE_8 as f32)
            .align_y(Alignment::Center)
            .padding([SPACE_4 as u16, SPACE_8 as u16])
            .width(Length::Fill)
            .into()
    }

    fn staged_section(&self, colors: &ThemeColors) -> Element<'_, GitPanelMessage> {
        let mut content = column![].spacing(SPACE_4);

        let header = row![text("Staged Changes").size(11).color(colors.text_muted),]
            .spacing(SPACE_8 as f32)
            .align_y(Alignment::Center);

        content = content.push(container(header).padding([SPACE_4 as u16, SPACE_8 as u16]));

        if self.status_state.staged.is_empty() {
            content = content.push(
                container(text("No staged changes").size(11).color(colors.text_muted))
                    .padding([SPACE_8, SPACE_16])
                    .width(Length::Fill),
            );
        } else {
            for file in &self.status_state.staged {
                content = content.push(self.file_item(file, colors));
            }
        }

        container(content).padding(0).width(Length::Fill).into()
    }

    fn unstaged_section(&self, colors: &ThemeColors) -> Element<'_, GitPanelMessage> {
        let mut content = column![].spacing(SPACE_4);

        let header = row![text("Unstaged Changes").size(11).color(colors.text_muted),]
            .spacing(SPACE_8 as f32)
            .align_y(Alignment::Center);

        content = content.push(container(header).padding([SPACE_4 as u16, SPACE_8 as u16]));

        if self.status_state.unstaged.is_empty() && self.status_state.untracked.is_empty() {
            content = content.push(
                container(
                    text("No unstaged changes")
                        .size(11)
                        .color(colors.text_muted),
                )
                .padding([SPACE_8, SPACE_16])
                .width(Length::Fill),
            );
        } else {
            for file in &self.status_state.unstaged {
                content = content.push(self.file_item(file, colors));
            }
            for file in &self.status_state.untracked {
                content = content.push(self.file_item(file, colors));
            }
        }

        container(content).padding(0).width(Length::Fill).into()
    }

    fn commit_area(&self, _colors: &ThemeColors) -> Element<'_, GitPanelMessage> {
        let message_input = text_input("Commit message...", &self.commit_state.message)
            .on_input(|s| GitPanelMessage::Commit(CommitMessage::UpdateMessage(s)))
            .on_submit_maybe(if self.commit_state.is_valid() {
                Some(GitPanelMessage::Commit(CommitMessage::Submit))
            } else {
                None
            })
            .padding([SPACE_8, SPACE_12])
            .width(Length::Fill);

        let commit_button = button(text("Commit").size(13))
            .on_press_maybe(if self.commit_state.is_valid() {
                Some(GitPanelMessage::Commit(CommitMessage::Submit))
            } else {
                None
            })
            .padding([SPACE_8, SPACE_16])
            .style(move |_theme: &Theme, status: button::Status| {
                let accent = crate::theme::tokens::parse_color(ACCENT_LIME);
                let dark_text = crate::theme::tokens::parse_color(BG_PRIMARY);

                let bg = match status {
                    button::Status::Hovered => {
                        Color::from_rgb(accent.r * 0.92, accent.g * 0.92, accent.b * 0.92)
                    }
                    button::Status::Pressed => {
                        Color::from_rgb(accent.r * 0.85, accent.g * 0.85, accent.b * 0.85)
                    }
                    _ => accent,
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

        let actions = row![commit_button]
            .spacing(SPACE_8 as f32)
            .align_y(Alignment::Center);

        column![message_input, actions]
            .spacing(SPACE_8 as f32)
            .padding(SPACE_12)
            .into()
    }

    pub fn view(&self) -> Element<'_, GitPanelMessage> {
        let colors = ThemeColors::from_theme(self.theme);

        let header = self.branch_header(&colors);
        let staged = self.staged_section(&colors);
        let unstaged = self.unstaged_section(&colors);
        let commit = self.commit_area(&colors);

        let content = column![header, staged, unstaged, commit]
            .spacing(SPACE_12)
            .padding(0);

        container(scrollable(content))
            .padding(SPACE_12)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_theme: &Theme| container::Style {
                background: Some(Background::Color(Color::from_rgb8(0x14, 0x14, 0x15))),
                text_color: None,
                border: Border {
                    radius: RADIUS_8.into(),
                    width: 1.0,
                    color: Color::from_rgb8(0x2E, 0x2F, 0x31),
                },
                shadow: Default::default(),
                snap: true,
            })
            .into()
    }

    pub fn with_mock_data(mut self) -> Self {
        self.status_state = GitStatusState {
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
            selected_file: None,
            inner: None,
        };
        self.commit_state.has_staged_changes = true;
        self
    }
}

impl Default for GitPanel {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commit_button_color_matches_figma() {
        assert_eq!(
            ACCENT_LIME, "#B1FF22",
            "Commit button must use #B1FF22 (ACCENT_LIME) color"
        );
    }

    #[test]
    fn git_panel_creation() {
        let panel = GitPanel::new();
        assert!(panel.status().staged.is_empty());
        assert!(panel.status().unstaged.is_empty());
        assert!(panel.commit().message.is_empty());
    }

    #[test]
    fn git_panel_with_mock_data() {
        let panel = GitPanel::new().with_mock_data();
        assert_eq!(panel.status().branch, "main");
        assert_eq!(panel.status().staged.len(), 2);
        assert_eq!(panel.status().unstaged.len(), 2);
        assert_eq!(panel.status().untracked.len(), 1);
        assert!(panel.commit().has_staged_changes);
    }

    #[test]
    fn git_panel_toggle_file_stage() {
        let mut panel = GitPanel::new().with_mock_data();
        assert_eq!(panel.status().staged.len(), 2);

        panel.update(GitPanelMessage::ToggleFileStage("src/main.rs".to_string()));
        assert_eq!(panel.status().staged.len(), 1);
        assert_eq!(panel.status().unstaged.len(), 3);

        panel.update(GitPanelMessage::ToggleFileStage("src/main.rs".to_string()));
        assert_eq!(panel.status().staged.len(), 2);
        assert_eq!(panel.status().unstaged.len(), 2);
    }

    #[test]
    fn git_panel_commit_message_update() {
        let mut panel = GitPanel::new().with_mock_data();
        panel.update(GitPanelMessage::Commit(CommitMessage::UpdateMessage(
            "Test commit".to_string(),
        )));
        assert_eq!(panel.commit().message, "Test commit");
    }

    #[test]
    fn git_panel_commit_validation() {
        let mut panel = GitPanel::new();
        assert!(!panel.commit().is_valid());

        panel.commit_mut().set_message("Test");
        assert!(!panel.commit().is_valid());

        panel.commit_mut().has_staged_changes = true;
        assert!(panel.commit().is_valid());
    }

    #[test]
    fn git_panel_view_renders() {
        let panel = GitPanel::new().with_mock_data();
        let _view = panel.view();
    }

    #[test]
    fn git_panel_default_theme() {
        let panel = GitPanel::new();
        assert!(matches!(panel.theme, CortexTheme::Dark));
    }

    #[test]
    fn git_panel_tokens_match_figma() {
        use crate::theme::tokens::{
            BG_ELEVATED, BG_SURFACE, BORDER_DEFAULT, TEXT_PRIMARY, TEXT_SECONDARY,
        };

        assert_eq!(BG_PRIMARY, "#141415", "Background must match Figma");
        assert_eq!(BG_SURFACE, "#1C1C1D", "Surface must match Figma");
        assert_eq!(BG_ELEVATED, "#252528", "Elevated must match Figma");
        assert_eq!(TEXT_PRIMARY, "#FCFCFC", "Primary text must match Figma");
        assert_eq!(TEXT_SECONDARY, "#8C8D8F", "Secondary text must match Figma");
        assert_eq!(BORDER_DEFAULT, "#2E2F31", "Border must match Figma");
        assert_eq!(
            ACCENT_LIME, "#B1FF22",
            "Commit button accent must be #B1FF22"
        );
        assert_eq!(RADIUS_8, 8.0, "Border radius must be 8px");
        assert_eq!(SPACE_8, 8, "Spacing 8 must be 8px");
        assert_eq!(SPACE_12, 12, "Spacing 12 must be 12px");
        assert_eq!(SPACE_16, 16, "Spacing 16 must be 16px");
    }

    #[test]
    fn git_file_status_colors() {
        let colors = ThemeColors::dark();

        let modified = GitFileStatus::Modified;
        assert_eq!(modified.letter(), "M");
        assert_eq!(modified.color(&colors), colors.warning);

        let added = GitFileStatus::Added;
        assert_eq!(added.letter(), "A");
        assert_eq!(added.color(&colors), colors.success);

        let deleted = GitFileStatus::Deleted;
        assert_eq!(deleted.letter(), "D");
        assert_eq!(deleted.color(&colors), colors.error);

        let untracked = GitFileStatus::Untracked;
        assert_eq!(untracked.letter(), "?");
        assert_eq!(untracked.color(&colors), colors.text_muted);
    }

    #[test]
    fn git_panel_default_branch_main() {
        let panel = GitPanel::new();
        assert!(panel.status().branch.is_empty() || panel.status().branch == "main");
    }

    #[test]
    fn git_panel_sync_staged_state() {
        let mut panel = GitPanel::new();
        assert!(!panel.commit().has_staged_changes);

        panel
            .status_mut()
            .staged
            .push(GitFile::new("test.rs", GitFileStatus::Modified).staged());
        panel.sync_staged_state();
        assert!(panel.commit().has_staged_changes);

        panel.status_mut().staged.clear();
        panel.sync_staged_state();
        assert!(!panel.commit().has_staged_changes);
    }

    #[test]
    fn commit_button_uses_lime_accent() {
        let lime = ACCENT_LIME;
        assert_eq!(lime, "#B1FF22", "Commit button color MUST be #B1FF22");

        let parsed = Color::parse(ACCENT_LIME);
        assert!(parsed.is_some(), "ACCENT_LIME must be parseable");

        if let Some(color) = parsed {
            let r = (color.r * 255.0) as u8;
            let g = (color.g * 255.0) as u8;
            let b = (color.b * 255.0) as u8;
            assert_eq!(r, 0xB1, "Red channel must be 0xB2");
            assert_eq!(g, 0xFF, "Green channel must be 0xFF");
            assert_eq!(b, 0x22, "Blue channel must be 0x22");
        }
    }
}
