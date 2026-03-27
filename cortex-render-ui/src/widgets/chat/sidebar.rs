use iced::widget::{column, container, scrollable, text};
use iced::{Element, Length};

use crate::theme::tokens::{
    BG_SURFACE, BORDER_DEFAULT, FONT_SIZE_BODY, FONT_SIZE_CAPTION, RADIUS_16, SPACE_12, SPACE_16,
    TEXT_SECONDARY, VIBE_SIDEBAR_HEIGHT, VIBE_SIDEBAR_WIDTH,
};

#[derive(Debug, Clone)]
pub enum SidebarMessage {
    SelectConversation(usize),
}

pub struct VibeSidebar {
    conversations: Vec<ConversationItem>,
}

impl VibeSidebar {
    pub fn new() -> Self {
        Self {
            conversations: vec![
                ConversationItem::new("Analysis of authentication..."),
                ConversationItem::new("Fix the login bug"),
                ConversationItem::new("Add dark mode support"),
            ],
        }
    }

    pub fn width() -> u16 {
        VIBE_SIDEBAR_WIDTH
    }

    pub fn height() -> u16 {
        VIBE_SIDEBAR_HEIGHT
    }

    pub fn view(&self) -> Element<'_, SidebarMessage> {
        let header = container(
            text("Conversations")
                .size(FONT_SIZE_CAPTION)
                .color(crate::theme::tokens::parse_color(TEXT_SECONDARY)),
        )
        .padding(SPACE_12);

        let items: Element<'_, SidebarMessage> = if self.conversations.is_empty() {
            text("No conversations yet...").size(FONT_SIZE_BODY).into()
        } else {
            scrollable(
                column(self.conversations.iter().enumerate().map(|(i, conv)| {
                    conv.view()
                        .map(move |_| SidebarMessage::SelectConversation(i))
                }))
                .spacing(SPACE_12),
            )
            .into()
        };

        let content = column![header, items].spacing(SPACE_16);

        container(content)
            .padding(SPACE_16)
            .width(Length::Fixed(VIBE_SIDEBAR_WIDTH as f32))
            .height(Length::Fixed(VIBE_SIDEBAR_HEIGHT as f32))
            .style(|_theme| container::Style {
                background: Some(iced::Background::Color(crate::theme::tokens::parse_color(
                    BG_SURFACE,
                ))),
                border: iced::Border {
                    radius: RADIUS_16.into(),
                    width: 1.0,
                    color: crate::theme::tokens::parse_color(BORDER_DEFAULT),
                },
                ..Default::default()
            })
            .into()
    }
}

impl Default for VibeSidebar {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub struct ConversationItem {
    title: String,
    selected: bool,
}

impl ConversationItem {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            selected: false,
        }
    }

    pub fn view(&self) -> Element<'_, ()> {
        container(text(&self.title).size(FONT_SIZE_BODY))
            .padding(SPACE_12)
            .width(Length::Fill)
            .style(|_theme| container::Style {
                background: Some(iced::Background::Color(if self.selected {
                    crate::theme::tokens::parse_color(BG_SURFACE)
                } else {
                    iced::Color::TRANSPARENT
                })),
                border: iced::Border {
                    radius: RADIUS_16.into(),
                    width: 0.0,
                    color: iced::Color::TRANSPARENT,
                },
                ..Default::default()
            })
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vibe_sidebar_new() {
        let sidebar = VibeSidebar::new();
        assert!(!sidebar.conversations.is_empty());
    }

    #[test]
    fn test_vibe_sidebar_width_matches_figma() {
        assert_eq!(
            VibeSidebar::width(),
            326,
            "Vibe sidebar width must be 326px"
        );
    }

    #[test]
    fn test_vibe_sidebar_height_matches_figma() {
        assert_eq!(
            VibeSidebar::height(),
            831,
            "Vibe sidebar height must be 831px"
        );
    }

    #[test]
    fn test_conversation_item_new() {
        let item = ConversationItem::new("Test Conversation");
        assert_eq!(item.title, "Test Conversation");
        assert!(!item.selected);
    }

    #[test]
    fn test_vibe_sidebar_view() {
        let sidebar = VibeSidebar::new();
        let _view = sidebar.view();
    }

    #[test]
    fn test_conversation_item_view() {
        let item = ConversationItem::new("Test");
        let _view = item.view();
    }
}
