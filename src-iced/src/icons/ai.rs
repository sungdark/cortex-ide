//! AI-related icons (Sparkles, Send, etc.)
//!
//! AI icons follow the same conventions:
//! - ViewBox: 20x20 pixels
//! - Stroke-width: 1.5
//! - Stroke-linecap: round
//! - Stroke-linejoin: round

/// Sparkles/Star AI indicator icon
pub const SPARKLES: &str = include_str!("../../assets/icons/ai/sparkles.svg");

/// Circular send button icon
pub const SEND_CIRCLE: &str = include_str!("../../assets/icons/ai/send-circle.svg");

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
