//! Icon system for Cortex Iced GUI
//!
//! All icons are stroke-based SVGs embedded as `const &str`.
//! Colors are applied at render time via CSS `currentColor`.
//!
//! # Icon Structure
//! - ViewBox: 20x20 pixels
//! - Stroke-width: 1.5
//! - Stroke-linecap: round
//! - Stroke-linejoin: round
//!
//! # Usage
//! ```ignore
//! use crate::icons::sidebar::HOME;
//! use crate::icons::header::CONFIG;
//!
//! // Icons are SVG strings, render with iced::widget::svg
//! let icon = iced::widget::svg::Svg::new(iced::widget::svg::Handle::from_memory(
//!     HOME.as_bytes()
//! ));
//! ```

pub mod ai;
pub mod brand;
pub mod footer;
pub mod header;
pub mod sidebar;

pub const CORTEX_LOGO: &[u8] = include_bytes!("../../assets/logo.png");

// Re-export all icons at module level for convenience
pub use ai::{SEND_CIRCLE, SPARKLES};
pub use brand::GITHUB;
pub use footer::{CHEVRON_LEFT, CHEVRON_RIGHT, GIT_BRANCH, INFO, PLUS, SETTINGS, TERMINAL};
pub use header::{ARROW_RIGHT, CHEVRON_DOWN, CONFIG, MAXIMIZE, MINUS, PAPERCLIP, X};
pub use sidebar::{
    ACCOUNT, ACCOUNT_SVG, AI, BRUSH, DEBUG, DOWNLOAD, EXPLORER, EXTENSIONS, FEEDBACK, FILE, FOLDER,
    GIT, GIT_SVG, GRID, HELP, HOME, MAP, PLAY, PLUGINS, SEARCH, SEARCH_SVG, USERS,
};

/// Total count of all icons across modules
pub const TOTAL_ICONS: usize = 37; // 14 sidebar + 13 header + 7 footer + 1 brand + 2 ai

/// Icons that use fill-based design from Figma (16x16 viewBox, no stroke)
/// All sidebar icons and footer chevrons/info/terminal/git-branch are fill-based.
/// Window control 16x16 icons use stroke-based design but without standard stroke-linejoin.
const FILL_BASED_ICONS: &[&str] = &[
    // Sidebar icons - all fill-based 16x16
    "home",
    "folder",
    "search",
    "git",
    "play",
    "plugins",
    "users",
    "grid",
    "book",
    "map",
    "brush",
    "account",
    "file",
    "download",
    "layout-panel",
    "layout-split",
    "layout-fullscreen",
    "minimize-16",
    "copy-16",
    "close-16",
    // Header icons - chevron-down is fill-based
    "chevron-down",
    // Footer icons - fill-based from Figma
    "chevron-left",
    "chevron-right",
    "info",
    "git-branch",
    "terminal",
];

#[cfg(test)]
mod tests {
    use super::*;

    /// Test that all icons can be loaded and parsed
    #[test]
    fn icons_all_load() {
        let mut count = 0usize;

        // Check sidebar icons
        for (name, svg) in sidebar::SVG_ALL {
            assert!(
                svg.starts_with("<svg"),
                "Sidebar icon '{}' should start with <svg",
                name
            );
            count += 1;
        }

        // Check header icons
        for (name, svg) in header::ALL {
            assert!(
                svg.starts_with("<svg"),
                "Header icon '{}' should start with <svg",
                name
            );
            count += 1;
        }

        // Check footer icons
        for (name, svg) in footer::ALL {
            assert!(
                svg.starts_with("<svg"),
                "Footer icon '{}' should start with <svg",
                name
            );
            count += 1;
        }

        // Check brand icons
        for (name, svg) in brand::ALL {
            assert!(
                svg.starts_with("<svg"),
                "Brand icon '{}' should start with <svg",
                name
            );
            count += 1;
        }

        // Check ai icons
        for (name, svg) in ai::ALL {
            assert!(
                svg.starts_with("<svg"),
                "AI icon '{}' should start with <svg",
                name
            );
            count += 1;
        }

        assert_eq!(count, TOTAL_ICONS, "Total icon count mismatch");
    }

    /// Verify all icons have stroke-based styling (not fill)
    /// Note: Fill-based icons use Figma design (16x16 viewBox, fill="currentColor")
    #[test]
    fn icons_are_stroke_based() {
        let all_icons: Vec<&(&str, &str)> = sidebar::SVG_ALL
            .iter()
            .chain(header::ALL.iter())
            .chain(footer::ALL.iter())
            .chain(brand::ALL.iter())
            .chain(ai::ALL.iter())
            .collect();

        for (name, svg) in all_icons {
            // Skip fill-based icons - they use fill-based design from Figma
            if FILL_BASED_ICONS.contains(name) {
                continue;
            }
            // Should have stroke attribute
            assert!(
                svg.contains("stroke="),
                "Icon '{}' should use stroke (stroke-based design)",
                name
            );
            // Should not have fill (except "none" or "currentColor" for brand icons)
            if svg.contains("fill=") {
                assert!(
                    svg.contains("fill=\"none\"") || svg.contains("fill=\"currentColor\""),
                    "Icon '{}' should not have fill (except 'none' or 'currentColor')",
                    name
                );
            }
        }
    }

    /// Verify consistent icon styling
    /// Note: Fill-based icons use Figma design (16x16 viewBox, fill="currentColor")
    #[test]
    fn icons_have_consistent_styling() {
        let all_icons: Vec<&(&str, &str)> = sidebar::SVG_ALL
            .iter()
            .chain(header::ALL.iter())
            .chain(footer::ALL.iter())
            .chain(brand::ALL.iter())
            .chain(ai::ALL.iter())
            .collect();

        for (name, svg) in all_icons {
            // Skip fill-based icons - they use fill-based design from Figma
            if FILL_BASED_ICONS.contains(name) {
                continue;
            }
            // Check for consistent stroke-width
            assert!(
                svg.contains("stroke-width=\"1.5\""),
                "Icon '{}' should have stroke-width=\"1.5\"",
                name
            );
            // Check for rounded linecap
            assert!(
                svg.contains("stroke-linecap=\"round\""),
                "Icon '{}' should have stroke-linecap=\"round'",
                name
            );
            // Check for rounded linejoin
            assert!(
                svg.contains("stroke-linejoin=\"round\""),
                "Icon '{}' should have stroke-linejoin=\"round'",
                name
            );
        }
    }
}
