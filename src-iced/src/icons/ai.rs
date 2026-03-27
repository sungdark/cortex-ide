//! AI-related icons (Sparkles, Send, etc.)
//!
//! AI icons follow the same conventions:
//! - ViewBox: 20x20 pixels
//! - Stroke-width: 1.5
//! - Stroke-linecap: round
//! - Stroke-linejoin: round

/// Sparkles/Star AI indicator icon
pub const SPARKLES: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M10 2v5M10 13v5M2 10h5M13 10h5"/>
  <path d="M4.93 4.93l3.54 3.54M11.54 11.54l3.54 3.54M4.93 15.07l3.54-3.54M11.54 8.46l3.54-3.54"/>
  <circle cx="10" cy="10" r="1.5"/>
</svg>"#;

/// Circular send button icon
pub const SEND_CIRCLE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="10" cy="10" r="7"/>
  <path d="M8 10h5M11 7l3 3-3 3"/>
</svg>"#;

/// All AI icons for iteration
pub const ALL: &[(&str, &str)] = &[("sparkles", SPARKLES), ("send-circle", SEND_CIRCLE)];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ai_icon_count() {
        assert_eq!(ALL.len(), 2);
    }

    #[test]
    fn all_icons_valid_svg() {
        for (name, svg) in ALL {
            assert!(svg.contains("<svg"), "{} should contain svg tag", name);
            assert!(svg.contains("</svg>"), "{} should close svg tag", name);
        }
    }
}
