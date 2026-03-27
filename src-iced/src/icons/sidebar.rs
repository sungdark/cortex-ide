//! Sidebar icons - 14 icons for main navigation
//!
//! All icons use 16x16 viewBox, fill-based design converted from Figma 32x32.
//! Colors applied at render time via currentColor.

/// Home icon - dashboard/grid (dashboard as home base)
pub const HOME: &str = include_str!("../../assets/icons/sidebar/home.svg");

/// Folder icon - folder shape
pub const FOLDER: &str = include_str!("../../assets/icons/sidebar/folder.svg");

/// Search icon - magnifying glass
pub const SEARCH: &str = include_str!("../../assets/icons/sidebar/search.svg");

/// Git icon - git branching
pub const GIT: &str = include_str!("../../assets/icons/sidebar/git.svg");

/// Play icon - play/triangle
pub const PLAY: &str = include_str!("../../assets/icons/sidebar/play.svg");

/// Plugins icon - puzzle piece / extension package
pub const PLUGINS: &str = include_str!("../../assets/icons/sidebar/plugins.svg");

/// Users icon - people
pub const USERS: &str = include_str!("../../assets/icons/sidebar/users.svg");

/// Grid icon - 2x2 grid layout
pub const GRID: &str = include_str!("../../assets/icons/sidebar/grid.svg");

/// Book icon - book/learning
pub const BOOK: &str = include_str!("../../assets/icons/sidebar/book.svg");

/// Map icon - map/explorer
pub const MAP: &str = include_str!("../../assets/icons/sidebar/map.svg");

/// Brush icon - paint brush/settings
pub const BRUSH: &str = include_str!("../../assets/icons/sidebar/brush.svg");

/// Account icon - user settings
pub const ACCOUNT: &str = include_str!("../../assets/icons/sidebar/account.svg");

/// File icon - document/file
pub const FILE: &str = include_str!("../../assets/icons/sidebar/file.svg");

/// Download icon - download arrow
pub const DOWNLOAD: &str = include_str!("../../assets/icons/sidebar/download.svg");

/// All sidebar icon names for iteration
pub const ALL: &[(&str, &str)] = &[
    ("home", HOME),
    ("folder", FOLDER),
    ("search", SEARCH),
    ("git", GIT),
    ("play", PLAY),
    ("plugins", PLUGINS),
    ("users", USERS),
    ("grid", GRID),
    ("book", BOOK),
    ("map", MAP),
    ("brush", BRUSH),
    ("account", ACCOUNT),
    ("file", FILE),
    ("download", DOWNLOAD),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sidebar_icon_count() {
        assert_eq!(ALL.len(), 14);
    }

    #[test]
    fn all_icons_valid_svg() {
        for (name, svg) in ALL {
            assert!(svg.contains("<svg"), "{} should contain svg tag", name);
            assert!(svg.contains("</svg>"), "{} should close svg tag", name);
            assert!(
                svg.contains("viewBox=\"0 0 16 16\""),
                "{} should have 16x16 viewBox",
                name
            );
            assert!(
                svg.contains("fill=\"currentColor\""),
                "{} should use fill='currentColor' for theming",
                name
            );
        }
    }

    #[test]
    fn all_icons_fill_based() {
        // Verify icons don't use stroke-based styling
        for (name, svg) in ALL {
            assert!(
                !svg.contains("stroke=\"currentColor\""),
                "{} should not use stroke-based styling (use fill instead)",
                name
            );
            assert!(
                !svg.contains("stroke-width"),
                "{} should not have stroke-width attribute",
                name
            );
        }
    }
}
