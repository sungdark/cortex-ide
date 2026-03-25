use crate::Color;

/// ANSI color palette (16 colors)
#[derive(Debug, Clone)]
pub struct ColorPalette {
    pub black: Color,
    pub red: Color,
    pub green: Color,
    pub yellow: Color,
    pub blue: Color,
    pub magenta: Color,
    pub cyan: Color,
    pub white: Color,
    pub bright_black: Color,
    pub bright_red: Color,
    pub bright_green: Color,
    pub bright_yellow: Color,
    pub bright_blue: Color,
    pub bright_magenta: Color,
    pub bright_cyan: Color,
    pub bright_white: Color,
}

impl ColorPalette {
    pub fn get(&self, index: u8) -> Color {
        match index {
            0 => self.black,
            1 => self.red,
            2 => self.green,
            3 => self.yellow,
            4 => self.blue,
            5 => self.magenta,
            6 => self.cyan,
            7 => self.white,
            8 => self.bright_black,
            9 => self.bright_red,
            10 => self.bright_green,
            11 => self.bright_yellow,
            12 => self.bright_blue,
            13 => self.bright_magenta,
            14 => self.bright_cyan,
            15 => self.bright_white,
            _ => self.white,
        }
    }
}

/// Complete terminal theme
#[derive(Debug, Clone)]
pub struct TerminalTheme {
    pub name: String,
    pub palette: ColorPalette,
    pub foreground: Color,
    pub background: Color,
    pub cursor: Color,
    pub cursor_accent: Color,
    pub selection: Color,
    pub selection_foreground: Color,
}

impl TerminalTheme {
    pub fn dark() -> Self {
        Self {
            name: "dark".to_string(),
            palette: ColorPalette {
                black: Color::new(0, 0, 0),
                red: Color::new(205, 49, 49),
                green: Color::new(13, 188, 121),
                yellow: Color::new(229, 229, 16),
                blue: Color::new(36, 114, 200),
                magenta: Color::new(188, 63, 188),
                cyan: Color::new(17, 168, 205),
                white: Color::new(229, 229, 229),
                bright_black: Color::new(102, 102, 102),
                bright_red: Color::new(241, 76, 76),
                bright_green: Color::new(35, 218, 144),
                bright_yellow: Color::new(245, 245, 67),
                bright_blue: Color::new(61, 145, 255),
                bright_magenta: Color::new(255, 121, 198),
                bright_cyan: Color::new(37, 207, 242),
                bright_white: Color::new(255, 255, 255),
            },
            foreground: Color::new(204, 204, 204),
            background: Color::new(30, 30, 30),
            cursor: Color::new(204, 204, 204),
            cursor_accent: Color::new(30, 30, 30),
            selection: Color::new(79, 79, 79),
            selection_foreground: Color::new(255, 255, 255),
        }
    }

    pub fn light() -> Self {
        Self {
            name: "light".to_string(),
            palette: ColorPalette {
                black: Color::new(22, 22, 22),
                red: Color::new(163, 21, 21),
                green: Color::new(35, 135, 50),
                yellow: Color::new(171, 105, 16),
                blue: Color::new(0, 56, 180),
                magenta: Color::new(136, 23, 152),
                cyan: Color::new(5, 122, 138),
                white: Color::new(250, 250, 250),
                bright_black: Color::new(102, 102, 102),
                bright_red: Color::new(206, 52, 52),
                bright_green: Color::new(95, 177, 106),
                bright_yellow: Color::new(222, 157, 52),
                bright_blue: Color::new(86, 148, 214),
                bright_magenta: Color::new(205, 89, 221),
                bright_cyan: Color::new(66, 182, 196),
                bright_white: Color::new(255, 255, 255),
            },
            foreground: Color::new(51, 51, 51),
            background: Color::new(255, 255, 255),
            cursor: Color::new(51, 51, 51),
            cursor_accent: Color::new(255, 255, 255),
            selection: Color::new(178, 215, 255),
            selection_foreground: Color::new(0, 0, 0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_palette_get() {
        let theme = TerminalTheme::dark();
        let color = theme.palette.get(0);
        assert_eq!(color.r, 0);
        assert_eq!(color.g, 0);
        assert_eq!(color.b, 0);
    }

    #[test]
    fn test_dark_theme_defaults() {
        let theme = TerminalTheme::dark();
        assert_eq!(theme.name, "dark");
    }

    #[test]
    fn test_light_theme_defaults() {
        let theme = TerminalTheme::light();
        assert_eq!(theme.name, "light");
        assert_eq!(theme.background.r, 255);
    }
}
