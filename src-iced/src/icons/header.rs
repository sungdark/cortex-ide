//! Header icons - window controls and config
//!
//! All icons use 20x20 viewBox, stroke-based design.
//! Colors applied at render time.

/// Config/gear icon
pub const CONFIG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><circle cx="10" cy="10" r="2"/><path d="M10 3v2M10 15v2M3 10h2M15 10h2M5.5 5.5l1.4 1.4M13.1 13.1l1.4 1.4M5.5 14.5l1.4-1.4M13.1 6.9l1.4-1.4"/></svg>"#;

/// Chevron down icon
pub const CHEVRON_DOWN: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M5 8l5 5 5-5"/></svg>"#;

/// Close/X icon
pub const X: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M5 5l10 10M15 5L5 15"/></svg>"#;

/// Minimize/minus icon
pub const MINUS: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M4 10h12"/></svg>"#;

/// Maximize icon (expand)
pub const MAXIMIZE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><rect x="4" y="4" width="12" height="12" rx="1"/></svg>"#;

/// All header icon names for iteration
pub const ALL: &[(&str, &str)] = &[
    ("config", CONFIG),
    ("chevron-down", CHEVRON_DOWN),
    ("x", X),
    ("minus", MINUS),
    ("maximize", MAXIMIZE),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_icon_count() {
        assert_eq!(ALL.len(), 5);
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
