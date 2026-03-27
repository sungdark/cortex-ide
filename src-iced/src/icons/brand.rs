//! Brand icons (GitHub, etc.)
//!
//! Brand icons follow the same conventions as other icons:
//! - ViewBox: 20x20 pixels
//! - Stroke-width: 1.5
//! - Stroke-linecap: round
//! - Stroke-linejoin: round
//! - Colors applied at render time via currentColor

/// GitHub logo icon (simplified octocat silhouette)
pub const GITHUB: &str = include_str!("../../assets/icons/brand/github.svg");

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
