//! Header widget matching Figma specs (Node 443:7609).
//!
//! Layout: row, space-between, align-center, gap 44px
//! Padding: 0px 0px 0px 8px
//! Width: 1543px (fill within main panel)

pub mod config_button;
pub mod dr_badge;
pub mod menu_bar;
pub mod tab_toggle;

pub use config_button::ConfigButton;
pub use dr_badge::DRBadge;
pub use menu_bar::MenuBar;
pub use tab_toggle::{TabMode, TabToggle};

use crate::theme::tokens::{
    BG_SEGMENT, ICON_ACTION, LOGO_SIZE, RADIUS_6, RADIUS_12, SPACE_4, SPACE_8, SPACE_12, SPACE_16,
    SPACE_20, SPACE_44, parse_color,
};
use iced::widget::{container, row, text};
use iced::{Background, Border, Color, Element, Length, Theme};

/// Gap between header sections (from Figma spec line 101).
pub const HEADER_GAP: f32 = SPACE_44;

/// Logo container dimensions (from Figma spec line 119-120).
pub const LOGO_CONTAINER_SIZE: f32 = LOGO_SIZE;

/// Logo container border radius (from Figma spec line 122).
pub const LOGO_RADIUS: f32 = RADIUS_12;

/// Gap within left section between logo and toggle (from Figma spec line 112).
pub const LEFT_SECTION_GAP: f32 = SPACE_12;

/// Gap within toggle area (from Figma spec line 139).
pub const TOGGLE_GAP: f32 = SPACE_4;

/// Gap within right section action bar (from Figma spec line 153).
pub const RIGHT_SECTION_GAP: f32 = SPACE_20;

/// Gap for action bar icons (from Figma spec line 162).
pub const ACTION_GAP: f32 = 8.0;

/// Window control button padding (from Figma spec line 195).
pub const WINDOW_CONTROL_PADDING: f32 = SPACE_16;

/// Header state for the application titlebar.
///
/// Contains the left section (logo + toggle placeholder)
/// and right section (action buttons + window controls placeholder).
pub struct Header {
    /// Current toggle state (Vibe vs IDE mode)
    is_vibe_mode: bool,
}

impl Default for Header {
    fn default() -> Self {
        Self::new()
    }
}

impl Header {
    /// Creates a new Header with default state.
    pub fn new() -> Self {
        Self { is_vibe_mode: true }
    }

    /// Sets the toggle mode.
    pub fn with_vibe_mode(mut self, is_vibe: bool) -> Self {
        self.is_vibe_mode = is_vibe;
        self
    }

    /// Returns the header gap constant (44px from Figma).
    pub const fn gap() -> f32 {
        HEADER_GAP
    }

    /// Returns the logo container size (40x40 from Figma).
    pub const fn logo_size() -> f32 {
        LOGO_CONTAINER_SIZE
    }

    /// Returns the logo border radius (12px from Figma).
    pub const fn logo_radius() -> f32 {
        LOGO_RADIUS
    }

    /// Renders the Header as an Iced Element.
    ///
    /// Layout structure:
    /// ```text
    /// Header (row, space-between, gap 44px)
    /// ├── Left Section (row, gap 12px)
    /// │   ├── Logo Container (40x40, transparent, radius 12px)
    /// │   └── Toggle Area (row, gap 4px) - placeholder for Vibe/IDE toggle
    /// └── Right Section (row, gap 20px)
    ///     ├── Action Bar (row, gap 8px) - placeholder for config, actions
    ///     └── Window Controls (row) - placeholder for minimize, maximize, close
    /// ```
    pub fn view<Message: Clone + 'static>(&self) -> Element<'_, Message> {
        let left_section = self.view_left_section();
        let right_section = self.view_right_section();

        // Main header row with space-between and 44px gap (Figma spec lines 96-102)
        row![left_section, right_section]
            .spacing(HEADER_GAP)
            .align_y(iced::Alignment::Center)
            .width(Length::Fill)
            .into()
    }

    /// Renders the left section: Logo + Toggle area.
    fn view_left_section<Message: Clone + 'static>(&self) -> Element<'_, Message> {
        let logo_container = self.view_logo_container();
        let toggle_area = self.view_toggle_placeholder();

        // Left section: row, align-center, gap 12px (Figma spec lines 106-113)
        row![logo_container, toggle_area]
            .spacing(LEFT_SECTION_GAP)
            .align_y(iced::Alignment::Center)
            .into()
    }

    /// Renders the logo container: 40x40px, transparent bg, radius 12px.
    fn view_logo_container<Message: Clone + 'static>(&self) -> Element<'_, Message> {
        // Logo placeholder - will be replaced with actual SVG icon
        let logo_placeholder = text("C").size(20).style(|_theme: &Theme| text::Style {
            color: Some(crate::theme::tokens::parse_color_or(
                ICON_ACTION,
                Color::WHITE,
            )),
        });

        // Container matching Figma spec lines 115-122
        container(logo_placeholder)
            .width(Length::Fixed(LOGO_CONTAINER_SIZE))
            .height(Length::Fixed(LOGO_CONTAINER_SIZE))
            .style(|_theme: &Theme| container::Style {
                background: Some(Background::Color(Color::TRANSPARENT)),
                border: Border {
                    radius: LOGO_RADIUS.into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..Default::default()
            })
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Center)
            .into()
    }

    /// Renders the toggle area placeholder.
    ///
    /// Full toggle logic comes in Task 2.2 (VibeToggle widget).
    fn view_toggle_placeholder<Message: Clone + 'static>(&self) -> Element<'_, Message> {
        let mode_text = if self.is_vibe_mode { "Vibe" } else { "IDE" };

        let toggle_text = text(mode_text)
            .size(13)
            .style(|_theme: &Theme| text::Style {
                color: Some(Color::WHITE),
            });

        // Toggle area placeholder (Figma spec lines 133-145)
        container(toggle_text)
            .padding([SPACE_4, SPACE_8])
            .style(|_theme: &Theme| container::Style {
                background: Some(Background::Color(parse_color(BG_SEGMENT))),
                border: Border {
                    radius: RADIUS_6.into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..Default::default()
            })
            .into()
    }

    /// Renders the right section: Action buttons + Window controls.
    fn view_right_section<Message: Clone + 'static>(&self) -> Element<'_, Message> {
        let action_bar = self.view_action_bar_placeholder();
        let window_controls = self.view_window_controls_placeholder();

        // Right section: row, align-center, gap 20px (Figma spec lines 147-154)
        row![action_bar, window_controls]
            .spacing(RIGHT_SECTION_GAP)
            .align_y(iced::Alignment::Center)
            .into()
    }

    /// Renders the action bar placeholder.
    ///
    /// Will contain: Config button, action icons (Figma spec lines 156-179).
    fn view_action_bar_placeholder<Message: Clone + 'static>(&self) -> Element<'_, Message> {
        let action_text = text("...").size(12).style(|_theme: &Theme| text::Style {
            color: Some(crate::theme::tokens::parse_color_or(
                ICON_ACTION,
                Color::WHITE,
            )),
        });

        // Action bar placeholder
        container(action_text)
            .padding([2, 4])
            .style(|_theme: &Theme| container::Style {
                background: None,
                ..Default::default()
            })
            .into()
    }

    /// Renders the window controls placeholder.
    ///
    /// Will contain: Minimize, Maximize, Close buttons (Figma spec lines 181-195).
    fn view_window_controls_placeholder<Message: Clone + 'static>(&self) -> Element<'_, Message> {
        let controls_text = text("⬚ ⊡ ✕").size(12).style(|_theme: &Theme| text::Style {
            color: Some(crate::theme::tokens::parse_color_or(
                ICON_ACTION,
                Color::WHITE,
            )),
        });

        // Window controls container
        container(controls_text)
            .padding(WINDOW_CONTROL_PADDING)
            .style(|_theme: &Theme| container::Style {
                background: None,
                ..Default::default()
            })
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_gap_is_44px() {
        assert_eq!(
            Header::gap(),
            44.0,
            "Header gap must be 44px from Figma spec"
        );
    }

    #[test]
    fn logo_container_is_32x32() {
        assert_eq!(
            Header::logo_size(),
            32.0,
            "Logo container must be 32x32px from Figma spec"
        );
    }

    #[test]
    fn logo_radius_is_12px() {
        assert_eq!(
            Header::logo_radius(),
            12.0,
            "Logo radius must be 12px from Figma spec"
        );
    }

    #[test]
    fn header_default_is_vibe_mode() {
        let header = Header::new();
        assert!(header.is_vibe_mode, "Default header should be in Vibe mode");
    }

    #[test]
    fn header_can_switch_to_ide_mode() {
        let header = Header::new().with_vibe_mode(false);
        assert!(
            !header.is_vibe_mode,
            "Header should be switchable to IDE mode"
        );
    }

    #[test]
    fn header_view_produces_element() {
        let header = Header::new();
        let _view: Element<'_, ()> = header.view();
    }

    #[test]
    fn constants_match_tokens() {
        // Gap constants should match tokens
        assert_eq!(HEADER_GAP, SPACE_44, "HEADER_GAP must match SPACE_44 token");
        assert_eq!(
            LOGO_CONTAINER_SIZE, LOGO_SIZE,
            "LOGO_CONTAINER_SIZE must match LOGO_SIZE token"
        );
        assert_eq!(
            LEFT_SECTION_GAP, SPACE_12,
            "LEFT_SECTION_GAP must match SPACE_12 token"
        );
        assert_eq!(
            RIGHT_SECTION_GAP, SPACE_20,
            "RIGHT_SECTION_GAP must match SPACE_20 token"
        );
    }

    #[test]
    fn left_section_gap_matches_figma() {
        assert_eq!(
            LEFT_SECTION_GAP, 12.0,
            "Left section gap must be 12px from Figma spec line 112"
        );
    }

    #[test]
    fn toggle_gap_matches_figma() {
        assert_eq!(
            TOGGLE_GAP, 4.0,
            "Toggle gap must be 4px from Figma spec line 139"
        );
    }
}
