//! Pixel-perfect dimensions for Start Screen (Figma Node 1958:31517).
//!
//! All values extracted directly from Figma design-system.md spec.
//! Canvas size: 1440px × 900px (Desktop)
//!
//! ## Dimension Strategy: Fixed vs Flexible
//!
//! This module defines two categories of dimensions:
//!
//! ### Fixed Dimensions (Visual Design Constants)
//!
//! These values are **absolute** and must remain fixed for pixel-perfect fidelity:
//! - `CARD_WIDTH`, `CARD_HEIGHT` — Action card sizes (220×32px)
//! - `BUTTON_SIZES` — All button dimensions (`TAB_BUTTON_*`, `SIDEBAR_BUTTON_SIZE`, etc.)
//! - `PADDING_*`, `GAP_*`, `RADIUS_*` — Spacing and border radius values
//! - `AI_INPUT_HEIGHT`, `AI_BANNER_HEIGHT` — AI panel component heights
//! - `PRO_BADGE_*` — Badge dimensions
//! - `FOOTER_BUTTON_SIZE` — Footer control sizes
//!
//! These constants represent visual design decisions from Figma and should not
//! be changed without updating the design system.
//!
//! ### Flexible Dimensions (Layout References)
//!
//! These are **reference values** for a 1440×900 canvas and can be overridden
//! by `iced::Length::Fill` or computed at runtime:
//!
//! - `SCREEN_WIDTH` (1440), `SCREEN_HEIGHT` (900) — Design canvas basis
//! - `WORKSPACE_WIDTH` — Reference: 1384px, calculated as:
//!   `SCREEN_WIDTH - SIDEBAR_WIDTH - WORKSPACE_GAP*2`
//!   (1440 - 40 - 8 - 8 = 1384)
//! - `WORKSPACE_HEIGHT` — Reference: 804px, calculated as:
//!   `SCREEN_HEIGHT - HEADER_HEIGHT - FOOTER_HEIGHT`
//!   (900 - 48 - 48 = 804)
//!
//! **Implementation Note:** In actual layout, use `Length::Fill` for workspace
//! dimensions rather than these constants, allowing the layout to adapt to
//! different window sizes while maintaining the fixed visual elements.

// ============================================================================
// SCREEN DIMENSIONS
// ============================================================================

/// Full screen width from Figma
pub const SCREEN_WIDTH: f32 = 1440.0;

/// Full screen height from Figma
pub const SCREEN_HEIGHT: f32 = 900.0;

/// Screen border radius (16px from Figma)
pub const SCREEN_RADIUS: f32 = 16.0;

// ============================================================================
// HEADER DIMENSIONS
// ============================================================================

/// Header height (48px from Figma spec line 96)
pub const HEADER_HEIGHT: f32 = 48.0;

/// Header gap between left and right sections (609px from Figma spec line 99)
pub const HEADER_GAP: f32 = 609.0;

/// Header left section width (828px from Figma spec line 123)
pub const HEADER_LEFT_WIDTH: f32 = 828.0;

/// Header right section width (196px from Figma spec line 884)
pub const HEADER_RIGHT_WIDTH: f32 = 196.0;

/// Logo container size (32x32 from Figma spec line 175-178)
pub const LOGO_SIZE: f32 = 32.0;

/// Tab container width (100px from Figma spec line 207)
pub const TAB_CONTAINER_WIDTH: f32 = 100.0;

/// Tab button size (44x24 from Figma spec line 235)
pub const TAB_BUTTON_WIDTH: f32 = 44.0;
pub const TAB_BUTTON_HEIGHT: f32 = 24.0;

/// Open file button width (97px from Figma spec line 286)
pub const OPEN_FILE_BUTTON_WIDTH: f32 = 97.0;

/// Window control button size (48x48, matching header height)
pub const WINDOW_CONTROL_WIDTH: f32 = 48.0;

// ============================================================================
// SIDEBAR DIMENSIONS
// ============================================================================

/// Sidebar width (40px from Figma spec line 1132)
pub const SIDEBAR_WIDTH: f32 = 40.0;

/// Sidebar container height (400px from Figma spec line 1154)
pub const SIDEBAR_CONTAINER_HEIGHT: f32 = 400.0;

/// Sidebar container border radius (12px from Figma spec line 1156)
pub const SIDEBAR_RADIUS: f32 = 12.0;

/// Sidebar icon button size (32x32 from Figma spec line 1182)
pub const SIDEBAR_BUTTON_SIZE: f32 = 32.0;

/// Sidebar button border radius (8px from Figma spec line 1184)
pub const SIDEBAR_BUTTON_RADIUS: f32 = 8.0;

/// Sidebar button gap (4px from Figma spec line 1157)
pub const SIDEBAR_BUTTON_GAP: f32 = 4.0;

/// Number of sidebar buttons (11 from Figma spec line 1177)
pub const SIDEBAR_BUTTON_COUNT: usize = 11;

/// Sidebar container padding (4px from Figma spec line 1157)
pub const SIDEBAR_PADDING: f32 = 4.0;

// ============================================================================
// WORKSPACE DIMENSIONS
//
// CALCULATION NOTES:
// ------------------
// WORKSPACE_WIDTH is derived from screen layout:
//   SCREEN_WIDTH - SIDEBAR_WIDTH - left_gap - right_gap
//   1440 - 40 - 8 - 8 = 1384px
//
// WORKSPACE_HEIGHT is derived from vertical layout:
//   SCREEN_HEIGHT - HEADER_HEIGHT - FOOTER_HEIGHT
//   900 - 48 - 48 = 804px
//
// In runtime layouts, prefer Length::Fill over these constants
// to allow responsive window resizing.
// ============================================================================

/// Workspace width (1384px from Figma spec line 1479).
/// NOTE: Reference value. Use `Length::Fill` in layouts for responsive sizing.
pub const WORKSPACE_WIDTH: f32 = 1384.0;

/// Workspace height (804px from Figma spec line 1479).
/// NOTE: Reference value. Use `Length::Fill` in layouts for responsive sizing.
pub const WORKSPACE_HEIGHT: f32 = 804.0;

/// Workspace gap between elements (10px from Figma spec line 1481)
pub const WORKSPACE_GAP: f32 = 10.0;

// Title
/// Title text width (684px from Figma spec line 1779)
pub const TITLE_WIDTH: f32 = 684.0;
/// Title text height (32px from Figma spec line 1779)
pub const TITLE_HEIGHT: f32 = 32.0;
/// Title font size (28px from Figma spec line 1782)
pub const TITLE_FONT_SIZE: f32 = 28.0;

// Action Cards
/// Card width (220px from Figma spec line 1827)
pub const CARD_WIDTH: f32 = 220.0;
/// Card height (32px from Figma spec line 1827)
pub const CARD_HEIGHT: f32 = 32.0;
/// Card gap (12px from Figma spec line 1807)
pub const CARD_GAP: f32 = 12.0;
/// Card border radius (8px from Figma spec line 1829)
pub const CARD_RADIUS: f32 = 8.0;
/// Card horizontal padding (12px from Figma spec line 1830)
pub const CARD_PADDING_H: f32 = 12.0;
/// Card vertical padding (8px from Figma spec line 1830)
pub const CARD_PADDING_V: f32 = 8.0;
/// Number of action cards (3 from Figma spec line 1805)
pub const CARD_COUNT: usize = 3;

// AI Input Panel (Figma Node 1125:20600 - input-ai component)
/// AI input width (680px from Figma spec)
pub const AI_INPUT_WIDTH: f32 = 680.0;
/// AI input total height base (48px - type area only, no attachments)
pub const AI_INPUT_HEIGHT: f32 = 48.0;
/// AI input with attachments area (48 + 44 = 92px)
pub const AI_INPUT_HEIGHT_WITH_ATTACHMENTS: f32 = 92.0;
/// AI input border radius (12px from Figma spec)
pub const AI_INPUT_RADIUS: f32 = 12.0;
/// Attachments area height (44px from Figma spec)
pub const AI_ATTACHMENTS_HEIGHT: f32 = 44.0;
/// Type area (input row) height (48px from Figma spec)
pub const AI_TYPE_AREA_HEIGHT: f32 = 48.0;
/// Button icon size (28x28 from Figma spec)
pub const AI_BUTTON_ICON_SIZE: f32 = 28.0;
/// Icon container size (16x16 from Figma spec)
pub const AI_ICON_SIZE: f32 = 16.0;
/// Label height (24px from Figma spec)
pub const AI_LABEL_HEIGHT: f32 = 24.0;
/// AI PRO Banner height (64px from Figma spec)
pub const AI_BANNER_HEIGHT: f32 = 64.0;

// PRO Badge
/// PRO badge width (32px from Figma spec line 1576)
pub const PRO_BADGE_WIDTH: f32 = 32.0;
/// PRO badge height (16px from Figma spec line 1576)
pub const PRO_BADGE_HEIGHT: f32 = 16.0;
/// PRO badge radius (999px for pill shape from Figma spec line 1578)
pub const PRO_BADGE_RADIUS: f32 = 999.0;

// ============================================================================
// FOOTER DIMENSIONS
// ============================================================================

/// Footer height (48px from Figma spec line 1914)
pub const FOOTER_HEIGHT: f32 = 48.0;

/// Footer gap between sections (40px from Figma spec line 1917)
pub const FOOTER_GAP: f32 = 40.0;

/// Footer button size (32x32 from Figma spec line 1986)
pub const FOOTER_BUTTON_SIZE: f32 = 32.0;

/// Footer button radius (8px from Figma spec line 1988)
pub const FOOTER_BUTTON_RADIUS: f32 = 8.0;

/// Footer help button width (176px from Figma spec line 2347)
pub const FOOTER_HELP_BUTTON_WIDTH: f32 = 176.0;

/// Footer help button height (32px from Figma spec line 2347)
pub const FOOTER_HELP_BUTTON_HEIGHT: f32 = 32.0;

// ============================================================================
// MENU BAR DIMENSIONS
// ============================================================================

/// Menu bar height (32px from header-left)
pub const MENU_BAR_HEIGHT: f32 = 32.0;

/// Menu item gap (4px from Figma spec line 342)
pub const MENU_ITEM_GAP: f32 = 4.0;

/// Menu item padding horizontal (8px from Figma spec line 367)
pub const MENU_ITEM_PADDING_H: f32 = 8.0;

/// Menu item padding vertical (8px from Figma spec line 367)
pub const MENU_ITEM_PADDING_V: f32 = 8.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screen_dimensions_match_figma() {
        assert_eq!(SCREEN_WIDTH, 1440.0, "Screen width must be 1440px");
        assert_eq!(SCREEN_HEIGHT, 900.0, "Screen height must be 900px");
        assert_eq!(SCREEN_RADIUS, 16.0, "Screen radius must be 16px");
    }

    #[test]
    fn header_dimensions_match_figma() {
        assert_eq!(HEADER_HEIGHT, 48.0, "Header height must be 48px");
        assert_eq!(HEADER_GAP, 609.0, "Header gap must be 609px");
        assert_eq!(LOGO_SIZE, 32.0, "Logo size must be 32px");
    }

    #[test]
    fn sidebar_dimensions_match_figma() {
        assert_eq!(SIDEBAR_WIDTH, 40.0, "Sidebar width must be 40px");
        assert_eq!(
            SIDEBAR_CONTAINER_HEIGHT, 400.0,
            "Sidebar height must be 400px"
        );
        assert_eq!(SIDEBAR_BUTTON_SIZE, 32.0, "Button size must be 32px");
        assert_eq!(SIDEBAR_BUTTON_COUNT, 11, "Button count must be 11");
        assert_eq!(SIDEBAR_BUTTON_GAP, 4.0, "Button gap must be 4px");
    }

    #[test]
    fn workspace_dimensions_match_figma() {
        assert_eq!(WORKSPACE_WIDTH, 1384.0, "Workspace width must be 1384px");
        assert_eq!(WORKSPACE_HEIGHT, 804.0, "Workspace height must be 804px");
    }

    #[test]
    fn card_dimensions_match_figma() {
        assert_eq!(CARD_WIDTH, 220.0, "Card width must be 220px");
        assert_eq!(CARD_HEIGHT, 32.0, "Card height must be 32px");
        assert_eq!(CARD_GAP, 12.0, "Card gap must be 12px");
        assert_eq!(CARD_COUNT, 3, "Card count must be 3");
    }

    #[test]
    fn ai_input_dimensions_match_figma() {
        assert_eq!(AI_INPUT_WIDTH, 680.0, "AI input width must be 680px");
        assert_eq!(
            AI_INPUT_HEIGHT, 48.0,
            "AI input height must be 48px (type area only)"
        );
        assert_eq!(
            AI_INPUT_HEIGHT_WITH_ATTACHMENTS, 92.0,
            "AI input with attachments must be 92px"
        );
        assert_eq!(
            AI_ATTACHMENTS_HEIGHT, 44.0,
            "Attachments area height must be 44px"
        );
        assert_eq!(AI_TYPE_AREA_HEIGHT, 48.0, "Type area height must be 48px");
        assert_eq!(AI_BUTTON_ICON_SIZE, 28.0, "Button icon size must be 28px");
        assert_eq!(AI_ICON_SIZE, 16.0, "Icon size must be 16px");
    }

    #[test]
    fn footer_dimensions_match_figma() {
        assert_eq!(FOOTER_HEIGHT, 48.0, "Footer height must be 48px");
        assert_eq!(FOOTER_BUTTON_SIZE, 32.0, "Footer button size must be 32px");
        assert_eq!(
            FOOTER_HELP_BUTTON_WIDTH, 176.0,
            "Help button width must be 176px"
        );
    }

    #[test]
    fn layout_calculations_correct() {
        // Verify header + workspace + footer = screen height (no overlap)
        // Actually workspace is inside main, but let's verify the math
        let header_bottom = HEADER_HEIGHT;
        let footer_top = SCREEN_HEIGHT - FOOTER_HEIGHT;
        let available_for_workspace = footer_top - header_bottom;
        assert_eq!(
            available_for_workspace, 804.0,
            "Available workspace height should be 804px"
        );
    }

    #[test]
    fn title_font_size_matches_figma() {
        assert_eq!(TITLE_FONT_SIZE, 28.0, "Title font size must be 28px");
    }

    #[test]
    fn pro_badge_dimensions_match_figma() {
        assert_eq!(PRO_BADGE_WIDTH, 32.0, "PRO badge width must be 32px");
        assert_eq!(PRO_BADGE_HEIGHT, 16.0, "PRO badge height must be 16px");
    }

    #[test]
    fn ai_banner_height_matches_figma() {
        assert_eq!(AI_BANNER_HEIGHT, 64.0, "AI banner height must be 64px");
    }
}
