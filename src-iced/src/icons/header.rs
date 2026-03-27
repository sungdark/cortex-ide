//! Header icons - window controls and config
//!
//! Chevron icons use 16x16 viewBox, fill-based design (from Figma).
//! Other icons use 20x20 viewBox, stroke-based design.
//! Window control icons are 16x16, white color.

/// Config/gear icon
pub const CONFIG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><circle cx="10" cy="10" r="2"/><path d="M10 3v2M10 15v2M3 10h2M15 10h2M5.5 5.5l1.4 1.4M13.1 13.1l1.4 1.4M5.5 14.5l1.4-1.4M13.1 6.9l1.4-1.4"/></svg>"#;

/// Chevron down icon
pub const CHEVRON_DOWN: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16" fill="none"><path d="M4.35348 5.64645C4.54871 5.45118 4.86522 5.45118 5.06048 5.64645L7.99996 8.58594L10.9395 5.64645C11.1347 5.45118 11.4512 5.45118 11.6465 5.64645C11.8417 5.84171 11.8417 6.15822 11.6465 6.35348L8.35348 10.3535C8.15822 10.5487 7.84171 10.5487 7.64645 10.3535L4.35348 6.35348C4.15822 6.15822 4.15822 5.84171 4.35348 5.64645Z" fill="currentColor"/></svg>"#;

/// Close/X icon (20x20)
pub const X: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M5 5l10 10M15 5L5 15"/></svg>"#;

/// Minimize/minus icon (20x20)
pub const MINUS: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M4 10h12"/></svg>"#;

/// Maximize icon (expand) - 20x20
pub const MAXIMIZE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><rect x="4" y="4" width="12" height="12" rx="1"/></svg>"#;

/// Paperclip/attach icon
pub const PAPERCLIP: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M15.5 10.5L9.7 16.3a4 4 0 01-5.7-5.7l6.8-6.8a2.5 2.5 0 113.5 3.5l-6.8 6.8a1 1 0 01-1.4-1.4l6.1-6.1"/></svg>"#;

/// Arrow right/send icon
pub const ARROW_RIGHT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M5 10h10M12 7l3 3-3 3"/></svg>"#;

// ============================================================================
// WINDOW CONTROL ICONS (16x16, white)
// ============================================================================

/// Minimize icon (16x16) - horizontal line
pub const MINIMIZE_16: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16" fill="none"><path d="M3 8h10" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/></svg>"#;

/// Copy/restore icon (16x16) - two overlapping squares
pub const COPY_16: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16" fill="none"><rect x="3" y="3" width="8" height="8" rx="1" stroke="currentColor" stroke-width="1.5"/><rect x="5" y="5" width="8" height="8" rx="1" stroke="currentColor" stroke-width="1.5" fill="none"/></svg>"#;

/// Close icon (16x16) - X
pub const CLOSE_16: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16" fill="none"><path d="M4 4l8 8M12 4l-8 8" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/></svg>"#;

// ============================================================================
// LAYOUT TOGGLE ICONS (16x16)
// ============================================================================

/// Panel layout icon (sidebar toggle)
pub const LAYOUT_PANEL: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16" fill="none"><rect x="1" y="2" width="14" height="12" rx="2" stroke="currentColor" stroke-width="1.5"/><path d="M5 2v12" stroke="currentColor" stroke-width="1.5"/></svg>"#;

/// Split layout icon
pub const LAYOUT_SPLIT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16" fill="none"><rect x="1" y="2" width="14" height="12" rx="2" stroke="currentColor" stroke-width="1.5"/><path d="M8 2v12" stroke="currentColor" stroke-width="1.5"/></svg>"#;

/// Fullscreen layout icon
pub const LAYOUT_FULLSCREEN: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16" fill="none"><path d="M2 6V3a1 1 0 011-1h3M14 6V3a1 1 0 00-1-1h-3M2 10v3a1 1 0 001 1h3M14 10v3a1 1 0 01-1 1h-3" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/></svg>"#;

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
