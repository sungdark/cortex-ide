//! Commit message input panel

use crate::theme::{CortexTheme, ThemeColors};
use iced::widget::{button, column, container, row, scrollable, text, text_input};
use iced::{Element, Length, Theme};

#[derive(Debug, Clone, Default)]
pub struct CommitState {
    pub message: String,
    pub amend: bool,
    pub sign_off: bool,
    pub has_staged_changes: bool,
    pub commit_history: Vec<String>,
    pub max_line_length: usize,
}

impl CommitState {
    pub fn new() -> Self {
        Self {
            max_line_length: 72,
            ..Default::default()
        }
    }

    pub fn set_message(&mut self, message: impl Into<String>) {
        self.message = message.into();
    }

    pub fn clear_message(&mut self) {
        self.message.clear();
    }

    pub fn add_to_history(&mut self, message: impl Into<String>) {
        let msg = message.into();
        if !msg.is_empty() && !self.commit_history.contains(&msg) {
            self.commit_history.insert(0, msg);
            if self.commit_history.len() > 50 {
                self.commit_history.pop();
            }
        }
    }

    pub fn toggle_amend(&mut self) {
        self.amend = !self.amend;
    }

    pub fn toggle_sign_off(&mut self) {
        self.sign_off = !self.sign_off;
    }

    pub fn is_valid(&self) -> bool {
        !self.message.trim().is_empty() && self.has_staged_changes
    }

    pub fn first_line_length(&self) -> usize {
        self.message
            .lines()
            .next()
            .map(|l| l.chars().count())
            .unwrap_or(0)
    }

    pub fn first_line_over_limit(&self) -> bool {
        self.first_line_length() > self.max_line_length
    }

    pub fn format_message(&self) -> String {
        let mut result = self.message.clone();
        if self.sign_off {
            result.push_str("\n\nSigned-off-by: User <user@example.com>");
        }
        result
    }
}

#[derive(Debug, Clone)]
pub enum CommitMessage {
    UpdateMessage(String),
    Submit,
    Clear,
    ToggleAmend,
    ToggleSignOff,
    SelectFromHistory(usize),
    SetStagedChanges(bool),
}

pub struct CommitPanel {
    state: CommitState,
    theme: CortexTheme,
}

impl CommitPanel {
    pub fn new(state: CommitState) -> Self {
        Self {
            state,
            theme: CortexTheme::default(),
        }
    }

    pub fn with_theme(mut self, theme: CortexTheme) -> Self {
        self.theme = theme;
        self
    }

    pub fn state(&self) -> &CommitState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut CommitState {
        &mut self.state
    }

    pub fn update(&mut self, message: CommitMessage) -> Option<String> {
        match message {
            CommitMessage::UpdateMessage(msg) => {
                self.state.set_message(msg);
                None
            }
            CommitMessage::Submit => {
                if self.state.is_valid() {
                    let commit_msg = self.state.format_message();
                    self.state.add_to_history(commit_msg.clone());
                    self.state.clear_message();
                    Some(commit_msg)
                } else {
                    None
                }
            }
            CommitMessage::Clear => {
                self.state.clear_message();
                None
            }
            CommitMessage::ToggleAmend => {
                self.state.toggle_amend();
                None
            }
            CommitMessage::ToggleSignOff => {
                self.state.toggle_sign_off();
                None
            }
            CommitMessage::SelectFromHistory(idx) => {
                if let Some(msg) = self.state.commit_history.get(idx) {
                    self.state.set_message(msg.clone());
                }
                None
            }
            CommitMessage::SetStagedChanges(has_staged) => {
                self.state.has_staged_changes = has_staged;
                None
            }
        }
    }

    pub fn view(&self) -> Element<'_, CommitMessage> {
        let colors = ThemeColors::from_theme(self.theme);

        let message_input = text_input("Commit message...", &self.state.message)
            .on_input(CommitMessage::UpdateMessage)
            .on_submit(CommitMessage::Submit)
            .padding([8, 12])
            .width(Length::Fill);

        let first_line_len = self.state.first_line_length();
        let char_count_text = text(format!("{}/{}", first_line_len, self.state.max_line_length))
            .size(11)
            .color(if self.state.first_line_over_limit() {
                colors.warning
            } else {
                colors.text_muted
            });

        let commit_button =
            button(text(if self.state.amend { "Amend" } else { "Commit" }).size(13))
                .on_press_maybe(if self.state.is_valid() {
                    Some(CommitMessage::Submit)
                } else {
                    None
                })
                .padding([8, 16]);

        let clear_button = button(text("Clear").size(12))
            .on_press(CommitMessage::Clear)
            .padding([6, 12]);

        let amend_text = text(if self.state.amend {
            "[x] Amend"
        } else {
            "[ ] Amend"
        })
        .size(12)
        .color(colors.text_muted);
        let amend_button = button(amend_text)
            .on_press(CommitMessage::ToggleAmend)
            .padding([4, 8]);

        let sign_off_text = text(if self.state.sign_off {
            "[x] Sign-off"
        } else {
            "[ ] Sign-off"
        })
        .size(12)
        .color(colors.text_muted);
        let sign_off_button = button(sign_off_text)
            .on_press(CommitMessage::ToggleSignOff)
            .padding([4, 8]);

        let options_row = row![amend_button, sign_off_button]
            .spacing(16)
            .align_y(iced::Alignment::Center);

        let actions_row = row![
            clear_button,
            container(char_count_text).padding([0, 8]),
            commit_button,
        ]
        .spacing(8)
        .align_y(iced::Alignment::Center);

        let header_row = row![message_input]
            .spacing(8)
            .align_y(iced::Alignment::Center);

        let main_content = column![header_row, options_row, actions_row]
            .spacing(12)
            .padding([8, 0]);

        let full_content = column![main_content].spacing(16).padding(12);

        container(scrollable(full_content))
            .padding(0)
            .width(Length::Fill)
            .style(move |_theme: &Theme| container::Style {
                background: Some(iced::Background::Color(colors.elevated)),
                border: iced::Border {
                    radius: 4.0.into(),
                    width: 1.0,
                    color: colors.border,
                },
                ..Default::default()
            })
            .into()
    }
}

impl Default for CommitPanel {
    fn default() -> Self {
        Self::new(CommitState::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_commit_state_default() {
        let state = CommitState::default();
        assert!(state.message.is_empty());
        assert!(!state.amend);
        assert!(!state.sign_off);
    }

    #[test]
    fn test_commit_state_set_message() {
        let mut state = CommitState::new();
        state.set_message("test commit");
        assert_eq!(state.message, "test commit");
    }

    #[test]
    fn test_commit_state_clear() {
        let mut state = CommitState::new();
        state.set_message("test");
        state.clear_message();
        assert!(state.message.is_empty());
    }

    #[test]
    fn test_commit_state_toggle_options() {
        let mut state = CommitState::new();
        state.toggle_amend();
        assert!(state.amend);
        state.toggle_sign_off();
        assert!(state.sign_off);
    }

    #[test]
    fn test_commit_state_is_valid() {
        let mut state = CommitState::new();
        assert!(!state.is_valid());

        state.set_message("test");
        assert!(!state.is_valid());

        state.has_staged_changes = true;
        assert!(state.is_valid());
    }

    #[test]
    fn test_commit_state_first_line_length() {
        let mut state = CommitState::new();
        state.set_message("Hello\nWorld");
        assert_eq!(state.first_line_length(), 5);
    }

    #[test]
    fn test_commit_state_history() {
        let mut state = CommitState::new();
        state.add_to_history("first commit");
        state.add_to_history("second commit");
        assert_eq!(state.commit_history.len(), 2);
    }

    #[test]
    fn test_commit_panel_creation() {
        let panel = CommitPanel::new(CommitState::new());
        assert!(panel.state().message.is_empty());
    }

    #[test]
    fn test_commit_panel_update_message() {
        let mut panel = CommitPanel::new(CommitState::new());
        panel.update(CommitMessage::UpdateMessage("test".to_string()));
        assert_eq!(panel.state().message, "test");
    }

    #[test]
    fn test_commit_panel_submit_invalid() {
        let mut panel = CommitPanel::new(CommitState::new());
        let result = panel.update(CommitMessage::Submit);
        assert!(result.is_none());
    }

    #[test]
    fn test_commit_panel_submit_valid() {
        let mut panel = CommitPanel::new(CommitState::new());
        panel.state_mut().set_message("test");
        panel.state_mut().has_staged_changes = true;
        let result = panel.update(CommitMessage::Submit);
        assert!(result.is_some());
        assert!(panel.state().message.is_empty());
    }

    #[test]
    fn test_commit_panel_update_toggle_amend() {
        let mut panel = CommitPanel::new(CommitState::new());
        panel.update(CommitMessage::ToggleAmend);
        assert!(panel.state().amend);
    }

    #[test]
    fn test_commit_panel_view() {
        let panel = CommitPanel::new(CommitState::new());
        let _view = panel.view();
    }
}
