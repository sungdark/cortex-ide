//! Footer icons - navigation and actions
//!
//! Chevron icons use 16x16 viewBox, fill-based design (from Figma).
//! Other icons use 20x20 viewBox, stroke-based design.

/// Chevron left icon
pub const CHEVRON_LEFT: &str = include_str!("../../assets/icons/footer/chevron-left.svg");

/// Chevron right icon
pub const CHEVRON_RIGHT: &str = include_str!("../../assets/icons/footer/chevron-right.svg");

/// Info/warning icon (circle with exclamation point) - from Figma
pub const INFO: &str = include_str!("../../assets/icons/footer/info.svg");

/// Git branch icon - from Figma
pub const GIT_BRANCH: &str = include_str!("../../assets/icons/footer/git-branch.svg");

/// Terminal icon (prompt with underscore) - from Figma
pub const TERMINAL: &str = include_str!("../../assets/icons/footer/terminal.svg");

/// Settings/gear icon
pub const PLUS: &str = include_str!("../../assets/icons/footer/plus.svg");

/// Settings/gear icon
pub const SETTINGS: &str = include_str!("../../assets/icons/footer/settings.svg");

/// All footer icon names for iteration
pub const ALL: &[(&str, &str)] = &[
    ("chevron-left", CHEVRON_LEFT),
    ("chevron-right", CHEVRON_RIGHT),
    ("info", INFO),
    ("git-branch", GIT_BRANCH),
    ("terminal", TERMINAL),
    ("plus", PLUS),
    ("settings", SETTINGS),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn footer_icon_count() {
        assert_eq!(ALL.len(), 7);
    }

    #[test]
    fn chevron_icons_fill_based() {
        // Chevrons are fill-based from Figma (16x16)
        assert!(CHEVRON_LEFT.contains("viewBox=\"0 0 16 16\""));
        assert!(CHEVRON_RIGHT.contains("viewBox=\"0 0 16 16\""));
        assert!(CHEVRON_LEFT.contains("fill=\"currentColor\""));
        assert!(CHEVRON_RIGHT.contains("fill=\"currentColor\""));
    }

    #[test]
    fn figma_icons_fill_based() {
        // Figma icons (info, git-branch, terminal) are fill-based (16x16)
        for (name, svg) in &[
            ("info", INFO),
            ("git-branch", GIT_BRANCH),
            ("terminal", TERMINAL),
        ] {
            assert!(
                svg.contains("viewBox=\"0 0 16 16\""),
                "{} should have 16x16 viewBox",
                name
            );
            assert!(
                svg.contains("fill=\"currentColor\""),
                "{} should use fill currentColor",
                name
            );
        }
    }

    #[test]
    fn other_footer_icons_stroke_based() {
        // Other footer icons remain stroke-based (20x20)
        for (_name, svg) in &[("plus", PLUS), ("settings", SETTINGS)] {
            assert!(svg.contains("viewBox=\"0 0 20 20\""));
            assert!(svg.contains("stroke=\"currentColor\""));
        }
    }
}
