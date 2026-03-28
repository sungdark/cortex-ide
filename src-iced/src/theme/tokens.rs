//! Design tokens extracted from Figma specs.
//!
//! Source: Figma file `4hKtI49khKHjribAGpFUkW` (IDE)
//! All values are exact from Figma design specs.

// ============================================================================
// COLORS
// ============================================================================

/// Primary background color for main panels
pub const BG_PRIMARY: &str = "#141415";

/// Surface background for sidebar container, chat input, cards
pub const BG_SURFACE: &str = "#1C1C1D";

/// Elevated background for sidebar item hover/selected states
pub const BG_ELEVATED: &str = "#252528";

/// Segment background for toggle components
pub const BG_SEGMENT: &str = "#1A1B1F";

/// Card background color
pub const BG_CARD: &str = "#2A2A2A";

/// Primary accent color for active states (blue)
pub const ACCENT_BLUE: &str = "#266FCF";

/// Secondary accent color (lime) - primary brand accent
pub const ACCENT_LIME: &str = "#B1FF22";

/// Primary text color for labels and active content
pub const TEXT_PRIMARY: &str = "#FCFCFC";

/// Secondary text color for breadcrumbs, muted labels
pub const TEXT_SECONDARY: &str = "#8C8D8F";

/// Tertiary text color for very muted content
pub const TEXT_TERTIARY: &str = "#AFAFB1";

/// Input placeholder text color
pub const TEXT_INPUT: &str = "#E9E9EA";

/// Default border color for panels and dividers
pub const BORDER_DEFAULT: &str = "#2E2F31";

/// Border color for hover states and toggle borders
pub const BORDER_HOVER: &str = "#3C3C40";

/// Alternative border color for section dividers (terminal)
pub const BORDER_ALT: &str = "#4E4E54";

/// Dropdown border color
pub const BORDER_DROPDOWN: &str = "#4C4C4D";

/// Chat bubble background
pub const CHAT_BUBBLE_BG: &str = "#2E2F31";

/// Send button background
pub const SEND_BUTTON_BG: &str = "#FCFCFC";

/// Icon color in default state
pub const ICON_DEFAULT: &str = "#8C8D8F";

/// Icon color in selected state
pub const ICON_SELECTED: &str = "#FCFCFC";

/// Icon color for action buttons
pub const ICON_ACTION: &str = "#FFFFFF";

/// Text placeholder color for input fields
pub const TEXT_PLACEHOLDER: &str = "#6C6C6E";

/// Yellow accent color for PRO badges
pub const ACCENT_YELLOW: &str = "#F7E62D";

/// Purple accent color for sparkles/AI indicator
pub const ACCENT_PURPLE: &str = "#A78BFA";

/// Purple accent for focus states (input focus border)
pub const ACCENT_FOCUS: &str = "#8A38F5";

/// PRO badge text color (dark)
pub const PRO_TEXT_DARK: &str = "#1B1B1C";

/// Selection background color (VS Code style)
pub const SELECTION_BG: &str = "#264F78";

/// Hover background for window controls
pub const HOVER_BG: &str = "#3B3B3F";

/// Hover subtle fill (5% white)
pub const HOVER_SUBTLE: &str = "rgba(255,255,255,0.05)";

/// Overlay background
pub const OVERLAY_BG: &str = "rgba(255,255,255,0.11)";

/// Send button border
pub const SEND_BUTTON_BORDER: &str = "rgba(255,255,255,0.16)";

/// Tag background
pub const TAG_BG: &str = "rgba(252,252,252,0.08)";

/// Status badge background
pub const STATUS_BADGE_BG: &str = "rgba(141,95,42,0.22)";

/// Tab active badge
pub const TAB_ACTIVE_BADGE: &str = "rgba(148,145,255,0.15)";

// ============================================================================
// SPACING (in pixels, f32)
// ============================================================================

/// 2px spacing
pub const SPACE_2: f32 = 2.0;

/// 4px spacing
pub const SPACE_4: f32 = 4.0;

/// 8px spacing
pub const SPACE_8: f32 = 8.0;

/// 10px spacing
pub const SPACE_10: f32 = 10.0;

/// 12px spacing
pub const SPACE_12: f32 = 12.0;

/// 16px spacing
pub const SPACE_16: f32 = 16.0;

/// 20px spacing (header right section gap)
pub const SPACE_20: f32 = 20.0;

/// 24px spacing
pub const SPACE_24: f32 = 24.0;

/// 32px spacing
pub const SPACE_32: f32 = 32.0;

/// 40px spacing
pub const SPACE_40: f32 = 40.0;

/// 44px spacing
pub const SPACE_44: f32 = 44.0;

// ============================================================================
// BORDER RADIUS (in pixels, f32)
// ============================================================================

/// 4px radius - status badges, tags
pub const RADIUS_4: f32 = 4.0;

/// 6px radius - toggle inactive indicator corners
pub const RADIUS_6: f32 = 6.0;

/// 8px radius - sidebar items, model selector
pub const RADIUS_8: f32 = 8.0;

/// 10px radius - toggle active indicator corners
pub const RADIUS_10: f32 = 10.0;

/// 12px radius - sidebar container, logo, chat input, toggle outer
pub const RADIUS_12: f32 = 12.0;

/// 16px radius - chat send button, sidebar panel, main content panel, chat bubble, terminal
pub const RADIUS_16: f32 = 16.0;

/// 24px radius - main panel outer
pub const RADIUS_24: f32 = 24.0;

// ============================================================================
// DIMENSIONS (in pixels)
// ============================================================================

/// Full viewport width
pub const VIEWPORT_WIDTH: u16 = 1920;

/// Full viewport height
pub const VIEWPORT_HEIGHT: u16 = 1080;

/// Main panel width
pub const MAIN_PANEL_WIDTH: u16 = 1543;

/// Content area (file explorer/editor) height
pub const CONTENT_HEIGHT: f32 = 831.0;

/// Sidebar item size (both width and height)
pub const SIDEBAR_ITEM_SIZE: f32 = 32.0;

/// Sidebar container width (40px from Figma)
pub const SIDEBAR_CONTAINER_WIDTH: f32 = 40.0;

/// Sidebar container height (480px from Figma)
pub const SIDEBAR_CONTAINER_HEIGHT: f32 = 480.0;

/// Header height (48px from Figma Node 1182:27531)
pub const HEADER_HEIGHT: f32 = 48.0;

/// Footer height (48px from Figma Node 1125:18294)
pub const FOOTER_HEIGHT: f32 = 48.0;

/// Sidebar icon size
pub const ICON_SIZE: f32 = 20.0;

/// Logo container size (32px from Figma Node 1182:27531)
pub const LOGO_SIZE: f32 = 32.0;

/// Header tab height (32px - different from editor tabs which are 40px)
pub const HEADER_TAB_HEIGHT: f32 = 32.0;

/// Gap between Vibe/IDE toggle buttons (6px from Figma)
pub const HEADER_TOGGLE_GAP: f32 = 6.0;

/// DR Badge background color (purple)
pub const DR_BADGE_BG: &str = "#AE22FF";

/// DR Badge text color (white)
pub const DR_BADGE_TEXT: &str = "#FFFFFF";

/// DR Badge size (16x16 from Figma)
pub const DR_BADGE_SIZE: f32 = 16.0;

/// Toggle height
pub const TOGGLE_HEIGHT: f32 = 32.0;

/// Toggle segment width
pub const TOGGLE_SEGMENT_WIDTH: f32 = 46.0;

/// Icon button size (header)
pub const ICON_BUTTON_SIZE: f32 = 24.0;

/// Inner icon size for buttons
pub const INNER_ICON_SIZE: f32 = 16.0;

/// Send button size
pub const SEND_BUTTON_SIZE: u16 = 24;

/// Vibe chat sidebar width
pub const VIBE_SIDEBAR_WIDTH: u16 = 326;

/// Vibe left column width
pub const VIBE_LEFT_COLUMN_WIDTH: u16 = 738;

/// Terminal panel width
pub const TERMINAL_PANEL_WIDTH: u16 = 419;

/// Terminal panel height
pub const TERMINAL_PANEL_HEIGHT: u16 = 186;

/// Sidebar header height
pub const SIDEBAR_HEADER_HEIGHT: u16 = 48;

/// Main panel X offset from viewport left
pub const MAIN_PANEL_OFFSET_X: u16 = 189;

/// Main panel Y offset from viewport top
pub const MAIN_PANEL_OFFSET_Y: u16 = 75;

// ============================================================================
// TYPOGRAPHY
// ============================================================================

// Using Figtree to match Figma design and start_screen components
/// Font family for UI text
pub const FONT_FAMILY: &str = "Figtree";

/// Font family for code
pub const FONT_FAMILY_MONO: &str = "JetBrains Mono";

/// Font family for alternative UI (Inter is now fallback)
pub const FONT_FAMILY_ALT: &str = "Inter";

// Font sizes (in pixels)
pub const FONT_SIZE_CAPTION: f32 = 12.0;
pub const FONT_SIZE_BODY_COMPACT: f32 = 13.0;
pub const FONT_SIZE_CODE: f32 = 12.0;
pub const FONT_SIZE_BODY: f32 = 14.0;
pub const FONT_SIZE_BODY_LARGE: f32 = 16.0;
pub const FONT_SIZE_HEADING: f32 = 18.0;

// Font weights
pub const FONT_WEIGHT_REGULAR: u16 = 400;
pub const FONT_WEIGHT_MEDIUM: u16 = 500;

// ============================================================================
// SHADOWS
// ============================================================================

/// Main panel box shadow
pub const SHADOW_MAIN_PANEL: &str =
    "0px 4px 26px 15px rgba(38,36,37,0.38), inset 0px 0px 13.1px 6px rgba(26,24,25,0.2)";

// ============================================================================
// UTILITY FUNCTIONS
// ============================================================================

use iced::Color;

/// Parse a hex color string to an Iced Color.
///
/// Accepts hex strings like "#RRGGBB" or "#RGBA" or raw hex values.
/// Falls back to white if parsing fails.
pub fn parse_color(hex: &str) -> Color {
    let hex = hex.strip_prefix('#').unwrap_or(hex);
    if hex.len() >= 6 {
        let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0);
        let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0);
        let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0);
        Color::from_rgb8(r, g, b)
    } else {
        Color::WHITE
    }
}

/// Parse a hex color string with a fallback color.
pub fn parse_color_or(hex: &str, fallback: Color) -> Color {
    let hex = hex.strip_prefix('#').unwrap_or(hex);
    if hex.len() >= 6 {
        let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0);
        let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0);
        let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0);
        Color::from_rgb8(r, g, b)
    } else {
        fallback
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Test that all colors match exact Figma values
    #[test]
    fn tokens_colors_match() {
        // Background colors
        assert_eq!(BG_PRIMARY, "#141415", "BG_PRIMARY must match Figma");
        assert_eq!(BG_SURFACE, "#1C1C1D", "BG_SURFACE must match Figma");
        assert_eq!(BG_ELEVATED, "#252528", "BG_ELEVATED must match Figma");
        assert_eq!(BG_SEGMENT, "#1A1B1F", "BG_SEGMENT must match Figma");

        // Accent colors
        assert_eq!(ACCENT_BLUE, "#266FCF", "ACCENT_BLUE must match Figma");
        assert_eq!(ACCENT_LIME, "#B1FF22", "ACCENT_LIME must match Figma");

        // Text colors
        assert_eq!(TEXT_PRIMARY, "#FCFCFC", "TEXT_PRIMARY must match Figma");
        assert_eq!(TEXT_SECONDARY, "#8C8D8F", "TEXT_SECONDARY must match Figma");
        assert_eq!(TEXT_TERTIARY, "#AFAFB1", "TEXT_TERTIARY must match Figma");
        assert_eq!(TEXT_INPUT, "#E9E9EA", "TEXT_INPUT must match Figma");

        // Border colors
        assert_eq!(BORDER_DEFAULT, "#2E2F31", "BORDER_DEFAULT must match Figma");
        assert_eq!(BORDER_HOVER, "#3C3C40", "BORDER_HOVER must match Figma");
        assert_eq!(BORDER_ALT, "#4E4E54", "BORDER_ALT must match Figma");

        // Additional colors
        assert_eq!(CHAT_BUBBLE_BG, "#2E2F31", "CHAT_BUBBLE_BG must match Figma");
        assert_eq!(SEND_BUTTON_BG, "#FCFCFC", "SEND_BUTTON_BG must match Figma");
        assert_eq!(ICON_DEFAULT, "#8C8D8F", "ICON_DEFAULT must match Figma");
        assert_eq!(ICON_SELECTED, "#FCFCFC", "ICON_SELECTED must match Figma");
        assert_eq!(ICON_ACTION, "#FFFFFF", "ICON_ACTION must match Figma");
        assert_eq!(
            TEXT_PLACEHOLDER, "#6C6C6E",
            "TEXT_PLACEHOLDER must match Figma"
        );
        assert_eq!(ACCENT_YELLOW, "#F7E62D", "ACCENT_YELLOW must match Figma");
    }

    /// Test spacing values match Figma scale
    #[test]
    fn tokens_spacing_match() {
        assert_eq!(SPACE_2, 2.0, "SPACE_2 must be 2px");
        assert_eq!(SPACE_4, 4.0, "SPACE_4 must be 4px");
        assert_eq!(SPACE_8, 8.0, "SPACE_8 must be 8px");
        assert_eq!(SPACE_10, 10.0, "SPACE_10 must be 10px");
        assert_eq!(SPACE_12, 12.0, "SPACE_12 must be 12px");
        assert_eq!(SPACE_16, 16.0, "SPACE_16 must be 16px");
        assert_eq!(SPACE_20, 20.0, "SPACE_20 must be 20px");
        assert_eq!(SPACE_24, 24.0, "SPACE_24 must be 24px");
        assert_eq!(SPACE_32, 32.0, "SPACE_32 must be 32px");
        assert_eq!(SPACE_40, 40.0, "SPACE_40 must be 40px");
        assert_eq!(SPACE_44, 44.0, "SPACE_44 must be 44px");
    }

    /// Test border radius values match Figma
    #[test]
    fn tokens_radius_match() {
        assert_eq!(RADIUS_4, 4.0, "RADIUS_4 must be 4px");
        assert_eq!(RADIUS_6, 6.0, "RADIUS_6 must be 6px");
        assert_eq!(RADIUS_8, 8.0, "RADIUS_8 must be 8px");
        assert_eq!(RADIUS_10, 10.0, "RADIUS_10 must be 10px");
        assert_eq!(RADIUS_12, 12.0, "RADIUS_12 must be 12px");
        assert_eq!(RADIUS_16, 16.0, "RADIUS_16 must be 16px");
        assert_eq!(RADIUS_24, 24.0, "RADIUS_24 must be 24px");
    }

    /// Test dimension values match Figma
    #[test]
    fn tokens_dimensions_match() {
        assert_eq!(VIEWPORT_WIDTH, 1920, "VIEWPORT_WIDTH must match Figma");
        assert_eq!(VIEWPORT_HEIGHT, 1080, "VIEWPORT_HEIGHT must match Figma");
        assert_eq!(MAIN_PANEL_WIDTH, 1543, "MAIN_PANEL_WIDTH must match Figma");
        assert_eq!(CONTENT_HEIGHT, 831.0, "CONTENT_HEIGHT must match Figma");
        assert_eq!(
            SIDEBAR_ITEM_SIZE, 32.0,
            "SIDEBAR_ITEM_SIZE must match Figma"
        );
        assert_eq!(ICON_SIZE, 20.0, "ICON_SIZE must match Figma");
        assert_eq!(LOGO_SIZE, 32.0, "LOGO_SIZE must match Figma");
        assert_eq!(TOGGLE_HEIGHT, 32.0, "TOGGLE_HEIGHT must match Figma");
        assert_eq!(
            TOGGLE_SEGMENT_WIDTH, 46.0,
            "TOGGLE_SEGMENT_WIDTH must match Figma"
        );
        assert_eq!(ICON_BUTTON_SIZE, 24.0, "ICON_BUTTON_SIZE must match Figma");
        assert_eq!(INNER_ICON_SIZE, 16.0, "INNER_ICON_SIZE must match Figma");
        assert_eq!(SEND_BUTTON_SIZE, 24, "SEND_BUTTON_SIZE must match Figma");
    }

    /// Test typography values match Figma
    #[test]
    fn tokens_typography_match() {
        assert_eq!(FONT_FAMILY, "Figtree", "FONT_FAMILY must be Figtree");
        assert_eq!(
            FONT_FAMILY_MONO, "JetBrains Mono",
            "FONT_FAMILY_MONO must be JetBrains Mono"
        );
        assert_eq!(FONT_FAMILY_ALT, "Inter", "FONT_FAMILY_ALT must be Inter");

        assert_eq!(FONT_SIZE_CAPTION, 12.0, "FONT_SIZE_CAPTION must be 12px");
        assert_eq!(
            FONT_SIZE_BODY_COMPACT, 13.0,
            "FONT_SIZE_BODY_COMPACT must be 13px"
        );
        assert_eq!(FONT_SIZE_CODE, 12.0, "FONT_SIZE_CODE must be 12px");
        assert_eq!(FONT_SIZE_BODY, 14.0, "FONT_SIZE_BODY must be 14px");
        assert_eq!(
            FONT_SIZE_BODY_LARGE, 16.0,
            "FONT_SIZE_BODY_LARGE must be 16px"
        );
        assert_eq!(FONT_SIZE_HEADING, 18.0, "FONT_SIZE_HEADING must be 18px");

        assert_eq!(FONT_WEIGHT_REGULAR, 400, "FONT_WEIGHT_REGULAR must be 400");
        assert_eq!(FONT_WEIGHT_MEDIUM, 500, "FONT_WEIGHT_MEDIUM must be 500");
    }

    /// Verify spacing scale ordering
    #[test]
    fn spacing_scale_ordered() {
        assert!(SPACE_2 < SPACE_4);
        assert!(SPACE_4 < SPACE_8);
        assert!(SPACE_8 < SPACE_10);
        assert!(SPACE_10 < SPACE_12);
        assert!(SPACE_12 < SPACE_16);
        assert!(SPACE_16 < SPACE_20);
        assert!(SPACE_20 < SPACE_24);
        assert!(SPACE_24 < SPACE_32);
        assert!(SPACE_32 < SPACE_40);
        assert!(SPACE_40 < SPACE_44);
    }

    /// Verify radius scale ordering
    #[test]
    fn radius_scale_ordered() {
        assert!(RADIUS_4 < RADIUS_6);
        assert!(RADIUS_6 < RADIUS_8);
        assert!(RADIUS_8 < RADIUS_10);
        assert!(RADIUS_10 < RADIUS_12);
        assert!(RADIUS_12 < RADIUS_16);
        assert!(RADIUS_16 < RADIUS_24);
    }

    /// Test RGBA color formats are valid
    #[test]
    fn rgba_colors_valid_format() {
        // These should be valid rgba() format
        assert!(
            HOVER_SUBTLE.starts_with("rgba("),
            "HOVER_SUBTLE must use rgba format"
        );
        assert!(
            OVERLAY_BG.starts_with("rgba("),
            "OVERLAY_BG must use rgba format"
        );
        assert!(
            SEND_BUTTON_BORDER.starts_with("rgba("),
            "SEND_BUTTON_BORDER must use rgba format"
        );
        assert!(TAG_BG.starts_with("rgba("), "TAG_BG must use rgba format");
        assert!(
            STATUS_BADGE_BG.starts_with("rgba("),
            "STATUS_BADGE_BG must use rgba format"
        );
        assert!(
            TAB_ACTIVE_BADGE.starts_with("rgba("),
            "TAB_ACTIVE_BADGE must use rgba format"
        );
    }
}
