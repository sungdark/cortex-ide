//! Sidebar icons - 11 icons for main navigation (PNG from Figma)
//!
//! Icons loaded as PNG bytes from Figma artifacts.
//! These are pre-colored icons matching Figma exactly.

/// Explorer/Home icon
pub const EXPLORER: &[u8] = include_bytes!("../../assets/icons/sidebar/explorer.png");

/// Search icon - magnifying glass  
pub const SEARCH: &[u8] = include_bytes!("../../assets/icons/sidebar/search.png");

/// Git icon - git branching
pub const GIT: &[u8] = include_bytes!("../../assets/icons/sidebar/git.png");

/// Debug icon - play/triangle
pub const DEBUG: &[u8] = include_bytes!("../../assets/icons/sidebar/debug.png");

/// Extensions icon - puzzle piece / extension package
pub const EXTENSIONS: &[u8] = include_bytes!("../../assets/icons/sidebar/extensions.png");

/// Terminal icon - 2x2 grid layout
pub const TERMINAL: &[u8] = include_bytes!("../../assets/icons/sidebar/terminal.png");

/// AI icon - people
pub const AI: &[u8] = include_bytes!("../../assets/icons/sidebar/ai.png");

/// Settings icon - paint brush/settings
pub const SETTINGS: &[u8] = include_bytes!("../../assets/icons/sidebar/settings.png");

/// Account icon - user settings
pub const ACCOUNT: &[u8] = include_bytes!("../../assets/icons/sidebar/account.png");

/// Help icon - book/learning
pub const HELP: &[u8] = include_bytes!("../../assets/icons/sidebar/help.png");

/// Feedback icon - map/explorer
pub const FEEDBACK: &[u8] = include_bytes!("../../assets/icons/sidebar/feedback.png");

// Legacy SVG icons (kept for workspace cards - not sidebar)
pub const HOME: &str = include_str!("../../assets/icons/sidebar/home.svg");
pub const FOLDER: &str = include_str!("../../assets/icons/sidebar/folder.svg");
pub const FILE: &str = include_str!("../../assets/icons/sidebar/file.svg");
pub const PLAY: &str = include_str!("../../assets/icons/sidebar/play.svg");
pub const PLUGINS: &str = include_str!("../../assets/icons/sidebar/plugins.svg");
pub const USERS: &str = include_str!("../../assets/icons/sidebar/users.svg");
pub const GRID: &str = include_str!("../../assets/icons/sidebar/grid.svg");
pub const BOOK: &str = include_str!("../../assets/icons/sidebar/book.svg");
pub const MAP: &str = include_str!("../../assets/icons/sidebar/map.svg");
pub const BRUSH: &str = include_str!("../../assets/icons/sidebar/brush.svg");
pub const DOWNLOAD: &str = include_str!("../../assets/icons/sidebar/download.svg");

// SVG versions for legacy sidebar widget
pub const SEARCH_SVG: &str = include_str!("../../assets/icons/sidebar/search.svg");
pub const ACCOUNT_SVG: &str = include_str!("../../assets/icons/sidebar/account.svg");
pub const GIT_SVG: &str = include_str!("../../assets/icons/sidebar/git.svg");

pub const SVG_ALL: &[(&str, &str)] = &[
    ("home", HOME),
    ("folder", FOLDER),
    ("search", SEARCH_SVG),
    ("git", GIT_SVG),
    ("play", PLAY),
    ("plugins", PLUGINS),
    ("users", USERS),
    ("grid", GRID),
    ("book", BOOK),
    ("map", MAP),
    ("brush", BRUSH),
    ("account", ACCOUNT_SVG),
    ("file", FILE),
    ("download", DOWNLOAD),
];

/// All PNG sidebar icons for iteration
pub const PNG_ALL: &[(&str, &[u8])] = &[
    ("explorer", EXPLORER),
    ("search", SEARCH),
    ("git", GIT),
    ("debug", DEBUG),
    ("extensions", EXTENSIONS),
    ("terminal", TERMINAL),
    ("ai", AI),
    ("settings", SETTINGS),
    ("account", ACCOUNT),
    ("help", HELP),
    ("feedback", FEEDBACK),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sidebar_png_count() {
        assert_eq!(PNG_ALL.len(), 11);
    }

    #[test]
    fn all_png_icons_valid() {
        for (name, png) in PNG_ALL {
            assert!(png.len() > 8, "{} should have content", name);
            assert_eq!(png[0], 0x89, "{} should start with PNG magic byte", name);
        }
    }
}
