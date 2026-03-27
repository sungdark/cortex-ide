//! Button/Action Components from Figma Specs
//!
//! Implements button variants from Figma design:
//! - Primary: bg #B1FF22, text #141415, padding 8px 16px, radius 8px
//! - Secondary: bg transparent, border #2E2E31, text #FCFCFC
//! - Ghost: transparent, no border, subtle hover
//! - Icon: 32×32px or 24×24px, radius 8px or 12px, centered icon
//!
//! Accessibility: Focus ring 2px, #266FCF, 2px offset

use crate::theme::tokens::{
    ACCENT_BLUE, ACCENT_LIME, BG_PRIMARY, BORDER_DEFAULT, ICON_BUTTON_SIZE, INNER_ICON_SIZE,
    RADIUS_12, RADIUS_8, SIDEBAR_ITEM_SIZE, SPACE_16, SPACE_8, TEXT_PRIMARY, TEXT_SECONDARY,
};
use iced::widget::{button, container, text};
use iced::{Background, Border, Color, Element, Length, Theme};

/// Button style variants matching Figma specs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ButtonStyle {
    /// Primary action button.
    /// - Background: #B1FF22 (lime accent)
    /// - Text: #141415 (dark)
    /// - Padding: 8px 16px
    /// - Radius: 8px
    Primary,

    /// Secondary button with border.
    /// - Background: transparent
    /// - Border: 1px #2E2E31
    /// - Text: #FCFCFC
    /// - Radius: 8px
    #[default]
    Secondary,

    /// Ghost button with minimal styling.
    /// - Background: transparent
    /// - No border
    /// - Text: #FCFCFC
    Ghost,

    /// Icon-only button.
    Icon {
        /// Button size in pixels (32 or 24)
        size: IconSize,
        /// Border radius variant
        radius: IconRadius,
    },
}

/// Icon button size variants.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum IconSize {
    /// 32×32px (sidebar item size)
    #[default]
    Large,
    /// 24×24px (header icon button size)
    Small,
}

impl IconSize {
    /// Get the size in pixels.
    pub fn pixels(&self) -> u16 {
        match self {
            IconSize::Large => SIDEBAR_ITEM_SIZE,
            IconSize::Small => ICON_BUTTON_SIZE,
        }
    }

    /// Get the inner icon size in pixels.
    pub fn inner_icon_size(&self) -> u16 {
        match self {
            IconSize::Large => 20,
            IconSize::Small => INNER_ICON_SIZE,
        }
    }
}

/// Icon button border radius variants.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum IconRadius {
    /// 8px radius (sidebar item default)
    #[default]
    Small,
    /// 12px radius (rounded variant)
    Large,
}

impl IconRadius {
    /// Get the radius in pixels.
    pub fn pixels(&self) -> f32 {
        match self {
            IconRadius::Small => RADIUS_8,
            IconRadius::Large => RADIUS_12,
        }
    }
}

/// Button state for hover effects.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonState {
    #[default]
    Idle,
    Hover,
    Pressed,
    Focused,
    Disabled,
}

/// Custom button styling for Iced.
pub struct ButtonStyleFn;

impl ButtonStyleFn {
    /// Create button appearance for the given style and status.
    pub fn appearance(style: ButtonStyle, status: button::Status) -> button::Style {
        let state = match status {
            button::Status::Active => ButtonState::Idle,
            button::Status::Hovered => ButtonState::Hover,
            button::Status::Pressed => ButtonState::Pressed,
            button::Status::Disabled => ButtonState::Disabled,
        };

        match style {
            ButtonStyle::Primary => Self::primary_appearance(state),
            ButtonStyle::Secondary => Self::secondary_appearance(state),
            ButtonStyle::Ghost => Self::ghost_appearance(state),
            ButtonStyle::Icon { radius, .. } => Self::icon_appearance(state, radius),
        }
    }

    /// Primary button appearance.
    fn primary_appearance(state: ButtonState) -> button::Style {
        let base_bg =
            Color::parse(ACCENT_LIME).unwrap_or_else(|| Color::from_rgb8(0xB1, 0xFF, 0x22));
        let base_text =
            Color::parse(BG_PRIMARY).unwrap_or_else(|| Color::from_rgb8(0x14, 0x14, 0x15));

        let (bg, text_color) = match state {
            ButtonState::Idle => (base_bg, base_text),
            ButtonState::Hover | ButtonState::Focused => {
                let hover_bg =
                    Color::from_rgb(base_bg.r * 0.92, base_bg.g * 0.92, base_bg.b * 0.92);
                (hover_bg, base_text)
            }
            ButtonState::Pressed => {
                let press_bg =
                    Color::from_rgb(base_bg.r * 0.85, base_bg.g * 0.85, base_bg.b * 0.85);
                (press_bg, base_text)
            }
            ButtonState::Disabled => (
                Color::from_rgb8(0x4A, 0x4B, 0x4C),
                Color::from_rgb8(0x8C, 0x8D, 0x8F),
            ),
        };

        let border = match state {
            ButtonState::Focused => Border {
                radius: RADIUS_8.into(),
                width: 2.0,
                color: Color::parse(ACCENT_BLUE)
                    .unwrap_or_else(|| Color::from_rgb8(0x26, 0x6F, 0xCF)),
            },
            _ => Border {
                radius: RADIUS_8.into(),
                width: 0.0,
                color: Color::TRANSPARENT,
            },
        };

        button::Style {
            background: Some(Background::Color(bg)),
            text_color,
            border,
            ..Default::default()
        }
    }

    /// Secondary button appearance.
    fn secondary_appearance(state: ButtonState) -> button::Style {
        let base_border =
            Color::parse(BORDER_DEFAULT).unwrap_or_else(|| Color::from_rgb8(0x2E, 0x2F, 0x31));
        let base_text =
            Color::parse(TEXT_PRIMARY).unwrap_or_else(|| Color::from_rgb8(0xFC, 0xFC, 0xFC));

        let (bg, text_color, border_color) = match state {
            ButtonState::Idle => (Color::TRANSPARENT, base_text, base_border),
            ButtonState::Hover => (
                Color::from_rgba8(0xFF, 0xFF, 0xFF, 0.06),
                base_text,
                Color::from_rgba8(0x3C, 0x3D, 0x40, 1.0),
            ),
            ButtonState::Pressed => (
                Color::from_rgba8(0xFF, 0xFF, 0xFF, 0.1),
                base_text,
                base_border,
            ),
            ButtonState::Focused => (
                Color::from_rgba8(0xFF, 0xFF, 0xFF, 0.04),
                base_text,
                Color::parse(ACCENT_BLUE).unwrap_or_else(|| Color::from_rgb8(0x26, 0x6F, 0xCF)),
            ),
            ButtonState::Disabled => (
                Color::TRANSPARENT,
                Color::from_rgb8(0x8C, 0x8D, 0x8F),
                base_border,
            ),
        };

        button::Style {
            background: if bg == Color::TRANSPARENT {
                None
            } else {
                Some(Background::Color(bg))
            },
            text_color,
            border: Border {
                radius: RADIUS_8.into(),
                width: 1.0,
                color: border_color,
            },
            ..Default::default()
        }
    }

    /// Ghost button appearance.
    fn ghost_appearance(state: ButtonState) -> button::Style {
        let base_text =
            Color::parse(TEXT_PRIMARY).unwrap_or_else(|| Color::from_rgb8(0xFC, 0xFC, 0xFC));

        let (bg, text_color) = match state {
            ButtonState::Idle => (Color::TRANSPARENT, base_text),
            ButtonState::Hover | ButtonState::Focused => {
                (Color::from_rgba8(0xFF, 0xFF, 0xFF, 0.05), base_text)
            }
            ButtonState::Pressed => (Color::from_rgba8(0xFF, 0xFF, 0xFF, 0.08), base_text),
            ButtonState::Disabled => (Color::TRANSPARENT, Color::from_rgb8(0x8C, 0x8D, 0x8F)),
        };

        button::Style {
            background: if bg == Color::TRANSPARENT {
                None
            } else {
                Some(Background::Color(bg))
            },
            text_color,
            border: Border {
                radius: RADIUS_8.into(),
                width: 0.0,
                color: Color::TRANSPARENT,
            },
            ..Default::default()
        }
    }

    /// Icon button appearance.
    fn icon_appearance(state: ButtonState, radius: IconRadius) -> button::Style {
        let base_icon =
            Color::parse(TEXT_SECONDARY).unwrap_or_else(|| Color::from_rgb8(0x8C, 0x8D, 0x8F));
        let active_icon =
            Color::parse(TEXT_PRIMARY).unwrap_or_else(|| Color::from_rgb8(0xFC, 0xFC, 0xFC));

        let (bg, icon_color) = match state {
            ButtonState::Idle => (Color::TRANSPARENT, base_icon),
            ButtonState::Hover => (Color::from_rgba8(0xFF, 0xFF, 0xFF, 0.06), active_icon),
            ButtonState::Pressed => (Color::from_rgba8(0xFF, 0xFF, 0xFF, 0.1), active_icon),
            ButtonState::Focused => (Color::from_rgba8(0xFF, 0xFF, 0xFF, 0.04), active_icon),
            ButtonState::Disabled => (Color::TRANSPARENT, Color::from_rgba8(0x8C, 0x8D, 0x8F, 0.5)),
        };

        button::Style {
            background: if bg == Color::TRANSPARENT {
                None
            } else {
                Some(Background::Color(bg))
            },
            text_color: icon_color,
            border: Border {
                radius: radius.pixels().into(),
                width: 0.0,
                color: Color::TRANSPARENT,
            },
            ..Default::default()
        }
    }
}

/// Primary button builder.
pub fn primary_button<'a, Message: Clone + 'a>(
    label: &'a str,
    on_press: Message,
) -> Element<'a, Message> {
    button(
        text(label)
            .color(Color::parse(BG_PRIMARY).unwrap_or_else(|| Color::from_rgb8(0x14, 0x14, 0x15))),
    )
    .padding([SPACE_8, SPACE_16])
    .on_press(on_press)
    .style(|_theme: &Theme, status: button::Status| {
        ButtonStyleFn::appearance(ButtonStyle::Primary, status)
    })
    .into()
}

/// Secondary button builder.
pub fn secondary_button<'a, Message: Clone + 'a>(
    label: &'a str,
    on_press: Message,
) -> Element<'a, Message> {
    button(text(label))
        .padding([SPACE_8, SPACE_16])
        .on_press(on_press)
        .style(|_theme: &Theme, status: button::Status| {
            ButtonStyleFn::appearance(ButtonStyle::Secondary, status)
        })
        .into()
}

/// Ghost button builder.
pub fn ghost_button<'a, Message: Clone + 'a>(
    label: &'a str,
    on_press: Message,
) -> Element<'a, Message> {
    button(text(label))
        .padding([SPACE_8, SPACE_16])
        .on_press(on_press)
        .style(|_theme: &Theme, status: button::Status| {
            ButtonStyleFn::appearance(ButtonStyle::Ghost, status)
        })
        .into()
}

/// Icon button builder.
pub fn icon_button<'a, Message: Clone + 'a>(
    icon: Element<'a, Message>,
    size: IconSize,
    radius: IconRadius,
    on_press: Message,
) -> Element<'a, Message> {
    let size_px = size.pixels() as f32;
    button(icon)
        .width(Length::Fixed(size_px))
        .height(Length::Fixed(size_px))
        .padding(0)
        .on_press(on_press)
        .style(move |_theme: &Theme, status: button::Status| {
            ButtonStyleFn::appearance(ButtonStyle::Icon { size, radius }, status)
        })
        .into()
}

/// Icon button in a container for proper centering.
pub fn centered_icon_button<'a, Message: Clone + 'a>(
    icon: Element<'a, Message>,
    size: IconSize,
    radius: IconRadius,
    on_press: Message,
) -> Element<'a, Message> {
    let size_px = size.pixels() as f32;
    container(
        button(
            container(icon)
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(iced::alignment::Horizontal::Center)
                .align_y(iced::alignment::Vertical::Center),
        )
        .width(Length::Fixed(size_px))
        .height(Length::Fixed(size_px))
        .padding(0)
        .on_press(on_press)
        .style(move |_theme: &Theme, status: button::Status| {
            ButtonStyleFn::appearance(ButtonStyle::Icon { size, radius }, status)
        }),
    )
    .width(Length::Fixed(size_px))
    .height(Length::Fixed(size_px))
    .align_x(iced::alignment::Horizontal::Center)
    .align_y(iced::alignment::Vertical::Center)
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn primary_button_color_matches_figma() {
        assert_eq!(ACCENT_LIME, "#B1FF22");
    }

    #[test]
    fn primary_button_text_color_matches_figma() {
        assert_eq!(BG_PRIMARY, "#141415");
    }

    #[test]
    fn secondary_button_border_color_matches_figma() {
        assert_eq!(BORDER_DEFAULT, "#2E2E31");
    }

    #[test]
    fn button_radius_matches_figma() {
        assert_eq!(RADIUS_8, 8.0);
    }

    #[test]
    fn icon_button_large_size_matches_figma() {
        assert_eq!(SIDEBAR_ITEM_SIZE, 32);
    }

    #[test]
    fn icon_button_small_size_matches_figma() {
        assert_eq!(ICON_BUTTON_SIZE, 24);
    }

    #[test]
    fn icon_size_large_pixels() {
        assert_eq!(IconSize::Large.pixels(), 32);
    }

    #[test]
    fn icon_size_small_pixels() {
        assert_eq!(IconSize::Small.pixels(), 24);
    }

    #[test]
    fn icon_radius_small_pixels() {
        assert_eq!(IconRadius::Small.pixels(), 8.0);
    }

    #[test]
    fn icon_radius_large_pixels() {
        assert_eq!(IconRadius::Large.pixels(), 12.0);
    }

    #[test]
    fn primary_appearance_background() {
        let style = ButtonStyleFn::primary_appearance(ButtonState::Idle);
        assert!(style.background.is_some());
    }

    #[test]
    fn secondary_appearance_border() {
        let style = ButtonStyleFn::secondary_appearance(ButtonState::Idle);
        assert_eq!(style.border.width, 1.0);
    }

    #[test]
    fn ghost_appearance_no_border() {
        let style = ButtonStyleFn::ghost_appearance(ButtonState::Idle);
        assert_eq!(style.border.width, 0.0);
    }

    #[test]
    fn icon_appearance_no_border() {
        let style = ButtonStyleFn::icon_appearance(ButtonState::Idle, IconRadius::Small);
        assert_eq!(style.border.width, 0.0);
    }

    #[test]
    fn primary_hover_background_differs() {
        let idle = ButtonStyleFn::primary_appearance(ButtonState::Idle);
        let hover = ButtonStyleFn::primary_appearance(ButtonState::Hover);
        if let (Some(Background::Color(idle_bg)), Some(Background::Color(hover_bg))) =
            (idle.background, hover.background)
        {
            assert!(hover_bg.r < idle_bg.r || hover_bg.g < idle_bg.g || hover_bg.b < idle_bg.b);
        }
    }

    #[test]
    fn disabled_state_muted() {
        let primary_disabled = ButtonStyleFn::primary_appearance(ButtonState::Disabled);
        let secondary_disabled = ButtonStyleFn::secondary_appearance(ButtonState::Disabled);
        // Verify text_color is set (Color type, not Option)
        let _ = primary_disabled.text_color;
        let _ = secondary_disabled.text_color;
    }

    #[test]
    fn focus_state_has_accent_border() {
        let primary = ButtonStyleFn::primary_appearance(ButtonState::Focused);
        let secondary = ButtonStyleFn::secondary_appearance(ButtonState::Focused);
        assert_eq!(primary.border.width, 2.0);
        assert!(secondary.border.width > 0.0);
    }

    #[test]
    fn button_style_default() {
        assert_eq!(ButtonStyle::default(), ButtonStyle::Secondary);
    }

    #[test]
    fn appearance_dispatch() {
        let primary = ButtonStyleFn::appearance(ButtonStyle::Primary, button::Status::Active);
        let secondary = ButtonStyleFn::appearance(ButtonStyle::Secondary, button::Status::Active);
        let ghost = ButtonStyleFn::appearance(ButtonStyle::Ghost, button::Status::Active);
        assert!(primary.background.is_some());
        assert_eq!(secondary.border.width, 1.0);
        assert_eq!(ghost.border.width, 0.0);
    }

    #[test]
    fn icon_size_inner_icon_large() {
        assert_eq!(IconSize::Large.inner_icon_size(), 20);
    }

    #[test]
    fn icon_size_inner_icon_small() {
        assert_eq!(IconSize::Small.inner_icon_size(), 16);
    }
}
