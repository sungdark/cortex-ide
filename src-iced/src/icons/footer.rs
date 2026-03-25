//! Footer icons - navigation and actions
//!
//! All icons use 20x20 viewBox, stroke-based design.
//! Colors applied at render time.

/// Chevron left icon
pub const CHEVRON_LEFT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M12 5l-5 5 5 5"/></svg>"#;

/// Chevron right icon
pub const CHEVRON_RIGHT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M8 5l5 5-5 5"/></svg>"#;

/// Plus/add icon
pub const PLUS: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M10 4v12M4 10h12"/></svg>"#;

/// Settings/gear icon
pub const SETTINGS: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><circle cx="10" cy="10" r="2.5"/><path d="M19.4 10c0-.5 0-1-.1-1.4l-2.1-.5c-.1-.4-.3-.7-.5-1l1-1.9c-.6-.7-1.3-1.3-2-1.8l-1.8 1c-.4-.2-.7-.3-1.1-.4l-.5-2c-.5-.1-1-.1-1.4-.1l-.5 2c-.4.1-.7.2-1.1.4l-1.8-1c-.7.5-1.4 1.1-2 1.8l1 1.9c-.2.3-.4.6-.5 1l-2.1.5c-.1.4-.1.9-.1 1.4s0 1 .1 1.4l2.1.5c.1.4.3.7.5 1l-1 1.9c.6.7 1.3 1.3 2 1.8l1.8-1c.4.2.7.3 1.1.4l.5 2c.5.1 1 .1 1.4.1l.5-2c.4-.1.7-.2 1.1-.4l1.8 1c.7-.5 1.4-1.1 2-1.8l-1-1.9c.2-.3.4-.6.5-1l2.1-.5c.1-.4.1-.9.1-1.4z"/></svg>"#;

/// All footer icon names for iteration
pub const ALL: &[(&str, &str)] = &[
    ("chevron-left", CHEVRON_LEFT),
    ("chevron-right", CHEVRON_RIGHT),
    ("plus", PLUS),
    ("settings", SETTINGS),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn footer_icon_count() {
        assert_eq!(ALL.len(), 4);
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
