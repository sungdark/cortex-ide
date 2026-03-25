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

pub mod footer;
pub mod header;
pub mod sidebar;

// Re-export all icons at module level for convenience
pub use footer::{CHEVRON_LEFT, CHEVRON_RIGHT, PLUS, SETTINGS};
pub use header::{CHEVRON_DOWN, CONFIG, MAXIMIZE, MINUS, X};
pub use sidebar::{
    ACCOUNT, BOOK, BRUSH, FOLDER, GIT, GRID, HOME, MAP, PLAY, PLUGINS, SEARCH, USERS,
};

/// Total count of all icons across modules
pub const TOTAL_ICONS: usize = 21; // 12 sidebar + 5 header + 4 footer

#[cfg(test)]
mod tests {
    use super::*;

    /// Test that all icons can be loaded and parsed
    #[test]
    fn icons_all_load() {
        let mut count = 0usize;

        // Check sidebar icons
        for (name, svg) in sidebar::ALL {
            assert!(
                svg.starts_with("<svg"),
                "Sidebar icon '{}' should start with <svg>",
                name
            );
            count += 1;
        }

        // Check header icons
        for (name, svg) in header::ALL {
            assert!(
                svg.starts_with("<svg"),
                "Header icon '{}' should start with <svg>",
                name
            );
            count += 1;
        }

        // Check footer icons
        for (name, svg) in footer::ALL {
            assert!(
                svg.starts_with("<svg"),
                "Footer icon '{}' should start with <svg>",
                name
            );
            count += 1;
        }

        assert_eq!(count, TOTAL_ICONS, "Total icon count mismatch");
    }

    /// Verify all icons have stroke-based styling (not fill)
    #[test]
    fn icons_are_stroke_based() {
        let all_icons: Vec<&(&str, &str)> = sidebar::ALL
            .iter()
            .chain(header::ALL.iter())
            .chain(footer::ALL.iter())
            .collect();

        for (name, svg) in all_icons {
            // Should have stroke attribute
            assert!(
                svg.contains("stroke="),
                "Icon '{}' should use stroke (stroke-based design)",
                name
            );
            // Should not have fill (except "none")
            if svg.contains("fill=") {
                assert!(
                    svg.contains("fill=\"none\""),
                    "Icon '{}' should not have fill (except 'none')",
                    name
                );
            }
        }
    }

    /// Verify consistent icon styling
    #[test]
    fn icons_have_consistent_styling() {
        let all_icons: Vec<&(&str, &str)> = sidebar::ALL
            .iter()
            .chain(header::ALL.iter())
            .chain(footer::ALL.iter())
            .collect();

        for (name, svg) in all_icons {
            // Check for consistent stroke-width
            assert!(
                svg.contains("stroke-width=\"1.5\""),
                "Icon '{}' should have stroke-width=\"1.5\"",
                name
            );
            // Check for rounded linecap
            assert!(
                svg.contains("stroke-linecap=\"round\""),
                "Icon '{}' should have stroke-linecap=\"round\"",
                name
            );
            // Check for rounded linejoin
            assert!(
                svg.contains("stroke-linejoin=\"round\""),
                "Icon '{}' should have stroke-linejoin=\"round\"",
                name
            );
        }
    }
}
