//! Config button widget - Settings access for header.

use crate::fonts::FONT_FIGTREE;
use crate::theme::tokens::{
    parse_color, FONT_SIZE_BODY_COMPACT, ICON_ACTION, INNER_ICON_SIZE, RADIUS_8, SPACE_4, SPACE_8,
};
use iced::widget::{button, row, text};
use iced::{Background, Border, Color, Element, Theme};

pub struct ConfigButton;

impl Default for ConfigButton {
    fn default() -> Self {
        Self::new()
    }
}

impl ConfigButton {
    pub fn new() -> Self {
        Self
    }

    pub fn view<Message: Clone + 'static>(&self, on_press: Message) -> Element<'_, Message> {
        let icon = text("⚙")
            .size(INNER_ICON_SIZE)
            .style(|_theme: &Theme| text::Style {
                color: Some(parse_color(ICON_ACTION)),
            });

        let label = text("Config")
            .font(FONT_FIGTREE)
            .size(FONT_SIZE_BODY_COMPACT)
            .style(|_theme: &Theme| text::Style {
                color: Some(parse_color(ICON_ACTION)),
            });

        button(row![icon, label].spacing(SPACE_4))
            .padding(SPACE_8)
            .style(|_theme: &Theme, status: button::Status| {
                let is_hovered = matches!(status, button::Status::Hovered);

                button::Style {
                    background: if is_hovered {
                        Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.05)))
                    } else {
                        None
                    },
                    text_color: parse_color(ICON_ACTION),
                    border: Border {
                        radius: RADIUS_8.into(),
                        width: 0.0,
                        color: Color::TRANSPARENT,
                    },
                    ..Default::default()
                }
            })
            .on_press(on_press)
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn view_produces_element() {
        let btn = ConfigButton::new();
        let _view: Element<'_, ()> = btn.view(());
    }
}
