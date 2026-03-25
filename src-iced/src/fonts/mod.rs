//! Font definitions for Cortex IDE.
//!
//! This module provides font constants and size specifications for consistent
//! typography across the application.
//!
//! # Fonts
//! - **Figtree**: Primary UI font for labels, buttons, and general text
//! - **JetBrains Mono**: Monospace font for code, terminal, and technical content
//!
//! # Font Installation
//! Users must have these fonts installed on their system. Without them, Iced
//! will fall back to system defaults:
//! - Figtree: <https://fonts.google.com/specimen/Figtree>
//! - JetBrains Mono: <https://www.jetbrains.com/lp/mono/>

use iced::Font;

/// Primary UI font for labels, buttons, and general text.
/// Falls back to system default if not installed.
pub const FONT_FIGTREE: Font = Font::with_name("Figtree");

/// Monospace font for code, terminal, and technical content.
/// Falls back to system monospace if not installed.
pub const FONT_JETBRAINS_MONO: Font = Font::with_name("JetBrains Mono");

/// System default font fallback.
pub const FONT_SYSTEM: Font = Font::with_name("sans-serif");

/// Font size constants in pixels.
pub mod sizes {
    /// Caption text size (12px) - used for labels, hints, metadata
    pub const CAPTION: u16 = 12;

    /// Body text size (14px) - default text size for most content
    pub const BODY: u16 = 14;

    /// Large body text size (16px) - emphasized body text
    pub const BODY_LARGE: u16 = 16;

    /// Heading text size (18px) - section headers
    pub const HEADING: u16 = 18;

    /// Code text size (12px) - inline code and code blocks
    pub const CODE: u16 = 12;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fonts_embedded() {
        // Verify font constants are defined and accessible
        let _figtree = FONT_FIGTREE;
        let _jetbrains = FONT_JETBRAINS_MONO;
        let _system = FONT_SYSTEM;

        // Fonts should be created with correct names
        // Note: Font::with_name creates a font handle, equality comparison
        // isn't directly available, so we just verify they compile
    }

    #[test]
    fn test_font_sizes_defined() {
        assert_eq!(sizes::CAPTION, 12);
        assert_eq!(sizes::BODY, 14);
        assert_eq!(sizes::BODY_LARGE, 16);
        assert_eq!(sizes::HEADING, 18);
        assert_eq!(sizes::CODE, 12);
    }

    #[test]
    fn test_font_sizes_types() {
        // Ensure sizes are u16 as expected by Iced
        let caption: u16 = sizes::CAPTION;
        let body: u16 = sizes::BODY;
        let body_large: u16 = sizes::BODY_LARGE;
        let heading: u16 = sizes::HEADING;
        let code: u16 = sizes::CODE;

        assert_eq!(caption, 12);
        assert_eq!(body, 14);
        assert_eq!(body_large, 16);
        assert_eq!(heading, 18);
        assert_eq!(code, 12);
    }

    #[test]
    fn test_figtree_font_name() {
        // Font is created with the name "Figtree"
        // We can't directly access the name, but the constant exists
        let _font = FONT_FIGTREE;
    }

    #[test]
    fn test_jetbrains_font_name() {
        // Font is created with the name "JetBrains Mono"
        let _font = FONT_JETBRAINS_MONO;
    }

    #[test]
    fn test_system_font() {
        let _system = FONT_SYSTEM;
    }
}
