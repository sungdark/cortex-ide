//! Badge components for status indicators and labels.
//!
//! Provides pre-styled badge widgets using design tokens.

use crate::fonts::FONT_FIGTREE;
use crate::theme::tokens::{parse_color, ACCENT_YELLOW, PRO_TEXT_DARK, TAG_BG, TEXT_SECONDARY};
use iced::widget::container::Style;
use iced::widget::{container, text};
use iced::{Background, Border, Color, Element, Length};

/// Parse an rgba color string to an Iced Color.
///
/// Accepts strings like "rgba(r,g,b,a)".
/// Falls back to transparent if parsing fails.
fn parse_rgba(rgba: &str) -> Color {
    let rgba = rgba.strip_prefix("rgba(").and_then(|s| s.strip_suffix(")"));
    if let Some(values) = rgba {
        let parts: Vec<&str> = values.split(',').collect();
        if parts.len() == 4 {
            let r = parts[0].parse::<u8>().unwrap_or(0);
            let g = parts[1].parse::<u8>().unwrap_or(0);
            let b = parts[2].parse::<u8>().unwrap_or(0);
            let a = parts[3].parse::<f32>().unwrap_or(1.0);
            return Color::from_rgba8(r, g, b, a);
        }
    }
    Color::TRANSPARENT
}

/// Pill-shaped badge (like PRO badge)
/// - Background: ACCENT_YELLOW (#F7E62D)
/// - Text: PRO_TEXT_DARK (#1B1B1C)
/// - Radius: 999 (pill shape)
pub fn pill_badge<'a, Message: Clone + 'a>(label: &'a str) -> Element<'a, Message> {
    container(
        text(label)
            .font(FONT_FIGTREE)
            .size(10.0)
            .color(parse_color(PRO_TEXT_DARK)),
    )
    .padding(iced::Padding::new(0.0).left(6.0).right(6.0))
    .style(|_theme| Style {
        background: Some(Background::Color(parse_color(ACCENT_YELLOW))),
        border: Border {
            radius: 999.0.into(),
            width: 0.0,
            color: Color::TRANSPARENT,
        },
        ..Default::default()
    })
    .into()
}

/// Tag badge for labels/categories
/// - Background: TAG_BG (rgba)
/// - Text: TEXT_SECONDARY
/// - Radius: 4px
pub fn tag_badge<'a, Message: Clone + 'a>(label: &'a str) -> Element<'a, Message> {
    container(
        text(label)
            .font(FONT_FIGTREE)
            .size(11.0)
            .color(parse_color(TEXT_SECONDARY)),
    )
    .padding(iced::Padding::new(2.0).left(6.0).right(6.0))
    .style(|_theme| Style {
        background: Some(Background::Color(parse_rgba(TAG_BG))),
        border: Border {
            radius: 4.0.into(),
            width: 0.0,
            color: Color::TRANSPARENT,
        },
        ..Default::default()
    })
    .into()
}

/// Status indicator badge
/// - Custom background color
/// - Small size (8x8px)
/// - Optional pulse animation
pub fn status_badge<Message: Clone + 'static>(color: Color) -> Element<'static, Message> {
    container(text(""))
        .width(Length::Fixed(8.0))
        .height(Length::Fixed(8.0))
        .style(move |_theme| Style {
            background: Some(Background::Color(color)),
            border: Border {
                radius: 999.0.into(),
                width: 0.0,
                color: Color::TRANSPARENT,
            },
            ..Default::default()
        })
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_rgba_valid() {
        let color = parse_rgba("rgba(255,128,64,0.5)");
        assert_eq!(color.r, 1.0);
        assert_eq!(color.g, 128.0 / 255.0);
        assert_eq!(color.b, 64.0 / 255.0);
        assert!((color.a - 0.5).abs() < 0.001);
    }

    #[test]
    fn test_parse_rgba_invalid() {
        let color = parse_rgba("invalid");
        assert_eq!(color, Color::TRANSPARENT);
    }

    #[test]
    fn test_parse_rgba_tag_bg() {
        let color = parse_rgba(TAG_BG);
        assert!((color.a - 0.08).abs() < 0.001);
    }

    #[test]
    fn test_pill_badge_creates_element() {
        let _element: Element<'_, ()> = pill_badge("PRO");
    }

    #[test]
    fn test_tag_badge_creates_element() {
        let _element: Element<'_, ()> = tag_badge("v1.0");
    }

    #[test]
    fn test_status_badge_creates_element() {
        let green = Color::from_rgb(0.0, 1.0, 0.0);
        let _element: Element<'static, ()> = status_badge(green);
    }
}
