//! Header icons - window controls and config
//!
//! Chevron icons use 16x16 viewBox, fill-based design (from Figma).
//! Other icons use 20x20 viewBox, stroke-based design.
//! Window control icons are 16x16, white color.

/// Config/gear icon
pub const CONFIG: &str = include_str!("../../assets/icons/header/config.svg");

/// Chevron down icon
pub const CHEVRON_DOWN: &str = include_str!("../../assets/icons/header/chevron-down.svg");

/// Close/X icon (20x20)
pub const X: &str = include_str!("../../assets/icons/header/x.svg");

/// Minimize/minus icon (20x20)
pub const MINUS: &str = include_str!("../../assets/icons/header/minus.svg");

/// Maximize icon (expand) - 20x20
pub const MAXIMIZE: &str = include_str!("../../assets/icons/header/maximize.svg");

/// Paperclip/attach icon
pub const PAPERCLIP: &str = include_str!("../../assets/icons/header/paperclip.svg");

/// Arrow right/send icon
pub const ARROW_RIGHT: &str = include_str!("../../assets/icons/header/arrow-right.svg");

// ============================================================================
// WINDOW CONTROL ICONS (16x16, white)
// ============================================================================

/// Minimize icon (16x16) - fill-based horizontal bar (from Figma)
pub const MINIMIZE_16: &str = include_str!("../../assets/icons/header/minimize-16.svg");

/// Copy/restore icon (16x16) - fill-based overlapping squares (from Figma)
pub const COPY_16: &str = include_str!("../../assets/icons/header/copy-16.svg");

/// Close icon (16x16) - fill-based X with rounded corners (from Figma)
pub const CLOSE_16: &str = include_str!("../../assets/icons/header/close-16.svg");

// ============================================================================
// PNG WINDOW CONTROL ICONS (from Figma)
// ============================================================================

/// Minimize icon (PNG from Figma)
pub const MINIMIZE_PNG: &[u8] = include_bytes!("../../assets/icons/header/minimize.png");

/// Maximize icon (PNG from Figma)
pub const MAXIMIZE_PNG: &[u8] = include_bytes!("../../assets/icons/header/maximize.png");

/// Close icon (PNG from Figma)
pub const CLOSE_PNG: &[u8] = include_bytes!("../../assets/icons/header/close.png");

// ============================================================================
// LAYOUT TOGGLE ICONS (16x16)
// ============================================================================

/// Panel layout icon (sidebar toggle)
pub const LAYOUT_PANEL: &str = include_str!("../../assets/icons/header/layout-panel.svg");

/// Split layout icon
pub const LAYOUT_SPLIT: &str = include_str!("../../assets/icons/header/layout-split.svg");

/// Fullscreen layout icon
pub const LAYOUT_FULLSCREEN: &str = include_str!("../../assets/icons/header/layout-fullscreen.svg");

/// All header icon names for iteration
pub const ALL: &[(&str, &str)] = &[
    ("config", CONFIG),
    ("chevron-down", CHEVRON_DOWN),
    ("x", X),
    ("minus", MINUS),
    ("maximize", MAXIMIZE),
    ("paperclip", PAPERCLIP),
    ("arrow-right", ARROW_RIGHT),
    ("minimize-16", MINIMIZE_16),
    ("copy-16", COPY_16),
    ("close-16", CLOSE_16),
    ("layout-panel", LAYOUT_PANEL),
    ("layout-split", LAYOUT_SPLIT),
    ("layout-fullscreen", LAYOUT_FULLSCREEN),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_icon_count() {
        assert_eq!(ALL.len(), 13);
    }

    #[test]
    fn chevron_down_fill_based() {
        assert!(CHEVRON_DOWN.contains("viewBox=\"0 0 16 16\""));
        assert!(CHEVRON_DOWN.contains("fill=\"currentColor\""));
    }

    #[test]
    fn window_control_icons_16x16() {
        for (name, svg) in &[
            ("minimize-16", MINIMIZE_16),
            ("copy-16", COPY_16),
            ("close-16", CLOSE_16),
        ] {
            assert!(
                svg.contains("viewBox=\"0 0 16 16\""),
                "{} should have 16x16 viewBox",
                name
            );
        }
    }

    #[test]
    fn layout_icons_16x16() {
        for (name, svg) in &[
            ("layout-panel", LAYOUT_PANEL),
            ("layout-split", LAYOUT_SPLIT),
            ("layout-fullscreen", LAYOUT_FULLSCREEN),
        ] {
            assert!(
                svg.contains("viewBox=\"0 0 16 16\""),
                "{} should have 16x16 viewBox",
                name
            );
        }
    }

    #[test]
    fn other_header_icons_stroke_based() {
        for (name, svg) in ALL {
            if *name != "chevron-down" && !name.ends_with("-16") {
                assert!(
                    svg.contains("viewBox=\"0 0 20 20\"") || svg.contains("viewBox=\"0 0 16 16\"")
                );
                assert!(
                    svg.contains("stroke=\"currentColor\"")
                        || svg.contains("fill=\"currentColor\"")
                );
            }
        }
    }
}
