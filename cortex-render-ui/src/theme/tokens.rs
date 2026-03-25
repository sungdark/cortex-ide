pub const BG_PRIMARY: &str = "#141415";
pub const BG_SURFACE: &str = "#1C1C1D";
pub const BG_ELEVATED: &str = "#252628";
pub const BG_SEGMENT: &str = "#1A1B1F";

pub const ACCENT_BLUE: &str = "#266FCF";
pub const ACCENT_LIME: &str = "#B2FF22";

pub const TEXT_PRIMARY: &str = "#FCFCFC";
pub const TEXT_SECONDARY: &str = "#8C8D8F";
pub const TEXT_INPUT: &str = "#E9E9EA";

pub const BORDER_DEFAULT: &str = "#2E2F31";
pub const BORDER_HOVER: &str = "#3C3D40";
pub const BORDER_ALT: &str = "#4E4F54";

pub const ICON_DEFAULT: &str = "#8C8D8F";
pub const ICON_SELECTED: &str = "#FCFCFC";
pub const ICON_ACTION: &str = "#FFFFFF";

pub const SPACE_2: u16 = 2;
pub const SPACE_4: u16 = 4;
pub const SPACE_8: u16 = 8;
pub const SPACE_12: u16 = 12;
pub const SPACE_16: u16 = 16;
pub const SPACE_20: u16 = 20;
pub const SPACE_44: u16 = 44;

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

pub const SIDEBAR_CONTAINER_WIDTH: u16 = 32;
pub const SIDEBAR_CONTAINER_HEIGHT: u16 = 472;
pub const SIDEBAR_ITEM_SIZE: u16 = 32;
pub const SIDEBAR_ITEM_SPACING: u16 = 8;
pub const SIDEBAR_ICON_SIZE: u16 = 20;

pub const CHAT_BUBBLE_BG: &str = "#2E2F31";
pub const SEND_BUTTON_BG: &str = "#FCFCFC";
pub const SEND_BUTTON_BORDER: &str = "rgba(255,255,255,0.16)";

pub const RADIUS_16: f32 = 16.0;
pub const RADIUS_24: f32 = 24.0;

pub const SPACE_10: u16 = 10;
pub const SPACE_24: u16 = 24;
pub const SPACE_32: u16 = 32;
pub const SPACE_40: u16 = 40;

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
pub const TAB_INDICATOR_COLOR: &str = "#266FCF";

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_colors_valid() {
        assert!(BG_PRIMARY.starts_with('#'));
        assert!(ACCENT_BLUE.starts_with('#'));
        assert!(TEXT_PRIMARY.starts_with('#'));
    }

    #[test]
    fn tokens_spacing_positive() {
        assert!(SPACE_2 > 0);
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
        assert_eq!(SIDEBAR_CONTAINER_WIDTH, 32, "Sidebar width must be 32px");
        assert_eq!(
            SIDEBAR_CONTAINER_HEIGHT, 472,
            "Sidebar height must be 472px"
        );
    }

    #[test]
    fn sidebar_item_spacing_matches_figma() {
        assert_eq!(SIDEBAR_ITEM_SPACING, 8, "Item spacing must be 8px");
    }

    #[test]
    fn sidebar_icon_size_matches_figma() {
        assert_eq!(SIDEBAR_ICON_SIZE, 20, "Icon size must be 20px");
    }

    #[test]
    fn chat_colors_valid() {
        assert!(CHAT_BUBBLE_BG.starts_with('#'));
        assert!(SEND_BUTTON_BG.starts_with('#'));
        assert!(SEND_BUTTON_BORDER.starts_with("rgba"));
    }
}
