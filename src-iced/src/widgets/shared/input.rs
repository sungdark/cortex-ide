//! Styled text input component.
//!
//! Provides text input with consistent styling using design tokens.

use crate::fonts::FONT_FIGTREE;
use crate::theme::tokens::{
    parse_color, ACCENT_FOCUS, BG_SURFACE, BORDER_DEFAULT, SELECTION_BG, TEXT_PLACEHOLDER,
    TEXT_PRIMARY,
};
use iced::widget::text_input::{self, Style};
use iced::{Element, Theme};

/// Styled text input style that changes border on focus.
pub fn styled_input_style(is_focused: bool) -> Style {
    let border_color = if is_focused {
        parse_color(ACCENT_FOCUS)
    } else {
        parse_color(BORDER_DEFAULT)
    };

    Style {
        background: iced::Background::Color(parse_color(BG_SURFACE)),
        border: iced::Border {
            radius: 12.0.into(),
            width: 1.0,
            color: border_color,
        },
        icon: parse_color(TEXT_PLACEHOLDER),
        placeholder: parse_color(TEXT_PLACEHOLDER),
        value: parse_color(TEXT_PRIMARY),
        selection: parse_color(SELECTION_BG),
    }
}

/// Styled text input builder.
///
/// # Arguments
/// * `placeholder` - Placeholder text when empty
/// * `value` - Current input value
/// * `is_focused` - Whether input is currently focused
/// * `on_input` - Callback for input changes
/// * `on_submit` - Callback for submit (Enter key)
pub fn styled_text_input<'a, Message: Clone + 'a>(
    placeholder: &'a str,
    value: &'a str,
    is_focused: bool,
    on_input: impl Fn(String) -> Message + 'a,
    on_submit: Message,
) -> Element<'a, Message> {
    text_input::TextInput::new(placeholder, value)
        .font(FONT_FIGTREE)
        .size(14.0)
        .on_input(on_input)
        .on_submit(on_submit)
        .style(move |_theme: &Theme, _status: text_input::Status| styled_input_style(is_focused))
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_styled_input_style_unfocused() {
        let style = styled_input_style(false);

        let expected_border = parse_color(BORDER_DEFAULT);
        assert_eq!(style.border.color, expected_border);
        assert_eq!(style.border.radius, 12.0.into());
        assert_eq!(style.border.width, 1.0);
    }

    #[test]
    fn test_styled_input_style_focused() {
        let style = styled_input_style(true);

        let expected_border = parse_color(ACCENT_FOCUS);
        assert_eq!(style.border.color, expected_border);
    }

    #[test]
    fn test_styled_input_style_colors() {
        let style = styled_input_style(false);

        assert_eq!(style.icon, parse_color(TEXT_PLACEHOLDER));
        assert_eq!(style.placeholder, parse_color(TEXT_PLACEHOLDER));
        assert_eq!(style.value, parse_color(TEXT_PRIMARY));
        assert_eq!(style.selection, parse_color(SELECTION_BG));

        if let iced::Background::Color(bg) = style.background {
            assert_eq!(bg, parse_color(BG_SURFACE));
        } else {
            panic!("Expected solid color background");
        }
    }

    #[test]
    fn test_parse_color_returns_valid_color() {
        let colors = [
            ACCENT_FOCUS,
            BG_SURFACE,
            BORDER_DEFAULT,
            SELECTION_BG,
            TEXT_PLACEHOLDER,
            TEXT_PRIMARY,
        ];

        for hex in colors {
            let color = parse_color(hex);
            assert!(
                color.r >= 0.0 && color.r <= 1.0,
                "Red channel out of range for {}",
                hex
            );
            assert!(
                color.g >= 0.0 && color.g <= 1.0,
                "Green channel out of range for {}",
                hex
            );
            assert!(
                color.b >= 0.0 && color.b <= 1.0,
                "Blue channel out of range for {}",
                hex
            );
        }
    }
}
