//! Sidebar icons - 12 icons for main navigation
//!
//! All icons use 20x20 viewBox, stroke-based design.
//! Colors applied at render time.

/// Home icon - house shape
pub const HOME: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M3 10l7-7 7 7"/><path d="M5 8.5V17h4v-4h2v4h4V8.5"/></svg>"#;

/// Folder icon - folder shape
pub const FOLDER: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M3 5.5V15a1 1 0 001 1h12a1 1 0 001-1V7a1 1 0 00-1-1h-6L8 4H4a1 1 0 00-1 1v.5z"/></svg>"#;

/// Search icon - magnifying glass
pub const SEARCH: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><circle cx="9" cy="9" r="5.5"/><path d="M13 13l4 4"/></svg>"#;

/// Git icon - git branching
pub const GIT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><circle cx="5" cy="5" r="2"/><circle cx="15" cy="5" r="2"/><circle cx="5" cy="15" r="2"/><path d="M7 5h8M7 5c0 4.5 8 4.5 8 10M5 7v8"/></svg>"#;

/// Play icon - play/triangle
pub const PLAY: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M5 4l11 6-11 6V4z"/></svg>"#;

/// Plugins icon - puzzle piece / extension
pub const PLUGINS: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M14 3h3v3M14 8a2 2 0 100-4 2 2 0 000 4z"/><path d="M17 6v8a1 1 0 01-1 1h-3M6 17v-3m0 3H4a1 1 0 01-1-1V4a1 1 0 011-1h6"/><path d="M9 14a2 2 0 11-4 0 2 2 0 014 0z"/></svg>"#;

/// Users icon - people
pub const USERS: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><circle cx="8" cy="6" r="3"/><path d="M3 17c0-3 2.5-5 5-5s5 2 5 5"/><circle cx="15" cy="6" r="2"/><path d="M17 17c0-2-1.5-3.5-3.5-3.5"/></svg>"#;

/// Grid icon - 2x2 grid
pub const GRID: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="5" height="5" rx="1"/><rect x="12" y="3" width="5" height="5" rx="1"/><rect x="3" y="12" width="5" height="5" rx="1"/><rect x="12" y="12" width="5" height="5" rx="1"/></svg>"#;

/// Book icon - book/learning
pub const BOOK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M4 3h12a1 1 0 011 1v12a1 1 0 01-1 1H4a2 2 0 01-2-2V5a2 2 0 012-2z"/><path d="M4 17V4M8 7h6M8 11h4"/></svg>"#;

/// Map icon - map/explorer
pub const MAP: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M10 18s-6-4.5-6-9a6 6 0 1112 0c0 4.5-6 9-6 9z"/><circle cx="10" cy="8" r="2"/></svg>"#;

/// Brush icon - paint brush/settings
pub const BRUSH: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M17 3l-9 9M10 8l2 2"/><path d="M5 12c-2 0-3 1.5-3 3s1 3 3 3h3v-3H5c0-1.5 1-3 3-3"/><path d="M8 15v3l2-1 2 1v-3"/></svg>"#;

/// Account icon - user settings
pub const ACCOUNT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><circle cx="10" cy="7" r="4"/><path d="M4 18c0-3.5 2.5-6 6-6s6 2.5 6 6"/><path d="M14 4l2 2-2 2M6 4l-2 2 2 2"/></svg>"#;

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
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sidebar_icon_count() {
        assert_eq!(ALL.len(), 12);
    }

    #[test]
    fn all_icons_valid_svg() {
        for (name, svg) in ALL {
            assert!(svg.contains("<svg"), "{} should contain svg tag", name);
            assert!(svg.contains("</svg>"), "{} should close svg tag", name);
            assert!(
                svg.contains("viewBox=\"0 0 20 20\""),
                "{} should have 20x20 viewBox",
                name
            );
        }
    }
}
