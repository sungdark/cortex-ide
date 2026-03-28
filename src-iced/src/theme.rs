pub mod editor_tokens;
pub mod tokens;

use iced::{Color, Theme};

#[derive(Debug, Clone, Copy, Default)]
pub enum CortexTheme {
    #[default]
    Dark,
    Light,
}

impl CortexTheme {
    pub fn name(&self) -> &'static str {
        match self {
            CortexTheme::Dark => "Dark",
            CortexTheme::Light => "Light",
        }
    }

    pub fn is_dark(&self) -> bool {
        matches!(self, CortexTheme::Dark)
    }

    pub fn toggle(&mut self) {
        *self = match self {
            CortexTheme::Dark => CortexTheme::Light,
            CortexTheme::Light => CortexTheme::Dark,
        };
    }

    pub fn to_iced_theme(&self) -> Theme {
        match self {
            CortexTheme::Dark => Theme::Dark,
            CortexTheme::Light => Theme::Light,
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ThemeColors {
    pub background: Color,
    pub surface: Color,
    pub elevated: Color,
    pub border: Color,
    pub text: Color,
    pub text_muted: Color,
    pub accent: Color,
    pub accent_hover: Color,
    pub error: Color,
    pub warning: Color,
    pub success: Color,
    pub info: Color,
}

impl ThemeColors {
    pub fn dark() -> Self {
        Self {
            background: Color::from_rgb8(0x14, 0x14, 0x15),
            surface: Color::from_rgb8(0x1C, 0x1C, 0x1D),
            elevated: Color::from_rgb8(0x25, 0x25, 0x28),
            border: Color::from_rgb8(0x2E, 0x2E, 0x31),
            text: Color::from_rgb8(0xFC, 0xFC, 0xFC),
            text_muted: Color::from_rgb8(0x98, 0x98, 0x9A), // #98989a - matches editor_tokens::TEXT_SECONDARY
            accent: Color::from_rgb8(0xB1, 0xFF, 0x22),
            accent_hover: Color::from_rgb8(0xA5, 0xE6, 0x00),
            error: Color::from_rgb8(0xEF, 0x44, 0x44),
            warning: Color::from_rgb8(0xF5, 0x9E, 0x0B),
            success: Color::from_rgb8(0x10, 0xB9, 0x81),
            info: Color::from_rgb8(0x3B, 0x82, 0xF6),
        }
    }

    pub fn light() -> Self {
        Self {
            background: Color::from_rgb8(0xFF, 0xFF, 0xFF),
            surface: Color::from_rgb8(0xF5, 0xF5, 0xF5),
            elevated: Color::from_rgb8(0xEC, 0xEC, 0xEC),
            border: Color::from_rgb8(0xE5, 0xE5, 0xE5),
            text: Color::from_rgb8(0x14, 0x14, 0x15),
            text_muted: Color::from_rgb8(0x6B, 0x72, 0x80),
            accent: Color::from_rgb8(0x8F, 0xCC, 0x00),
            accent_hover: Color::from_rgb8(0x7A, 0xB8, 0x00),
            error: Color::from_rgb8(0xDC, 0x26, 0x26),
            warning: Color::from_rgb8(0xD9, 0x77, 0x06),
            success: Color::from_rgb8(0x05, 0x96, 0x69),
            info: Color::from_rgb8(0x25, 0x63, 0xEB),
        }
    }

    pub fn from_theme(theme: CortexTheme) -> Self {
        match theme {
            CortexTheme::Dark => Self::dark(),
            CortexTheme::Light => Self::light(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_theme_default() {
        let theme = CortexTheme::default();
        assert!(matches!(theme, CortexTheme::Dark));
    }

    #[test]
    fn test_theme_name() {
        assert_eq!(CortexTheme::Dark.name(), "Dark");
        assert_eq!(CortexTheme::Light.name(), "Light");
    }

    #[test]
    fn test_theme_is_dark() {
        assert!(CortexTheme::Dark.is_dark());
        assert!(!CortexTheme::Light.is_dark());
    }

    #[test]
    fn test_theme_toggle() {
        let mut theme = CortexTheme::Dark;
        theme.toggle();
        assert!(matches!(theme, CortexTheme::Light));

        theme.toggle();
        assert!(matches!(theme, CortexTheme::Dark));
    }

    #[test]
    fn test_theme_to_iced() {
        let dark_theme = CortexTheme::Dark.to_iced_theme();
        assert!(matches!(dark_theme, Theme::Dark));

        let light_theme = CortexTheme::Light.to_iced_theme();
        assert!(matches!(light_theme, Theme::Light));
    }

    #[test]
    fn test_dark_colors() {
        let colors = ThemeColors::dark();
        assert_eq!(colors.background, Color::from_rgb8(0x14, 0x14, 0x15));
        assert_eq!(colors.accent, Color::from_rgb8(0xB1, 0xFF, 0x22));
        assert_eq!(colors.text, Color::from_rgb8(0xFC, 0xFC, 0xFC));
    }

    #[test]
    fn test_light_colors() {
        let colors = ThemeColors::light();
        assert_eq!(colors.background, Color::from_rgb8(0xFF, 0xFF, 0xFF));
        assert_eq!(colors.accent, Color::from_rgb8(0x8F, 0xCC, 0x00));
        assert_eq!(colors.text, Color::from_rgb8(0x14, 0x14, 0x15));
    }

    #[test]
    fn test_colors_from_theme() {
        let dark_colors = ThemeColors::from_theme(CortexTheme::Dark);
        assert_eq!(dark_colors.background, Color::from_rgb8(0x14, 0x14, 0x15));

        let light_colors = ThemeColors::from_theme(CortexTheme::Light);
        assert_eq!(light_colors.background, Color::from_rgb8(0xFF, 0xFF, 0xFF));
    }
}
