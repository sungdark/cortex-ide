//! Sidebar icons - 12 icons for main navigation (20x20 viewBox)
//!
//! All icons use 20x20 viewBox, stroke-based design.
//! Colors applied at render time.

/// Home icon - house with door
pub const HOME: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M3 10l7-7 7 7"/><path d="M5 8.5V17h4v-4h2v4h4V8.5"/><path d="M8 17v-3h4v3"/></svg>"#;

/// Folder icon - folder shape
pub const FOLDER: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M3 5.5V15a1 1 0 001 1h12a1 1 0 001-1V7a1 1 0 00-1-1h-6L8 4H4a1 1 0 00-1 1v.5z"/></svg>"#;

/// Search icon - magnifying glass
pub const SEARCH: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><circle cx="9" cy="9" r="5.5"/><path d="M13 13l4 4"/></svg>"#;

/// Git icon - git branching
pub const GIT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><circle cx="5" cy="5" r="2"/><circle cx="15" cy="5" r="2"/><circle cx="5" cy="15" r="2"/><path d="M7 5h8M7 5c0 4.5 8 4.5 8 10M5 7v8"/></svg>"#;

/// Play icon - play/triangle
pub const PLAY: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M5 4l11 6-11 6V4z"/></svg>"#;

/// Plugins icon - 3D cube / package
pub const PLUGINS: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M10 2l8 4v8l-8 4-8-4V6l8-4z"/><path d="M10 10v8"/><path d="M2 6l8 4 8-4"/><path d="M18 14l-8-4-8 4"/></svg>"#;

/// Users icon - people
pub const USERS: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><circle cx="8" cy="6" r="3"/><path d="M3 17c0-3 2.5-5 5-5s5 2 5 5"/><circle cx="15" cy="6" r="2"/><path d="M17 17c0-2-1.5-3.5-3.5-3.5"/></svg>"#;

/// Grid icon - 2x2 grid
pub const GRID: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="5" height="5" rx="1"/><rect x="12" y="3" width="5" height="5" rx="1"/><rect x="3" y="12" width="5" height="5" rx="1"/><rect x="12" y="12" width="5" height="5" rx="1"/></svg>"#;

/// Book icon - open book with spine
pub const BOOK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M10 4v12"/><path d="M10 16c-1.5-1-3.5-1.5-6-1V4c2.5-.5 4.5 0 6 1"/><path d="M10 16c1.5-1 3.5-1.5 6-1V4c-2.5-.5-4.5 0-6 1"/></svg>"#;

/// Map icon - folded map / explorer
pub const MAP: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M10 3l-7 3v8l7 3 7-3V6l-7-3z"/><path d="M10 6v11"/><path d="M3 6l7 3 7-3"/></svg>"#;

/// Brush icon - paint brush with handle
pub const BRUSH: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M17 3l-9 9"/><path d="M8 12v5l2-1 2 1v-5"/><circle cx="5" cy="15" r="3"/></svg>"#;

/// Account icon - user with gear settings
pub const ACCOUNT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><circle cx="6" cy="5" r="3"/><path d="M2 17c0-3.5 1.5-5.5 4-5.5s4 2 4 5.5"/><circle cx="14" cy="13" r="2"/><path d="M14 9v2m0 4v2m-3-5h2m2 0h2"/></svg>"#;

/// Icon names for sidebar items
#[derive(Debug, Clone, Copy)]
pub enum IconName {
    Home,
    Folder,
    Search,
    Git,
    Play,
    Plugins,
    Users,
    Grid,
    Book,
    Map,
    Brush,
    Account,
}

impl IconName {
    /// Get the SVG string for this icon
    pub fn svg(&self) -> &'static str {
        match self {
            IconName::Home => HOME,
            IconName::Folder => FOLDER,
            IconName::Search => SEARCH,
            IconName::Git => GIT,
            IconName::Play => PLAY,
            IconName::Plugins => PLUGINS,
            IconName::Users => USERS,
            IconName::Grid => GRID,
            IconName::Book => BOOK,
            IconName::Map => MAP,
            IconName::Brush => BRUSH,
            IconName::Account => ACCOUNT,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_icons_have_20x20_viewbox() {
        let icons = [
            HOME, FOLDER, SEARCH, GIT, PLAY, PLUGINS, USERS, GRID, BOOK, MAP, BRUSH, ACCOUNT,
        ];
        for svg in icons {
            assert!(
                svg.contains("viewBox=\"0 0 20 20\""),
                "Icon should have 20x20 viewBox"
            );
        }
    }

    #[test]
    fn icon_name_svg_returns_correct_string() {
        assert!(IconName::Home.svg().contains("<svg"));
        assert!(IconName::Folder.svg().contains("<svg"));
        assert!(IconName::Account.svg().contains("<svg"));
    }
}
