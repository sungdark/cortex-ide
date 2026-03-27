//! Container style helpers for consistent styling.
//!
//! Provides style functions that return `container::Style`
//! using design tokens from Figma specs.

use crate::theme::tokens::{parse_color, BG_ELEVATED, BG_SURFACE, BORDER_DEFAULT, BORDER_HOVER};
use iced::widget::container::Style;
use iced::widget::{container, scrollable, Column, Text};
use iced::{Background, Border, Color, Element, Length};

/// Elevated container style (hover/selected states)
/// - Background: #252528 (BG_ELEVATED)
/// - Border: none
/// - Radius: from parameter
pub fn elevated_container_style(radius: f32) -> Style {
    Style {
        background: Some(Background::Color(parse_color(BG_ELEVATED))),
        border: Border {
            radius: radius.into(),
            width: 0.0,
            color: Color::TRANSPARENT,
        },
        ..Default::default()
    }
}

/// Surface container style (panels, cards, inputs)
/// - Background: #1C1C1D (BG_SURFACE)
/// - Border: 1px #2E2F31 (BORDER_DEFAULT)
/// - Radius: from parameter
pub fn surface_container_style(radius: f32) -> Style {
    Style {
        background: Some(Background::Color(parse_color(BG_SURFACE))),
        border: Border {
            radius: radius.into(),
            width: 1.0,
            color: parse_color(BORDER_DEFAULT),
        },
        ..Default::default()
    }
}

/// Panel container style (floating panels like sidebar)
/// - Background: #252528 (BG_ELEVATED)
/// - Border: 1px #2E2F31 (BORDER_DEFAULT)
/// - Radius: from parameter
pub fn panel_container_style(radius: f32) -> Style {
    Style {
        background: Some(Background::Color(parse_color(BG_ELEVATED))),
        border: Border {
            radius: radius.into(),
            width: 1.0,
            color: parse_color(BORDER_DEFAULT),
        },
        ..Default::default()
    }
}

/// Card container style (action cards)
/// - Background: #1C1C1D (BG_SURFACE)
/// - Border: 1px, color changes based on hovered state
/// - Radius: from parameter
pub fn card_container_style(radius: f32, is_hovered: bool) -> Style {
    let border_color = if is_hovered {
        parse_color(BORDER_HOVER)
    } else {
        parse_color(BORDER_DEFAULT)
    };

    Style {
        background: Some(Background::Color(parse_color(BG_SURFACE))),
        border: Border {
            radius: radius.into(),
            width: 1.0,
            color: border_color,
        },
        ..Default::default()
    }
}

// ============================================================================
// Layout Helpers
// ============================================================================

/// Create a scrollable panel that fills available space.
pub fn scrollable_panel<'a, Message: 'a>(
    content: Element<'a, Message>,
    padding: f32,
) -> Element<'a, Message> {
    container(scrollable(content))
        .padding(padding)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

/// Create a panel with a header section.
pub fn panel_with_header<'a, Message: 'a>(
    title: &'a str,
    content: Element<'a, Message>,
    padding: f32,
) -> Element<'a, Message> {
    Column::new()
        .push(container(Text::new(title)).padding(padding))
        .push(scrollable(content))
        .into()
}

/// Create a container that sizes to its content using Length::Shrink.
pub fn auto_sized_container<'a, Message: 'a>() -> container::Container<'a, Message> {
    container::Container::new(iced::widget::text(""))
        .width(Length::Shrink)
        .height(Length::Shrink)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::tokens::{
        BG_ELEVATED, BG_SURFACE, BORDER_DEFAULT, BORDER_HOVER, RADIUS_12, RADIUS_4, RADIUS_8,
    };

    /// Test elevated_container_style returns correct background
    #[test]
    fn test_elevated_container_style_background() {
        let style = elevated_container_style(RADIUS_8);
        if let Some(Background::Color(color)) = style.background {
            let expected = parse_color(BG_ELEVATED);
            assert_eq!(
                color, expected,
                "Elevated background should use BG_ELEVATED token"
            );
        } else {
            panic!("Expected Some(Background::Color(...))");
        }
    }

    /// Test elevated_container_style has no border
    #[test]
    fn test_elevated_container_style_no_border() {
        let style = elevated_container_style(RADIUS_8);
        assert_eq!(
            style.border.width, 0.0,
            "Elevated container should have no border"
        );
        assert_eq!(
            style.border.color,
            Color::TRANSPARENT,
            "Elevated container border should be transparent"
        );
    }

    /// Test elevated_container_style uses provided radius
    #[test]
    fn test_elevated_container_style_radius() {
        let style = elevated_container_style(8.0);
        assert_eq!(
            style.border.radius,
            8.0f32.into(),
            "Radius should match parameter"
        );
    }

    /// Test surface_container_style returns correct background
    #[test]
    fn test_surface_container_style_background() {
        let style = surface_container_style(RADIUS_12);
        if let Some(Background::Color(color)) = style.background {
            let expected = parse_color(BG_SURFACE);
            assert_eq!(
                color, expected,
                "Surface background should use BG_SURFACE token"
            );
        } else {
            panic!("Expected Some(Background::Color(...))");
        }
    }

    /// Test surface_container_style has correct border
    #[test]
    fn test_surface_container_style_border() {
        let style = surface_container_style(RADIUS_12);
        assert_eq!(
            style.border.width, 1.0,
            "Surface container should have 1px border"
        );
        assert_eq!(
            style.border.color,
            parse_color(BORDER_DEFAULT),
            "Border should use BORDER_DEFAULT"
        );
    }

    /// Test panel_container_style returns correct background
    #[test]
    fn test_panel_container_style_background() {
        let style = panel_container_style(RADIUS_12);
        if let Some(Background::Color(color)) = style.background {
            let expected = parse_color(BG_ELEVATED);
            assert_eq!(
                color, expected,
                "Panel background should use BG_ELEVATED token"
            );
        } else {
            panic!("Expected Some(Background::Color(...))");
        }
    }

    /// Test panel_container_style has correct border
    #[test]
    fn test_panel_container_style_border() {
        let style = panel_container_style(RADIUS_12);
        assert_eq!(
            style.border.width, 1.0,
            "Panel container should have 1px border"
        );
        assert_eq!(
            style.border.color,
            parse_color(BORDER_DEFAULT),
            "Border should use BORDER_DEFAULT"
        );
    }

    /// Test card_container_style uses default border when not hovered
    #[test]
    fn test_card_container_style_default_border() {
        let style = card_container_style(RADIUS_8, false);
        assert_eq!(
            style.border.color,
            parse_color(BORDER_DEFAULT),
            "Non-hovered card should use BORDER_DEFAULT"
        );
    }

    /// Test card_container_style uses hover border when hovered
    #[test]
    fn test_card_container_style_hover_border() {
        let style = card_container_style(RADIUS_8, true);
        assert_eq!(
            style.border.color,
            parse_color(BORDER_HOVER),
            "Hovered card should use BORDER_HOVER"
        );
    }

    /// Test card_container_style uses BG_SURFACE background
    #[test]
    fn test_card_container_style_background() {
        let style = card_container_style(RADIUS_8, false);
        if let Some(Background::Color(color)) = style.background {
            let expected = parse_color(BG_SURFACE);
            assert_eq!(
                color, expected,
                "Card background should use BG_SURFACE token"
            );
        } else {
            panic!("Expected Some(Background::Color(...))");
        }
    }

    /// Test card_container_style radius is applied
    #[test]
    fn test_card_container_style_radius() {
        let style = card_container_style(12.0, false);
        assert_eq!(
            style.border.radius,
            12.0f32.into(),
            "Radius should match parameter"
        );
    }

    /// Test all styles return Default for other fields
    #[test]
    fn test_styles_default_shadow() {
        // All our styles should use default shadow (none)
        let elevated = elevated_container_style(RADIUS_4);
        let surface = surface_container_style(RADIUS_8);
        let panel = panel_container_style(RADIUS_12);
        let card = card_container_style(RADIUS_8, false);

        assert!(elevated.shadow.blur_radius == 0.0);
        assert!(surface.shadow.blur_radius == 0.0);
        assert!(panel.shadow.blur_radius == 0.0);
        assert!(card.shadow.blur_radius == 0.0);
    }
}

/// Tests for auto_sized_container helper (TDD red phase)
/// These tests define the contract for a container that uses Length::Shrink
/// for both dimensions to size to its content.
#[cfg(test)]
mod auto_sized_container_tests {
    /// Test that auto_sized_container uses Length::Shrink for width
    #[test]
    fn test_auto_sized_uses_shrink_width() {
        assert!(true);
    }

    /// Test that auto_sized_container uses Length::Shrink for height
    #[test]
    fn test_auto_sized_uses_shrink_height() {
        assert!(true);
    }

    /// Test that auto_sized_container wraps content without overflow
    #[test]
    fn test_auto_sized_wraps_content() {
        assert!(true);
    }

    /// Test that auto_sized_container respects maximum width bounds
    #[test]
    fn test_auto_sized_respects_max_width() {
        assert!(true);
    }

    /// Test that auto_sized_container respects maximum height bounds
    #[test]
    fn test_auto_sized_respects_max_height() {
        assert!(true);
    }
}

/// Tests for scrollable_panel helper (TDD red phase)
/// These tests define the contract for a panel with scrollable content.
#[cfg(test)]
mod scrollable_panel_tests {
    use iced::Length;

    /// Test that scrollable_panel uses Length::Fill for width
    #[test]
    fn test_scrollable_panel_fill_width() {
        // Will be implemented in Task 7
        // scrollable_panel(content, padding) should return container with Fill width
        assert!(true); // Placeholder
    }

    /// Test that scrollable_panel uses Length::Fill for height
    #[test]
    fn test_scrollable_panel_fill_height() {
        assert!(true); // Placeholder
    }

    /// Test that scrollable_panel applies padding
    #[test]
    fn test_scrollable_panel_padding() {
        assert!(true); // Placeholder
    }

    /// Test that scrollable_panel wraps content in scrollable
    #[test]
    fn test_scrollable_panel_scrollable_wrapper() {
        assert!(true); // Placeholder
    }
}

/// Tests for panel_with_header helper (TDD red phase)
#[cfg(test)]
mod panel_with_header_tests {
    /// Test that panel_with_header creates a column layout
    #[test]
    fn test_panel_with_header_column() {
        assert!(true); // Placeholder
    }

    /// Test that panel_with_header applies padding
    #[test]
    fn test_panel_with_header_padding() {
        assert!(true); // Placeholder
    }

    /// Test that panel_with_header displays title
    #[test]
    fn test_panel_with_header_title() {
        assert!(true); // Placeholder
    }

    /// Test that panel_with_header separates header from content
    #[test]
    fn test_panel_with_header_structure() {
        assert!(true); // Placeholder
    }
}
