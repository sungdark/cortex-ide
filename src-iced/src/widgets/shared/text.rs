//! Text style helpers for consistent text coloring.
//!
//! Provides style closures that return `text::Style`
//! using design tokens from Figma specs.

use crate::theme::tokens::{
    parse_color, TEXT_PLACEHOLDER, TEXT_PRIMARY, TEXT_SECONDARY, TEXT_TERTIARY,
};
use iced::widget::text;

/// Primary text style for active/important text
/// - Color: #FCFCFC (TEXT_PRIMARY)
pub fn primary_text_style() -> text::Style {
    text::Style {
        color: Some(parse_color(TEXT_PRIMARY)),
    }
}

/// Secondary text style for muted text
/// - Color: #8C8D8F (TEXT_SECONDARY)
pub fn secondary_text_style() -> text::Style {
    text::Style {
        color: Some(parse_color(TEXT_SECONDARY)),
    }
}

/// Tertiary text style for very muted text
/// - Color: #AFAFB1 (TEXT_TERTIARY)
pub fn tertiary_text_style() -> text::Style {
    text::Style {
        color: Some(parse_color(TEXT_TERTIARY)),
    }
}

/// Placeholder text style for input placeholders
/// - Color: #6C6C6E (TEXT_PLACEHOLDER)
pub fn placeholder_text_style() -> text::Style {
    text::Style {
        color: Some(parse_color(TEXT_PLACEHOLDER)),
    }
}

/// Conditional text style that changes on hover
/// - Hover: TEXT_PRIMARY, Default: TEXT_SECONDARY
pub fn hoverable_text_style(is_hovered: bool) -> text::Style {
    let color = if is_hovered {
        parse_color(TEXT_PRIMARY)
    } else {
        parse_color(TEXT_SECONDARY)
    };

    text::Style { color: Some(color) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::Color;

    #[test]
    fn primary_text_style_returns_correct_color() {
        let style = primary_text_style();
        let expected = parse_color(TEXT_PRIMARY);
        assert_eq!(style.color, Some(expected));
    }

    #[test]
    fn secondary_text_style_returns_correct_color() {
        let style = secondary_text_style();
        let expected = parse_color(TEXT_SECONDARY);
        assert_eq!(style.color, Some(expected));
    }

    #[test]
    fn tertiary_text_style_returns_correct_color() {
        let style = tertiary_text_style();
        let expected = parse_color(TEXT_TERTIARY);
        assert_eq!(style.color, Some(expected));
    }

    #[test]
    fn placeholder_text_style_returns_correct_color() {
        let style = placeholder_text_style();
        let expected = parse_color(TEXT_PLACEHOLDER);
        assert_eq!(style.color, Some(expected));
    }

    #[test]
    fn hoverable_text_style_returns_primary_when_hovered() {
        let style = hoverable_text_style(true);
        let expected = parse_color(TEXT_PRIMARY);
        assert_eq!(style.color, Some(expected));
    }

    #[test]
    fn hoverable_text_style_returns_secondary_when_not_hovered() {
        let style = hoverable_text_style(false);
        let expected = parse_color(TEXT_SECONDARY);
        assert_eq!(style.color, Some(expected));
    }

    #[test]
    fn all_styles_have_valid_colors() {
        // Verify all styles produce valid colors (not white/fallback)
        let primary = primary_text_style().color.unwrap();
        let secondary = secondary_text_style().color.unwrap();
        let tertiary = tertiary_text_style().color.unwrap();
        let placeholder = placeholder_text_style().color.unwrap();

        // PRIMARY should be bright white-ish (~252, 252, 252)
        assert!(primary.r > 0.95, "PRIMARY red channel should be > 0.95");
        assert!(primary.g > 0.95, "PRIMARY green channel should be > 0.95");
        assert!(primary.b > 0.95, "PRIMARY blue channel should be > 0.95");

        // SECONDARY should be mid-gray
        assert!(
            secondary.r > 0.5 && secondary.r < 0.6,
            "SECONDARY should be mid-gray"
        );

        // TERTIARY should be lighter gray
        assert!(
            tertiary.r > secondary.r,
            "TERTIARY should be lighter than SECONDARY"
        );

        // PLACEHOLDER should be darkest gray
        assert!(
            placeholder.r < secondary.r,
            "PLACEHOLDER should be darker than SECONDARY"
        );
    }
}
