use crate::theme::tokens::{
    EMPTY_STATE_ICON_SIZE, FONT_SIZE_BODY, SPACE_12, SPACE_24, TEXT_SECONDARY,
};
use iced::widget::{column, container, text};
use iced::{Alignment, Color, Element, Length};

pub struct EmptyState {
    message: String,
}

#[derive(Debug, Clone)]
pub enum EmptyStateMessage {}

impl EmptyState {
    pub fn new() -> Self {
        Self {
            message: "No changes detected".to_string(),
        }
    }

    pub fn with_message(mut self, message: impl Into<String>) -> Self {
        self.message = message.into();
        self
    }

    pub fn update(&mut self, _message: EmptyStateMessage) {}

    pub fn view(&self) -> Element<'_, EmptyStateMessage> {
        let icon_text_color =
            Color::parse(TEXT_SECONDARY).unwrap_or_else(|| Color::from_rgb8(0x8C, 0x8D, 0x8F));

        let icon = text("󰊢")
            .size(EMPTY_STATE_ICON_SIZE as f32)
            .color(icon_text_color)
            .font(iced::Font::with_name("codicon"));

        let message_text = text(&self.message)
            .size(FONT_SIZE_BODY)
            .color(icon_text_color);

        let content = column![icon, message_text]
            .spacing(SPACE_12)
            .align_x(Alignment::Center);

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .padding(SPACE_24)
            .into()
    }
}

impl Default for EmptyState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_state_creation() {
        let state = EmptyState::new();
        assert_eq!(state.message, "No changes detected");
    }

    #[test]
    fn empty_state_custom_message() {
        let state = EmptyState::new().with_message("No files changed");
        assert_eq!(state.message, "No files changed");
    }

    #[test]
    fn empty_state_view_renders() {
        let state = EmptyState::new();
        let _view: Element<'_, EmptyStateMessage> = state.view();
    }

    #[test]
    fn empty_state_icon_size_matches_figma() {
        assert_eq!(EMPTY_STATE_ICON_SIZE, 64);
    }
}
