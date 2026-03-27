//! Footer icons - navigation and actions
//!
//! Chevron icons use 16x16 viewBox, fill-based design (from Figma).
//! Other icons use 20x20 viewBox, stroke-based design.

/// Chevron left icon
pub const CHEVRON_LEFT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16" fill="none"><path d="M10.3535 12.3535C10.1582 12.5487 9.84171 12.5487 9.64645 12.3535L5.64645 8.35348C5.45118 8.15822 5.45118 7.84171 5.64645 7.64645L9.64645 3.64645C9.84171 3.45118 10.1582 3.45118 10.3535 3.64645C10.5487 3.84171 10.5487 4.15822 10.3535 4.35348L6.70703 8L10.3535 11.6464C10.5487 11.8417 10.5487 12.1582 10.3535 12.3535Z" fill="currentColor"/></svg>"#;

/// Chevron right icon
pub const CHEVRON_RIGHT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16" fill="none"><path d="M5.64645 3.64645C5.84171 3.45118 6.15822 3.45118 6.35348 3.64645L10.3535 7.64645C10.5487 7.84171 10.5487 8.15822 10.3535 8.35348L6.35348 12.3535C6.15822 12.5487 5.84171 12.5487 5.64645 12.3535C5.45118 12.1582 5.45118 11.8417 5.64645 11.6464L9.29293 7.99996L5.64645 4.35348C5.45118 4.15822 5.45118 3.84171 5.64645 3.64645Z" fill="currentColor"/></svg>"#;

/// Info/warning icon (circle with exclamation point) - from Figma
pub const INFO: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16" fill="none"><path d="M11.08 7.99C11.08 9.7 9.7 11.08 8 11.08C6.3 11.08 4.92 9.7 4.92 7.99C4.92 6.29 6.3 4.91 8 4.91C9.7 4.91 11.08 6.29 11.08 7.99ZM7.75 6.66V7.99C7.75 8.14 7.86 8.25 8 8.25C8.14 8.24 8.25 8.14 8.25 7.99V6.66C8.25 6.51 8.14 6.41 8 6.41C7.86 6.41 7.75 6.51 7.75 6.66ZM8.01 9.58C8.14 9.58 8.25 9.47 8.25 9.33C8.25 9.19 8.14 9.08 8.01 9.08H8C7.86 9.08 7.75 9.19 7.75 9.33C7.75 9.47 7.86 9.58 8 9.58H8.01ZM11.58 7.99C11.58 6.02 10.0 4.41 8 4.41C6.02 4.41 4.42 6.02 4.42 7.99C4.42 9.98 6.02 11.58 8 11.58C9.98 11.58 11.58 9.98 11.58 7.99Z" fill="currentColor"/></svg>"#;

/// Git branch icon - from Figma
pub const GIT_BRANCH: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16" fill="none"><path d="M10.75 6C10.75 5.59 10.41 5.25 10 5.25C9.59 5.25 9.25 5.59 9.25 6C9.25 6.41 9.59 6.75 10 6.75C10.41 6.75 10.75 6.41 10.75 6ZM5.25 10C5.25 10.41 5.59 10.75 6 10.75C6.41 10.75 6.75 10.41 6.75 10C6.75 9.59 6.41 9.25 6 9.25C5.59 9.25 5.25 9.59 5.25 10ZM11.25 6C11.25 6.61 10.82 7.11 10.24 7.23C10.19 8.0 9.85 8.74 9.29 9.29C8.74 9.85 8.0 10.19 7.23 10.24C7.11 10.82 6.61 11.25 6 11.25C5.31 11.25 4.75 10.69 4.75 10C4.75 9.4 5.18 8.89 5.75 8.77V5C5.75 4.86 5.86 4.75 6 4.75C6.14 4.75 6.25 4.86 6.25 5V8.77C6.74 8.87 7.12 9.25 7.22 9.74C7.87 9.69 8.48 9.41 8.94 8.94C9.41 8.48 9.69 7.87 9.74 7.22C9.17 7.1 8.75 6.6 8.75 6C8.75 5.31 9.31 4.75 10 4.75C10.69 4.75 11.25 5.31 11.25 6Z" fill="currentColor"/></svg>"#;

/// Terminal icon (prompt with underscore) - from Figma
pub const TERMINAL: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16" fill="none"><path d="M10.75 6.6C10.75 6.32 10.75 6.12 10.74 5.96C10.72 5.81 10.7 5.73 10.67 5.66C10.6 5.52 10.48 5.4 10.34 5.33C10.27 5.3 10.19 5.27 10.04 5.26C9.88 5.25 9.68 5.25 9.4 5.25H6.6C6.32 5.25 6.12 5.25 5.96 5.26C5.81 5.27 5.73 5.3 5.66 5.33C5.52 5.4 5.4 5.52 5.33 5.66C5.3 5.73 5.27 5.81 5.26 5.96C5.25 6.12 5.25 6.32 5.25 6.6V9.4C5.25 9.68 5.25 9.88 5.26 10.04C5.27 10.19 5.3 10.27 5.33 10.34C5.4 10.48 5.52 10.6 5.66 10.67C5.73 10.7 5.81 10.72 5.96 10.74C6.12 10.75 6.32 10.75 6.6 10.75H9.4C9.68 10.75 9.88 10.75 10.04 10.74C10.19 10.72 10.27 10.7 10.34 10.67C10.48 10.6 10.6 10.48 10.67 10.34C10.7 10.27 10.72 10.19 10.74 10.04C10.75 9.88 10.75 9.68 10.75 9.4V6.6ZM6.16 6.82C6.25 6.73 6.41 6.73 6.51 6.82L7.51 7.82C7.61 7.92 7.61 8.08 7.51 8.18L6.51 9.18C6.41 9.27 6.25 9.27 6.16 9.18C6.06 9.08 6.06 8.92 6.16 8.82L6.98 8L6.16 7.18C6.06 7.08 6.06 6.92 6.16 6.82ZM9.67 8.75C9.81 8.75 9.92 8.86 9.92 9C9.92 9.14 9.81 9.25 9.67 9.25H8.33C8.2 9.25 8.08 9.14 8.08 9C8.08 8.86 8.2 8.75 8.33 8.75H9.67ZM11.25 9.4C11.25 9.68 11.25 9.9 11.24 10.08C11.22 10.26 11.19 10.42 11.11 10.57C10.99 10.8 10.8 10.99 10.57 11.11C10.42 11.19 10.26 11.22 10.08 11.24C9.9 11.25 9.68 11.25 9.4 11.25H6.6C6.32 11.25 6.1 11.25 5.92 11.24C5.74 11.22 5.58 11.19 5.43 11.11C5.2 10.99 5.01 10.8 4.89 10.57C4.81 10.42 4.78 10.26 4.76 10.08C4.75 9.9 4.75 9.68 4.75 9.4V6.6C4.75 6.32 4.75 6.1 4.76 5.92C4.78 5.74 4.81 5.58 4.89 5.43C5.01 5.2 5.2 5.01 5.43 4.89C5.58 4.81 5.74 4.78 5.92 4.76C6.1 4.75 6.32 4.75 6.6 4.75H9.4C9.68 4.75 9.9 4.75 10.08 4.76C10.26 4.78 10.42 4.81 10.57 4.89C10.8 5.01 10.99 5.2 11.11 5.43C11.19 5.58 11.22 5.74 11.24 5.92C11.25 6.1 11.25 6.32 11.25 6.6V9.4Z" fill="currentColor"/></svg>"#;

/// Settings/gear icon
pub const PLUS: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M10 4v12M4 10h12"/></svg>"#;

/// Settings/gear icon
pub const SETTINGS: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><circle cx="10" cy="10" r="2.5"/><path d="M19.4 10c0-.5 0-1-.1-1.4l-2.1-.5c-.1-.4-.3-.7-.5-1l1-1.9c-.6-.7-1.3-1.3-2-1.8l-1.8 1c-.4-.2-.7-.3-1.1-.4l-.5-2c-.5-.1-1-.1-1.4-.1l-.5 2c-.4.1-.7.2-1.1.4l-1.8-1c-.7.5-1.4 1.1-2 1.8l1 1.9c-.2.3-.4.6-.5 1l-2.1.5c-.1.4-.1.9-.1 1.4s0 1 .1 1.4l2.1.5c.1.4.3.7.5 1l-1 1.9c.6.7 1.3 1.3 2 1.8l1.8-1c.4.2.7.3 1.1.4l.5 2c.5.1 1 .1 1.4.1l.5-2c.4-.1.7-.2 1.1-.4l1.8 1c.7-.5 1.4-1.1 2-1.8l-1-1.9c.2-.3.4-.6.5-1l2.1-.5c.1-.4.1-.9.1-1.4z"/></svg>"#;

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
        for (name, svg) in &[("plus", PLUS), ("settings", SETTINGS)] {
            assert!(svg.contains("viewBox=\"0 0 20 20\""));
            assert!(svg.contains("stroke=\"currentColor\""));
        }
    }
}
