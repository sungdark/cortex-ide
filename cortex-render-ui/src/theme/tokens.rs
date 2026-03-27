use iced::Color;

pub const BG_PRIMARY: &str = "#141415";
pub const BG_SURFACE: &str = "#1C1C1D";
pub const BG_ELEVATED: &str = "#252628";
pub const BG_SEGMENT: &str = "#1A1B1F";

pub const ACCENT_BLUE: &str = "#2A7CE6";
pub const ACCENT_LIME: &str = "#B2FF22";

/// Parse a hex color string to a Color.
/// In Iced 0.14, Color::parse was removed, so we implement our own.
pub fn parse_color(hex: &str) -> Color {
    let hex = hex.strip_prefix('#').unwrap_or(hex);
    if hex.len() >= 6 {
        let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0);
        let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0);
        let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0);
        Color::from_rgb8(r, g, b)
    } else {
        Color::BLACK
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

// Button state colors (from Figma VariableIDs)
pub const ACCENT_PURPLE: &str = "#8A38F5";
pub const ACCENT_LIME_HOVER: &str = "#6C8A2C";
pub const ACCENT_LIME_DISABLED: &str = "#314214";

pub const TEXT_PRIMARY: &str = "#FCFCFC";
pub const TEXT_SECONDARY: &str = "#8C8D8F";
pub const TEXT_INPUT: &str = "#E9E9EA";

pub const BORDER_DEFAULT: &str = "#2E2F31";
pub const BORDER_HOVER: &str = "#3C3D40";
pub const BORDER_ALT: &str = "#4C4C4D";

pub const ICON_DEFAULT: &str = "#8C8D8F";
pub const ICON_SELECTED: &str = "#FCFCFC";
pub const ICON_ACTION: &str = "#FFFFFF";

pub const SPACE_2: f32 = 2.0;
pub const SPACE_4: f32 = 4.0;
pub const SPACE_8: f32 = 8.0;
pub const SPACE_12: f32 = 12.0;
pub const SPACE_16: f32 = 16.0;
pub const SPACE_20: f32 = 20.0;
pub const SPACE_44: f32 = 44.0;

pub const RADIUS_4: f32 = 4.0;
pub const RADIUS_6: f32 = 6.0;
pub const RADIUS_8: f32 = 8.0;
pub const RADIUS_10: f32 = 10.0;
pub const RADIUS_12: f32 = 12.0;

pub const LOGO_SIZE: u16 = 40;
pub const TOGGLE_HEIGHT: u16 = 32;
pub const TOGGLE_SEGMENT_WIDTH: u16 = 46;
pub const HEADER_HEIGHT: u16 = 56;
pub const ICON_BUTTON_SIZE: u16 = 24;

pub const CHAT_INPUT_WIDTH: u16 = 359;
pub const SEND_BUTTON_SIZE: u16 = 24;
pub const VIBE_SIDEBAR_WIDTH: u16 = 326;
pub const VIBE_SIDEBAR_HEIGHT: u16 = 831;
pub const TERMINAL_PANEL_WIDTH: u16 = 419;
pub const TERMINAL_PANEL_HEIGHT: u16 = 186;

pub const SIDEBAR_CONTAINER_WIDTH: f32 = 40.0;
pub const SIDEBAR_CONTAINER_HEIGHT: f32 = 480.0;
pub const SIDEBAR_ITEM_SIZE: f32 = 32.0;
pub const SIDEBAR_ITEM_SPACING: f32 = 8.0;
pub const SIDEBAR_ICON_SIZE: f32 = 20.0;

pub const CHAT_BUBBLE_BG: &str = "#2E2F31";
pub const SEND_BUTTON_BG: &str = "#FCFCFC";
pub const SEND_BUTTON_BORDER: &str = "rgba(255,255,255,0.16)";

pub const RADIUS_16: f32 = 16.0;
pub const RADIUS_24: f32 = 24.0;

pub const SPACE_10: f32 = 10.0;
pub const SPACE_24: f32 = 24.0;
pub const SPACE_32: f32 = 32.0;
pub const SPACE_40: f32 = 40.0;

pub const FONT_SIZE_CODE: f32 = 12.0;
pub const FONT_SIZE_BODY: f32 = 14.0;
pub const FONT_SIZE_BODY_LARGE: f32 = 16.0;
pub const FONT_SIZE_HEADING: f32 = 18.0;

pub const FONT_SIZE_CAPTION: f32 = 12.0;
pub const FONT_SIZE_BODY_COMPACT: f32 = 13.0;

// =============================================================================
// EDITOR DIMENSIONS (from Figma specs)
// =============================================================================

/// Tab height in pixels - exact from Figma
pub const TAB_HEIGHT: f32 = 32.0;

/// Tab horizontal padding
pub const TAB_PADDING: f32 = 8.0;

/// Active tab border width
pub const ACTIVE_TAB_BORDER_WIDTH: f32 = 2.0;

/// Close button size in tabs
pub const CLOSE_BUTTON_SIZE: f32 = 14.0;

/// Gutter width for line numbers
pub const GUTTER_WIDTH: f32 = 60.0;

/// Minimap width
pub const MINIMAP_WIDTH: f32 = 100.0;

/// Line height in editor
pub const LINE_HEIGHT: f32 = 18.0;

/// Font size for code
pub const CODE_FONT_SIZE: f32 = 14.0;

/// Fold indicator width in gutter
pub const FOLD_INDICATOR_WIDTH: f32 = 12.0;

/// Minimap character width
pub const MINIMAP_CHAR_WIDTH: f32 = 3.0;

/// Minimap min character height
pub const MINIMAP_MIN_CHAR_HEIGHT: f32 = 2.0;

// =============================================================================
// EDITOR COLORS (from Figma specs)
// =============================================================================

/// Active tab background - exact Figma
pub const TAB_BG_ACTIVE: &str = "#252628";

/// Tab hover background
pub const TAB_BG_HOVER: &str = "#1C1C1D";

/// Active tab indicator color
pub const TAB_INDICATOR_COLOR: &str = "#2A7CE6";

/// Current line highlight background
pub const CURRENT_LINE_BG: &str = "rgba(178,255,34,0.15)";

/// Line number color
pub const LINE_NUMBER_COLOR: &str = "#8C8D8F";

/// Active line number color
pub const LINE_NUMBER_ACTIVE_COLOR: &str = "#FCFCFC";

/// Minimap background
pub const MINIMAP_BG: &str = "rgba(30,31,33,0.5)";

/// Minimap viewport highlight
pub const MINIMAP_VIEWPORT_BG: &str = "rgba(178,255,34,0.15)";

/// Breakpoint color
pub const BREAKPOINT_COLOR: &str = "#EF4444";

/// Editor content area background
pub const EDITOR_BG: &str = "#141415";

// =============================================================================
// TERMINAL COLORS (from Figma specs)
// =============================================================================

/// Terminal background - deep black for contrast
pub const TERMINAL_BG: &str = "#0D0D0D";

/// Terminal primary text color
pub const TERMINAL_TEXT: &str = "#E9E9EA";

/// Terminal muted/dimmed text color
pub const TERMINAL_TEXT_MUTED: &str = "#6B6C6E";

/// Terminal cursor color (accent)
pub const TERMINAL_CURSOR: &str = "#ACC833";

/// Terminal selection highlight
pub const TERMINAL_SELECTION: &str = "rgba(172,200,51,0.25)";

/// Terminal scrollbar track background
pub const TERMINAL_SCROLLBAR_TRACK: &str = "#1C1C1D";

/// Terminal scrollbar thumb color
pub const TERMINAL_SCROLLBAR_THUMB: &str = "#3C3D40";

/// Terminal container border color
pub const TERMINAL_BORDER: &str = "#2E2F31";

/// Terminal title bar background
pub const TERMINAL_TITLEBAR_BG: &str = "#1C1C1D";

/// Terminal accent for ANSI colors
pub const TERMINAL_GREEN: &str = "#ACC833";
pub const TERMINAL_RED: &str = "#EF4444";
pub const TERMINAL_YELLOW: &str = "#FBBF24";
pub const TERMINAL_BLUE: &str = "#3B82F6";
pub const TERMINAL_MAGENTA: &str = "#EC4899";
pub const TERMINAL_CYAN: &str = "#22D3EE";
pub const TERMINAL_WHITE: &str = "#FCFCFC";

// Terminal specific spacing
pub const TERMINAL_PADDING: u16 = 12;
pub const TERMINAL_LINE_HEIGHT: f32 = 20.0;
pub const TERMINAL_SCROLLBAR_WIDTH: u16 = 8;
pub const TERMINAL_TITLEBAR_HEIGHT: u16 = 32;

// =============================================================================
// VIBE SCREEN DIMENSIONS (from Figma node 262:7668)
// =============================================================================

/// Vibe screen width - exact from Figma
pub const VIBE_SCREEN_WIDTH: u16 = 1543;

/// Vibe screen height - exact from Figma
pub const VIBE_SCREEN_HEIGHT: u16 = 929;

/// Vibe screen background color
pub const VIBE_SCREEN_BG: &str = "#141415";

/// Vibe screen border color
pub const VIBE_SCREEN_BORDER: &str = "#2E2F31";

/// Vibe screen corner radius
pub const VIBE_SCREEN_RADIUS: f32 = 24.0;

/// Vibe header height
pub const VIBE_HEADER_HEIGHT: u16 = 56;

/// Vibe content area height
pub const VIBE_CONTENT_HEIGHT: u16 = 831;

/// Vibe footer height
pub const VIBE_FOOTER_HEIGHT: u16 = 42;

/// Vibe drop shadow color (rgba(38,36,37,0.38))
pub const VIBE_DROP_SHADOW_COLOR: &str = "rgba(38,36,37,0.38)";

/// Vibe drop shadow offset Y
pub const VIBE_DROP_SHADOW_OFFSET_Y: f32 = 4.0;

/// Vibe drop shadow blur radius
pub const VIBE_DROP_SHADOW_BLUR: f32 = 26.0;

/// Vibe inner shadow color (rgba(25,23,24,0.2))
pub const VIBE_INNER_SHADOW_COLOR: &str = "rgba(25,23,24,0.2)";

/// Vibe inner shadow blur radius
pub const VIBE_INNER_SHADOW_BLUR: f32 = 13.1;

// =============================================================================
// SOURCE CONTROL PANEL DIMENSIONS (from Figma node 262:5945)
// =============================================================================

/// Source control panel width - exact from Figma
pub const SOURCE_CONTROL_PANEL_WIDTH: f32 = 1543.0;

/// Source control panel height - exact from Figma
pub const SOURCE_CONTROL_PANEL_HEIGHT: f32 = 929.0;

/// Source control header height
pub const SOURCE_CONTROL_HEADER_HEIGHT: f32 = 56.0;

/// Source control sidebar width
pub const SOURCE_CONTROL_SIDEBAR_WIDTH: f32 = 40.0;

/// Empty state illustration size
pub const EMPTY_STATE_ICON_SIZE: f32 = 64.0;

// =============================================================================
// MODEL SELECTOR DIMENSIONS (from Figma node 2522:78629)
// =============================================================================

/// Model selector container width - exact from Figma
pub const MODEL_SELECTOR_WIDTH: u16 = 280;

/// Model selector container height
pub const MODEL_SELECTOR_HEIGHT: u16 = 400;

/// Category tab height - exact from Figma (32px)
pub const MODEL_SELECTOR_TAB_HEIGHT: u16 = 32;

/// Reasoning level slider width - exact from Figma (200px)
pub const MODEL_SELECTOR_SLIDER_WIDTH: u16 = 200;

/// Model selector dropdown width (from Figma: 300px)
pub const MODEL_SELECTOR_DROPDOWN_WIDTH: u16 = 300;

/// Model selector item height - exact from Figma (32px)
pub const MODEL_SELECTOR_ITEM_HEIGHT: u16 = 32;

/// Model icon size - exact from Figma (16x16)
pub const MODEL_ICON_SIZE: u16 = 16;

// =============================================================================
// MODAL/POPUP DIMENSIONS
// =============================================================================

/// Default modal width in pixels
pub const MODAL_DEFAULT_WIDTH: f32 = 400.0;

/// Modal padding in pixels
pub const MODAL_PADDING: f32 = 24.0;

/// Modal title height in pixels
pub const MODAL_TITLE_HEIGHT: f32 = 24.0;

/// Modal action button height in pixels
pub const MODAL_ACTION_HEIGHT: f32 = 40.0;

/// Modal action button spacing in pixels
pub const MODAL_ACTION_SPACING: f32 = 12.0;

/// Modal backdrop color (semi-transparent black)
pub const MODAL_BACKDROP_COLOR: &str = "rgba(0,0,0,0.5)";

/// Modal destructive action color (reuses TERMINAL_RED)
pub const MODAL_DESTRUCTIVE_COLOR: &str = "#EF4444";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_colors_valid() {
        assert!(BG_PRIMARY.starts_with('#'));
        assert!(ACCENT_BLUE.starts_with('#'));
        assert!(TEXT_PRIMARY.starts_with('#'));
        assert!(ACCENT_PURPLE.starts_with('#'));
    }

    #[test]
    fn tokens_spacing_positive() {
        assert!(SPACE_2 > 0.0);
        assert!(SPACE_44 > SPACE_20);
    }

    #[test]
    fn tokens_radius_ordered() {
        assert!(RADIUS_4 < RADIUS_6);
        assert!(RADIUS_6 < RADIUS_8);
        assert!(RADIUS_10 < RADIUS_12);
    }

    #[test]
    fn chat_input_width_matches_figma() {
        assert_eq!(CHAT_INPUT_WIDTH, 359, "Chat input must be 359px wide");
    }

    #[test]
    fn send_button_size_matches_figma() {
        assert_eq!(SEND_BUTTON_SIZE, 24, "Send button must be 24x24px");
    }

    #[test]
    fn vibe_sidebar_dimensions_match_figma() {
        assert_eq!(VIBE_SIDEBAR_WIDTH, 326, "Vibe sidebar width must be 326px");
        assert_eq!(
            VIBE_SIDEBAR_HEIGHT, 831,
            "Vibe sidebar height must be 831px"
        );
    }

    #[test]
    fn terminal_dimensions_match_figma() {
        assert_eq!(TERMINAL_PANEL_WIDTH, 419, "Terminal width must be 419px");
        assert_eq!(TERMINAL_PANEL_HEIGHT, 186, "Terminal height must be 186px");
    }

    #[test]
    fn sidebar_container_dimensions_match_figma() {
        assert_eq!(SIDEBAR_CONTAINER_WIDTH, 40.0, "Sidebar width must be 40px");
        assert_eq!(
            SIDEBAR_CONTAINER_HEIGHT, 480.0,
            "Sidebar height must be 480px"
        );
    }

    #[test]
    fn sidebar_item_spacing_matches_figma() {
        assert_eq!(SIDEBAR_ITEM_SPACING, 8.0, "Item spacing must be 8px");
    }

    #[test]
    fn sidebar_icon_size_matches_figma() {
        assert_eq!(SIDEBAR_ICON_SIZE, 20.0, "Icon size must be 20px");
    }

    #[test]
    fn chat_colors_valid() {
        assert!(CHAT_BUBBLE_BG.starts_with('#'));
        assert!(SEND_BUTTON_BG.starts_with('#'));
        assert!(SEND_BUTTON_BORDER.starts_with("rgba"));
    }

    #[test]
    fn vibe_screen_dimensions_match_figma() {
        assert_eq!(VIBE_SCREEN_WIDTH, 1543, "Vibe screen width must be 1543px");
        assert_eq!(VIBE_SCREEN_HEIGHT, 929, "Vibe screen height must be 929px");
        assert_eq!(VIBE_SCREEN_RADIUS, 24.0, "Vibe screen radius must be 24px");
    }

    #[test]
    fn vibe_screen_colors_match_figma() {
        assert_eq!(
            VIBE_SCREEN_BG, "#141415",
            "Vibe screen background must be #141415"
        );
        assert_eq!(
            VIBE_SCREEN_BORDER, "#2E2F31",
            "Vibe screen border must be #2E2F31"
        );
    }

    #[test]
    fn vibe_screen_layout_heights_match_figma() {
        let total = VIBE_HEADER_HEIGHT + VIBE_CONTENT_HEIGHT + VIBE_FOOTER_HEIGHT;
        assert_eq!(
            total, VIBE_SCREEN_HEIGHT,
            "Header + Content + Footer must equal screen height"
        );
        assert_eq!(VIBE_HEADER_HEIGHT, 56, "Header must be 56px");
        assert_eq!(VIBE_CONTENT_HEIGHT, 831, "Content must be 831px");
        assert_eq!(VIBE_FOOTER_HEIGHT, 42, "Footer must be 42px");
    }

    #[test]
    fn vibe_shadow_colors_format() {
        assert!(
            VIBE_DROP_SHADOW_COLOR.starts_with("rgba"),
            "Drop shadow must be rgba format"
        );
        assert!(
            VIBE_INNER_SHADOW_COLOR.starts_with("rgba"),
            "Inner shadow must be rgba format"
        );
        assert!(
            VIBE_DROP_SHADOW_COLOR.contains("0.38"),
            "Drop shadow alpha must be 0.38"
        );
        assert!(
            VIBE_INNER_SHADOW_COLOR.contains("0.2"),
            "Inner shadow alpha must be 0.2"
        );
    }

    #[test]
    fn vibe_shadow_params_match_figma() {
        assert_eq!(
            VIBE_DROP_SHADOW_OFFSET_Y, 4.0,
            "Drop shadow offset Y must be 4px"
        );
        assert_eq!(VIBE_DROP_SHADOW_BLUR, 26.0, "Drop shadow blur must be 26px");
        assert_eq!(
            VIBE_INNER_SHADOW_BLUR, 13.1,
            "Inner shadow blur must be 13.1px"
        );
    }
}
