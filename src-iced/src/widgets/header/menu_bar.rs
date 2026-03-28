//! Menu bar widget - Top-level menu items for header.

use crate::fonts::FONT_FIGTREE;
use crate::theme::tokens::{
    parse_color, FONT_SIZE_BODY_COMPACT, RADIUS_8, SPACE_4, SPACE_8, TEXT_PRIMARY, TEXT_SECONDARY,
};
use iced::widget::{button, row, text};
use iced::{Background, Border, Color, Element, Length, Theme};

const MENU_ITEM_HEIGHT: f32 = 32.0;

const MENU_ITEMS: &[&str] = &[
    "File",
    "Edit",
    "Selection",
    "View",
    "Go",
    "Terminal",
    "Run",
    "Git",
    "Developer",
    "Help",
];

pub struct MenuBar;

impl Default for MenuBar {
    fn default() -> Self {
        Self::new()
    }
}

impl MenuBar {
    pub fn new() -> Self {
        Self
    }

    pub fn view<Message: Clone + 'static>(&self) -> Element<'_, Message> {
        let items: Vec<Element<'_, Message>> = MENU_ITEMS
            .iter()
            .map(|label| Self::menu_item(label))
            .collect();

        row(items)
            .spacing(SPACE_4)
            .align_y(iced::Alignment::Center)
            .into()
    }

    fn menu_item<Message: Clone + 'static>(label: &str) -> Element<'_, Message> {
        button(
            text(label)
                .font(FONT_FIGTREE)
                .size(FONT_SIZE_BODY_COMPACT)
                .style(|_theme: &Theme| text::Style {
                    color: Some(parse_color(TEXT_SECONDARY)),
                }),
        )
        .padding(SPACE_8)
        .height(Length::Fixed(MENU_ITEM_HEIGHT))
        .style(|_theme: &Theme, status: button::Status| {
            let is_hovered = matches!(status, button::Status::Hovered);

            button::Style {
                background: if is_hovered {
                    Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.05)))
                } else {
                    None
                },
                text_color: if is_hovered {
                    parse_color(TEXT_PRIMARY)
                } else {
                    parse_color(TEXT_SECONDARY)
                },
                border: Border {
                    radius: RADIUS_8.into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..Default::default()
            }
        })
        .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_bar_has_all_ten_items() {
        assert_eq!(MENU_ITEMS.len(), 10);
    }

    #[test]
    fn menu_items_in_correct_order() {
        assert_eq!(MENU_ITEMS[0], "File");
        assert_eq!(MENU_ITEMS[9], "Help");
    }

    #[test]
    fn view_produces_element() {
        let menu_bar = MenuBar::new();
        let _view: Element<'_, ()> = menu_bar.view();
    }
}
