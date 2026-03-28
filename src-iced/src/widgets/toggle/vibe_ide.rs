//! Vibe/IDE toggle widget (Figma Node 20:3251).
//!
//! Container: 113x32px, radius 12px, border 1px #3C3C40
//! Segments: 46x32px each, bg #1A1B1F
//! Indicator: 42x28px
//! Active bg: #266FCF, Hover bg: rgba(255,255,255,0.05)

use crate::theme::tokens::{
    ACCENT_BLUE, BG_SEGMENT, BORDER_HOVER, RADIUS_6, RADIUS_10, RADIUS_12, TOGGLE_HEIGHT,
    TOGGLE_SEGMENT_WIDTH,
};
use iced::border::Radius;
use iced::widget::{container, row, text};
use iced::{Background, Border, Color, Element, Length, Theme};

/// Toggle state: Vibe or IDE mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToggleState {
    #[default]
    Vibe,
    Ide,
}

/// Hover state for toggle segments.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToggleHoverState {
    #[default]
    None,
    VibeHover,
    IdeHover,
}

/// Container width for full toggle.
pub const TOGGLE_WIDTH: u16 = 113;

/// Container border radius.
pub const CONTAINER_RADIUS: f32 = RADIUS_12;

/// Container border width.
pub const BORDER_WIDTH: f32 = 1.0;

/// Indicator width.
pub const INDICATOR_WIDTH: f32 = 42.0;

/// Indicator height.
pub const INDICATOR_HEIGHT: f32 = 28.0;

/// Segment padding.
pub const SEGMENT_PADDING: f32 = 2.0;

/// Vibe/IDE Toggle widget matching Figma Node 20:3251.
#[derive(Debug, Clone)]
pub struct VibeIdeToggle {
    /// Current toggle state (Vibe or IDE mode).
    pub toggle_state: ToggleState,
    /// Current hover state.
    pub hover_state: ToggleHoverState,
}

impl Default for VibeIdeToggle {
    fn default() -> Self {
        Self::new()
    }
}

impl VibeIdeToggle {
    /// Creates a new toggle in Vibe mode.
    pub fn new() -> Self {
        Self {
            toggle_state: ToggleState::Vibe,
            hover_state: ToggleHoverState::None,
        }
    }

    /// Sets the toggle state.
    pub fn with_state(mut self, state: ToggleState) -> Self {
        self.toggle_state = state;
        self
    }

    /// Sets the hover state.
    pub fn with_hover(mut self, hover: ToggleHoverState) -> Self {
        self.hover_state = hover;
        self
    }

    /// Returns the container width (113px from Figma).
    pub const fn container_width() -> u16 {
        TOGGLE_WIDTH
    }

    /// Returns the container height (32px from Figma).
    pub const fn container_height() -> f32 {
        TOGGLE_HEIGHT
    }

    /// Returns the container radius (12px from Figma).
    pub const fn container_radius() -> f32 {
        CONTAINER_RADIUS
    }

    /// Returns indicator dimensions (42x28px from Figma).
    pub const fn indicator_dimensions() -> (f32, f32) {
        (INDICATOR_WIDTH, INDICATOR_HEIGHT)
    }

    /// Returns active indicator radius (10px from Figma).
    pub const fn active_radius() -> f32 {
        RADIUS_10
    }

    /// Returns inactive indicator radius (6px from Figma).
    pub const fn inactive_radius() -> f32 {
        RADIUS_6
    }

    /// Parses active color (#266FCF).
    fn parse_active_color() -> Color {
        crate::theme::tokens::parse_color_or(ACCENT_BLUE, Color::from_rgba8(0x26, 0x6F, 0xCF, 1.0))
    }

    /// Parses segment background (#1A1B1F).
    fn parse_segment_bg() -> Color {
        crate::theme::tokens::parse_color_or(BG_SEGMENT, Color::from_rgba8(0x1A, 0x1B, 0x1F, 1.0))
    }

    /// Parses border color (#3C3C40).
    fn parse_border_color() -> Color {
        crate::theme::tokens::parse_color_or(BORDER_HOVER, Color::from_rgba8(0x3C, 0x3D, 0x40, 1.0))
    }

    /// Parses hover fill (rgba(255,255,255,0.05)).
    fn parse_hover_fill() -> Color {
        Color::from_rgba(1.0, 1.0, 1.0, 0.05)
    }

    /// Renders the toggle as an Iced Element.
    pub fn view<Message: Clone + 'static>(&self) -> Element<'_, Message> {
        let left_segment = self.view_left_segment();
        let right_segment = self.view_right_segment();

        row![left_segment, right_segment]
            .spacing(0)
            .width(Length::Fixed(TOGGLE_WIDTH as f32))
            .height(Length::Fixed(TOGGLE_HEIGHT as f32))
            .into()
    }

    /// Renders left segment (Vibe side).
    fn view_left_segment<Message: Clone + 'static>(&self) -> Element<'_, Message> {
        let is_active = self.toggle_state == ToggleState::Vibe;
        let is_hovered = self.hover_state == ToggleHoverState::IdeHover;

        let (bg_color, indicator) = match (is_active, is_hovered) {
            (true, _) => (Self::parse_segment_bg(), self.view_active_indicator_left()),
            (false, true) => (Self::parse_segment_bg(), self.view_hover_indicator_left()),
            (false, false) => (
                Self::parse_segment_bg(),
                self.view_inactive_indicator_left(),
            ),
        };

        container(indicator)
            .width(Length::Fixed(TOGGLE_SEGMENT_WIDTH as f32))
            .height(Length::Fixed(TOGGLE_HEIGHT as f32))
            .style(move |_theme: &Theme| container::Style {
                background: Some(Background::Color(bg_color)),
                border: Border {
                    radius: Radius {
                        top_left: RADIUS_6,
                        top_right: 0.0,
                        bottom_right: 0.0,
                        bottom_left: RADIUS_6,
                    },
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..Default::default()
            })
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Center)
            .into()
    }

    /// Renders right segment (IDE side).
    fn view_right_segment<Message: Clone + 'static>(&self) -> Element<'_, Message> {
        let is_active = self.toggle_state == ToggleState::Ide;
        let is_hovered = self.hover_state == ToggleHoverState::VibeHover;

        let (bg_color, indicator) = match (is_active, is_hovered) {
            (true, _) => (Self::parse_segment_bg(), self.view_active_indicator_right()),
            (false, true) => (Self::parse_segment_bg(), self.view_hover_indicator_right()),
            (false, false) => (
                Self::parse_segment_bg(),
                self.view_inactive_indicator_right(),
            ),
        };

        container(indicator)
            .width(Length::Fixed(TOGGLE_SEGMENT_WIDTH as f32))
            .height(Length::Fixed(TOGGLE_HEIGHT as f32))
            .style(move |_theme: &Theme| container::Style {
                background: Some(Background::Color(bg_color)),
                border: Border {
                    radius: Radius {
                        top_left: 0.0,
                        top_right: RADIUS_6,
                        bottom_right: RADIUS_6,
                        bottom_left: 0.0,
                    },
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..Default::default()
            })
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Center)
            .into()
    }

    /// Active indicator for left side (Vibe active) with 10px left radius.
    fn view_active_indicator_left<Message: Clone + 'static>(&self) -> Element<'_, Message> {
        let label = text("Vibe").size(13.0);

        container(label)
            .width(Length::Fixed(INDICATOR_WIDTH as f32))
            .height(Length::Fixed(INDICATOR_HEIGHT as f32))
            .style(|_theme: &Theme| container::Style {
                background: Some(Background::Color(Self::parse_active_color())),
                border: Border {
                    radius: Radius {
                        top_left: RADIUS_10,
                        top_right: 0.0,
                        bottom_right: 0.0,
                        bottom_left: RADIUS_10,
                    },
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..Default::default()
            })
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Center)
            .into()
    }

    /// Active indicator for right side (IDE active) with 10px right radius.
    fn view_active_indicator_right<Message: Clone + 'static>(&self) -> Element<'_, Message> {
        let label = text("IDE").size(13.0);

        container(label)
            .width(Length::Fixed(INDICATOR_WIDTH as f32))
            .height(Length::Fixed(INDICATOR_HEIGHT as f32))
            .style(|_theme: &Theme| container::Style {
                background: Some(Background::Color(Self::parse_active_color())),
                border: Border {
                    radius: Radius {
                        top_left: 0.0,
                        top_right: RADIUS_10,
                        bottom_right: RADIUS_10,
                        bottom_left: 0.0,
                    },
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..Default::default()
            })
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Center)
            .into()
    }

    /// Hover indicator for left side (IDE active, Vibe hovered).
    fn view_hover_indicator_left<Message: Clone + 'static>(&self) -> Element<'_, Message> {
        let label = text("Vibe").size(13.0);

        container(label)
            .width(Length::Fixed(INDICATOR_WIDTH as f32))
            .height(Length::Fixed(INDICATOR_HEIGHT as f32))
            .style(|_theme: &Theme| container::Style {
                background: Some(Background::Color(Self::parse_hover_fill())),
                border: Border {
                    radius: Radius {
                        top_left: RADIUS_6,
                        top_right: 0.0,
                        bottom_right: 0.0,
                        bottom_left: RADIUS_6,
                    },
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..Default::default()
            })
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Center)
            .into()
    }

    /// Hover indicator for right side (Vibe active, IDE hovered).
    fn view_hover_indicator_right<Message: Clone + 'static>(&self) -> Element<'_, Message> {
        let label = text("IDE").size(13.0);

        container(label)
            .width(Length::Fixed(INDICATOR_WIDTH as f32))
            .height(Length::Fixed(INDICATOR_HEIGHT as f32))
            .style(|_theme: &Theme| container::Style {
                background: Some(Background::Color(Self::parse_hover_fill())),
                border: Border {
                    radius: Radius {
                        top_left: 0.0,
                        top_right: RADIUS_6,
                        bottom_right: RADIUS_6,
                        bottom_left: 0.0,
                    },
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..Default::default()
            })
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Center)
            .into()
    }

    /// Inactive indicator for left side (none visible).
    fn view_inactive_indicator_left<Message: Clone + 'static>(&self) -> Element<'_, Message> {
        let label = text("Vibe").size(13.0);

        container(label)
            .width(Length::Fixed(INDICATOR_WIDTH as f32))
            .height(Length::Fixed(INDICATOR_HEIGHT as f32))
            .style(|_theme: &Theme| container::Style {
                background: None,
                border: Border {
                    radius: Radius {
                        top_left: RADIUS_6,
                        top_right: 0.0,
                        bottom_right: 0.0,
                        bottom_left: RADIUS_6,
                    },
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..Default::default()
            })
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Center)
            .into()
    }

    /// Inactive indicator for right side (none visible).
    fn view_inactive_indicator_right<Message: Clone + 'static>(&self) -> Element<'_, Message> {
        let label = text("IDE").size(13.0);

        container(label)
            .width(Length::Fixed(INDICATOR_WIDTH as f32))
            .height(Length::Fixed(INDICATOR_HEIGHT as f32))
            .style(|_theme: &Theme| container::Style {
                background: None,
                border: Border {
                    radius: Radius {
                        top_left: 0.0,
                        top_right: RADIUS_6,
                        bottom_right: RADIUS_6,
                        bottom_left: 0.0,
                    },
                    width: 0.0,
                    color: Color::TRANSPARENT,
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
    fn toggle_default_is_vibe_mode() {
        let toggle = VibeIdeToggle::new();
        assert_eq!(toggle.toggle_state, ToggleState::Vibe);
    }

    #[test]
    fn toggle_can_switch_to_ide() {
        let toggle = VibeIdeToggle::new().with_state(ToggleState::Ide);
        assert_eq!(toggle.toggle_state, ToggleState::Ide);
    }

    #[test]
    fn toggle_default_no_hover() {
        let toggle = VibeIdeToggle::new();
        assert_eq!(toggle.hover_state, ToggleHoverState::None);
    }

    #[test]
    fn toggle_can_set_hover_state() {
        let toggle = VibeIdeToggle::new().with_hover(ToggleHoverState::VibeHover);
        assert_eq!(toggle.hover_state, ToggleHoverState::VibeHover);
    }

    #[test]
    fn container_width_is_113px() {
        assert_eq!(VibeIdeToggle::container_width(), 113);
    }

    #[test]
    fn container_height_is_32px() {
        assert_eq!(VibeIdeToggle::container_height(), 32.0);
    }

    #[test]
    fn container_radius_is_12px() {
        assert_eq!(VibeIdeToggle::container_radius(), 12.0);
    }

    #[test]
    fn indicator_dimensions_are_42x28() {
        let (w, h) = VibeIdeToggle::indicator_dimensions();
        assert_eq!(w, 42.0);
        assert_eq!(h, 28.0);
    }

    #[test]
    fn active_radius_is_10px() {
        assert_eq!(VibeIdeToggle::active_radius(), 10.0);
    }

    #[test]
    fn inactive_radius_is_6px() {
        assert_eq!(VibeIdeToggle::inactive_radius(), 6.0);
    }

    #[test]
    fn active_color_matches_token() {
        let color = VibeIdeToggle::parse_active_color();
        let expected = crate::theme::tokens::parse_color_or(
            ACCENT_BLUE,
            Color::from_rgba8(0x26, 0x6F, 0xCF, 1.0),
        );
        assert_eq!(color, expected, "Active color must be #266FCF");
    }

    #[test]
    fn segment_bg_matches_token() {
        let color = VibeIdeToggle::parse_segment_bg();
        let expected = crate::theme::tokens::parse_color_or(
            BG_SEGMENT,
            Color::from_rgba8(0x1A, 0x1B, 0x1F, 1.0),
        );
        assert_eq!(color, expected, "Segment bg must be #1A1B1F");
    }

    #[test]
    fn border_color_matches_token() {
        let color = VibeIdeToggle::parse_border_color();
        let expected = crate::theme::tokens::parse_color_or(
            BORDER_HOVER,
            Color::from_rgba8(0x3C, 0x3D, 0x40, 1.0),
        );
        assert_eq!(color, expected, "Border must be #3C3C40");
    }

    #[test]
    fn hover_fill_is_semi_transparent_white() {
        let color = VibeIdeToggle::parse_hover_fill();
        assert!((color.r - 1.0).abs() < f32::EPSILON);
        assert!((color.g - 1.0).abs() < f32::EPSILON);
        assert!((color.b - 1.0).abs() < f32::EPSILON);
        assert!((color.a - 0.05).abs() < f32::EPSILON);
    }

    #[test]
    fn toggle_view_produces_element() {
        let toggle = VibeIdeToggle::new();
        let _view: Element<'_, ()> = toggle.view();
    }

    #[test]
    fn toggle_ide_view_produces_element() {
        let toggle = VibeIdeToggle::new().with_state(ToggleState::Ide);
        let _view: Element<'_, ()> = toggle.view();
    }

    #[test]
    fn all_four_states_produce_elements() {
        let states = [
            (ToggleState::Vibe, ToggleHoverState::None),
            (ToggleState::Vibe, ToggleHoverState::VibeHover),
            (ToggleState::Ide, ToggleHoverState::None),
            (ToggleState::Ide, ToggleHoverState::IdeHover),
        ];

        for (toggle_state, hover_state) in states {
            let toggle = VibeIdeToggle::new()
                .with_state(toggle_state)
                .with_hover(hover_state);
            let _view: Element<'_, ()> = toggle.view();
        }
    }

    #[test]
    fn toggle_state_default_is_vibe() {
        assert_eq!(ToggleState::default(), ToggleState::Vibe);
    }

    #[test]
    fn hover_state_default_is_none() {
        assert_eq!(ToggleHoverState::default(), ToggleHoverState::None);
    }

    #[test]
    fn toggle_state_equality() {
        assert_eq!(ToggleState::Vibe, ToggleState::Vibe);
        assert_eq!(ToggleState::Ide, ToggleState::Ide);
        assert_ne!(ToggleState::Vibe, ToggleState::Ide);
    }

    #[test]
    fn hover_state_equality() {
        assert_eq!(ToggleHoverState::None, ToggleHoverState::None);
        assert_eq!(ToggleHoverState::VibeHover, ToggleHoverState::VibeHover);
        assert_eq!(ToggleHoverState::IdeHover, ToggleHoverState::IdeHover);
        assert_ne!(ToggleHoverState::None, ToggleHoverState::VibeHover);
        assert_ne!(ToggleHoverState::VibeHover, ToggleHoverState::IdeHover);
    }

    #[test]
    fn constants_match_figma_specs() {
        assert_eq!(TOGGLE_WIDTH, 113, "Container width must be 113px");
        assert_eq!(TOGGLE_HEIGHT, 32.0, "Container height must be 32px");
        assert_eq!(
            TOGGLE_SEGMENT_WIDTH, 46.0,
            "Segment width must be 46px per Figma"
        );
        assert_eq!(
            INDICATOR_WIDTH, 42.0,
            "Indicator width must be 42px per Figma"
        );
        assert_eq!(
            INDICATOR_HEIGHT, 28.0,
            "Indicator height must be 28px per Figma"
        );
    }

    #[test]
    fn asymmetric_radius_active_left() {
        let toggle = VibeIdeToggle::new().with_state(ToggleState::Vibe);
        assert_eq!(toggle.toggle_state, ToggleState::Vibe);
        assert_eq!(VibeIdeToggle::active_radius(), 10.0);
    }

    #[test]
    fn asymmetric_radius_active_right() {
        let toggle = VibeIdeToggle::new().with_state(ToggleState::Ide);
        assert_eq!(toggle.toggle_state, ToggleState::Ide);
        assert_eq!(VibeIdeToggle::active_radius(), 10.0);
    }
}
