use iced::widget::{button, column, container, mouse_area, row, text};
use iced::{Element, Length};

use crate::theme::tokens::{
    ACCENT_BLUE, BG_ELEVATED, BG_PRIMARY, BORDER_DEFAULT, FONT_SIZE_BODY, FONT_SIZE_HEADING,
    MODAL_ACTION_HEIGHT, MODAL_ACTION_SPACING, MODAL_BACKDROP_COLOR, MODAL_DEFAULT_WIDTH,
    MODAL_DESTRUCTIVE_COLOR, MODAL_PADDING, MODAL_TITLE_HEIGHT, RADIUS_12, SPACE_12, TEXT_PRIMARY,
};

#[derive(Debug, Clone)]
pub enum ModalMessage {
    Close,
    Action(usize),
    BackdropClicked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionStyle {
    Primary,
    Secondary,
    Destructive,
}

#[derive(Debug, Clone)]
pub struct ModalAction {
    pub label: String,
    pub style: ActionStyle,
}

impl ModalAction {
    pub fn new(label: impl Into<String>, style: ActionStyle) -> Self {
        Self {
            label: label.into(),
            style,
        }
    }

    pub fn primary(label: impl Into<String>) -> Self {
        Self::new(label, ActionStyle::Primary)
    }

    pub fn secondary(label: impl Into<String>) -> Self {
        Self::new(label, ActionStyle::Secondary)
    }

    pub fn destructive(label: impl Into<String>) -> Self {
        Self::new(label, ActionStyle::Destructive)
    }
}

pub struct Modal {
    title: String,
    width: u16,
    is_dismissible: bool,
    actions: Vec<ModalAction>,
}

impl Modal {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            width: MODAL_DEFAULT_WIDTH,
            is_dismissible: true,
            actions: Vec::new(),
        }
    }

    pub fn width(mut self, width: u16) -> Self {
        self.width = width;
        self
    }

    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.is_dismissible = dismissible;
        self
    }

    pub fn actions(mut self, actions: Vec<ModalAction>) -> Self {
        self.actions = actions;
        self
    }

    pub fn add_action(mut self, action: ModalAction) -> Self {
        self.actions.push(action);
        self
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn is_dismissible(&self) -> bool {
        self.is_dismissible
    }

    fn action_button_style(&self, style: ActionStyle) -> button::Style {
        let (bg_color, text_color) = match style {
            ActionStyle::Primary => (ACCENT_BLUE, TEXT_PRIMARY),
            ActionStyle::Secondary => (BG_ELEVATED, TEXT_PRIMARY),
            ActionStyle::Destructive => (MODAL_DESTRUCTIVE_COLOR, TEXT_PRIMARY),
        };

        button::Style {
            background: Some(iced::Background::Color(
                iced::Color::parse(bg_color)
                    .unwrap_or_else(|| iced::Color::from_rgb8(0x25, 0x26, 0x28)),
            )),
            text_color: iced::Color::parse(text_color)
                .unwrap_or_else(|| iced::Color::from_rgb8(0xFC, 0xFC, 0xFC)),
            border: iced::Border {
                radius: RADIUS_12.into(),
                width: 0.0,
                color: iced::Color::TRANSPARENT,
            },
            ..Default::default()
        }
    }

    pub fn view<T: Clone + 'static>(&self) -> Element<'_, ModalMessage> {
        let title_text = text(&self.title).size(FONT_SIZE_HEADING).color(
            iced::Color::parse(TEXT_PRIMARY)
                .unwrap_or_else(|| iced::Color::from_rgb8(0xFC, 0xFC, 0xFC)),
        );

        let title_section = container(title_text).height(Length::Fixed(MODAL_TITLE_HEIGHT as f32));

        let content_area = container(text("")).padding(SPACE_12);

        let actions_row = if self.actions.is_empty() {
            row![]
        } else {
            let action_buttons: Vec<Element<'_, ModalMessage>> = self
                .actions
                .iter()
                .enumerate()
                .map(|(idx, action)| {
                    let btn = button(
                        container(text(&action.label).size(FONT_SIZE_BODY))
                            .width(Length::Fill)
                            .height(Length::Fill)
                            .align_x(iced::alignment::Horizontal::Center)
                            .align_y(iced::alignment::Vertical::Center),
                    )
                    .on_press(ModalMessage::Action(idx))
                    .padding(0)
                    .style(move |_theme, _status| self.action_button_style(action.style));

                    container(btn)
                        .height(Length::Fixed(MODAL_ACTION_HEIGHT as f32))
                        .width(Length::Fill)
                        .into()
                })
                .collect();

            row(action_buttons)
                .spacing(MODAL_ACTION_SPACING)
                .width(Length::Fill)
        };

        let modal_content = column![title_section, content_area, actions_row]
            .spacing(SPACE_12)
            .width(Length::Fill);

        let modal_container = container(modal_content)
            .padding(MODAL_PADDING)
            .width(Length::Fixed(self.width as f32))
            .height(Length::Shrink)
            .style(|_theme| container::Style {
                background: Some(iced::Background::Color(
                    iced::Color::parse(BG_PRIMARY)
                        .unwrap_or_else(|| iced::Color::from_rgb8(0x14, 0x14, 0x15)),
                )),
                border: iced::Border {
                    radius: RADIUS_12.into(),
                    width: 1.0,
                    color: iced::Color::parse(BORDER_DEFAULT)
                        .unwrap_or_else(|| iced::Color::from_rgb8(0x2E, 0x2F, 0x31)),
                },
                ..Default::default()
            });

        let centered_modal = container(modal_container)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Center)
            .style(|_theme| container::Style {
                background: Some(iced::Background::Color(
                    iced::Color::parse(MODAL_BACKDROP_COLOR)
                        .unwrap_or_else(|| iced::Color::from_rgba8(0, 0, 0, 0.5)),
                )),
                ..Default::default()
            });

        if self.is_dismissible {
            mouse_area(centered_modal)
                .on_press(ModalMessage::BackdropClicked)
                .into()
        } else {
            centered_modal.into()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_modal_new() {
        let modal = Modal::new("Test Modal");
        assert_eq!(modal.title(), "Test Modal");
        assert!(modal.is_dismissible());
        assert_eq!(modal.width, MODAL_DEFAULT_WIDTH);
    }

    #[test]
    fn test_modal_width() {
        let modal = Modal::new("Test").width(500);
        assert_eq!(modal.width, 500);
    }

    #[test]
    fn test_modal_not_dismissible() {
        let modal = Modal::new("Test").dismissible(false);
        assert!(!modal.is_dismissible());
    }

    #[test]
    fn test_modal_actions() {
        let modal = Modal::new("Confirm")
            .add_action(ModalAction::primary("OK"))
            .add_action(ModalAction::secondary("Cancel"));
        assert_eq!(modal.actions.len(), 2);
    }

    #[test]
    fn test_modal_action_primary() {
        let action = ModalAction::primary("Save");
        assert_eq!(action.label, "Save");
        assert_eq!(action.style, ActionStyle::Primary);
    }

    #[test]
    fn test_modal_action_destructive() {
        let action = ModalAction::destructive("Delete");
        assert_eq!(action.label, "Delete");
        assert_eq!(action.style, ActionStyle::Destructive);
    }

    #[test]
    fn test_modal_action_styles_differ() {
        let primary = ModalAction::primary("OK");
        let secondary = ModalAction::secondary("Cancel");
        let destructive = ModalAction::destructive("Delete");

        assert_ne!(primary.style, secondary.style);
        assert_ne!(primary.style, destructive.style);
        assert_ne!(secondary.style, destructive.style);
    }

    #[test]
    fn test_modal_tokens_defined() {
        assert_eq!(MODAL_DEFAULT_WIDTH, 400);
        assert_eq!(MODAL_PADDING, 24);
        assert_eq!(MODAL_TITLE_HEIGHT, 24);
        assert_eq!(MODAL_ACTION_HEIGHT, 40);
        assert_eq!(MODAL_ACTION_SPACING, 12);
        assert!(MODAL_BACKDROP_COLOR.starts_with("rgba"));
        assert!(MODAL_DESTRUCTIVE_COLOR.starts_with('#'));
    }

    #[test]
    fn test_modal_backdrop_color_format() {
        assert!(
            MODAL_BACKDROP_COLOR.contains("0,0,0"),
            "Backdrop must be black"
        );
        assert!(
            MODAL_BACKDROP_COLOR.contains("0.5"),
            "Backdrop alpha must be 0.5"
        );
    }

    #[test]
    fn test_modal_view_with_no_actions() {
        let modal = Modal::new("Simple");
        let _view = modal.view::<()>();
    }

    #[test]
    fn test_modal_view_with_actions() {
        let modal = Modal::new("Confirm Action")
            .add_action(ModalAction::primary("Confirm"))
            .add_action(ModalAction::secondary("Cancel"));
        let _view = modal.view::<()>();
    }

    #[test]
    fn test_modal_view_destructive_action() {
        let modal = Modal::new("Delete Item?")
            .add_action(ModalAction::destructive("Delete"))
            .add_action(ModalAction::secondary("Cancel"));
        let _view = modal.view::<()>();
    }

    #[test]
    fn test_modal_message_close() {
        let msg = ModalMessage::Close;
        assert!(matches!(msg, ModalMessage::Close));
    }

    #[test]
    fn test_modal_message_action() {
        let msg = ModalMessage::Action(0);
        assert!(matches!(msg, ModalMessage::Action(0)));
    }

    #[test]
    fn test_modal_message_backdrop_clicked() {
        let msg = ModalMessage::BackdropClicked;
        assert!(matches!(msg, ModalMessage::BackdropClicked));
    }

    #[test]
    fn test_modal_builder_pattern() {
        let modal = Modal::new("Custom")
            .width(600)
            .dismissible(false)
            .actions(vec![
                ModalAction::primary("Accept"),
                ModalAction::secondary("Decline"),
            ]);

        assert_eq!(modal.title(), "Custom");
        assert_eq!(modal.width, 600);
        assert!(!modal.is_dismissible());
        assert_eq!(modal.actions.len(), 2);
    }

    #[test]
    fn test_action_style_enum_variants() {
        assert_eq!(ActionStyle::Primary as u8, 0);
        assert_eq!(ActionStyle::Secondary as u8, 1);
        assert_eq!(ActionStyle::Destructive as u8, 2);
    }
}
