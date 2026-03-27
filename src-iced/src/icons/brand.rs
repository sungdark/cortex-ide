//! Brand icons (GitHub, etc.)
//!
//! Brand icons follow the same conventions as other icons:
//! - ViewBox: 20x20 pixels
//! - Stroke-width: 1.5
//! - Stroke-linecap: round
//! - Stroke-linejoin: round
//! - Colors applied at render time via currentColor

/// GitHub logo icon (simplified octocat silhouette)
pub const GITHUB: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M7.5 18v-2.5c0-.5.25-1 .75-1.25-2.75-.5-5.25-1.75-5.25-5.25 0-1.25.5-2.5 1.25-3.25-.25-.75-.5-2.5.25-3.5 0 0 1-.25 3.25 1.25 1-.25 2-.5 3-.5s2 .25 3 .5c2.25-1.5 3.25-1.25 3.25-1.25.75 1 .5 2.75.25 3.5.75.75 1.25 2 1.25 3.25 0 3.5-2.5 4.75-5.25 5.25.5.25.75.75.75 1.25V18"/>
  <circle cx="7" cy="10" r="0.5" fill="currentColor" stroke="none"/>
  <circle cx="13" cy="10" r="0.5" fill="currentColor" stroke="none"/>
</svg>"#;

/// All brand icons for iteration
pub const ALL: &[(&str, &str)] = &[("github", GITHUB)];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brand_icon_count() {
        assert_eq!(ALL.len(), 1);
    }

    #[test]
    fn all_icons_valid_svg() {
        for (name, svg) in ALL {
            assert!(svg.contains("<svg"), "{} should contain svg tag", name);
            assert!(svg.contains("</svg>"), "{} should close svg tag", name);
        }
    }
}
