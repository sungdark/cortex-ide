//! DR Badge widget - Purple decorative badge for header.

use crate::theme::tokens::{parse_color, DR_BADGE_BG, DR_BADGE_SIZE, DR_BADGE_TEXT, RADIUS_4};
use iced::widget::{container, text};
use iced::{Background, Border, Element, Length, Theme};

pub struct DRBadge;

impl Default for DRBadge {
    fn default() -> Self {
        Self::new()
    }
}

impl DRBadge {
    pub fn new() -> Self {
        Self
    }

    pub fn view<Message: Clone + 'static>(&self) -> Element<'_, Message> {
        let badge_text = text("DR").size(10.0).style(|_theme: &Theme| text::Style {
            color: Some(parse_color(DR_BADGE_TEXT)),
        });

        container(badge_text)
            .width(Length::Fixed(DR_BADGE_SIZE))
            .height(Length::Fixed(DR_BADGE_SIZE))
            .style(|_theme: &Theme| container::Style {
                background: Some(Background::Color(parse_color(DR_BADGE_BG))),
                border: Border {
                    radius: RADIUS_4.into(),
                    width: 0.0,
                    color: iced::Color::TRANSPARENT,
                },
                ..Default::default()
            })
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Center)
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn badge_size_is_16px() {
        assert_eq!(DR_BADGE_SIZE, 16.0);
    }

    #[test]
    fn badge_bg_is_purple() {
        assert_eq!(DR_BADGE_BG, "#AE22FF");
    }

    #[test]
    fn view_produces_element() {
        let badge = DRBadge::new();
        let _view: Element<'_, ()> = badge.view();
    }
}
