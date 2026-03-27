use crate::message::AppMessage;
use crate::theme::tokens::{
    BG_PRIMARY, BORDER_DEFAULT, CONTENT_HEIGHT, MAIN_PANEL_WIDTH, RADIUS_24,
};
use iced::widget::{column, container, Container};
use iced::{Background, Border, Color, Element, Length, Theme};

/// Main panel container matching Figma spec (5:10352).
///
/// Renders at exact viewport position (x=189, y=75) with:
/// - Width: 1543px (fixed)
/// - Background: #141415
/// - Border: 1px solid #2E2F31
/// - Border radius: 24px
pub struct MainPanel {
    header_height: f32,
    content_height: f32,
    footer_height: f32,
}

impl Default for MainPanel {
    fn default() -> Self {
        Self::new()
    }
}

impl MainPanel {
    /// Creates a new MainPanel with default Figma dimensions.
    ///
    /// - Content height: 831px (from Figma line 350)
    /// - Footer height: 32px (from Figma spec)
    /// - Header height: 52px (calculated from titlebar + toggle area)
    pub fn new() -> Self {
        Self {
            header_height: 52.0,
            content_height: CONTENT_HEIGHT as f32,
            footer_height: 32.0,
        }
    }

    /// Returns the exact width from Figma (1543px).
    pub const fn width() -> u16 {
        MAIN_PANEL_WIDTH
    }

    /// Returns the background color from Figma (#141415).
    pub const fn background_color() -> &'static str {
        BG_PRIMARY
    }

    /// Returns the border radius from Figma (24px).
    pub const fn border_radius() -> f32 {
        RADIUS_24
    }

    /// Renders the MainPanel as an Iced Element.
    pub fn view(&self) -> Element<'_, AppMessage> {
        let header = self.view_header();
        let content = self.view_content();
        let footer = self.view_footer();

        let panel_content = column![header, content, footer]
            .spacing(0)
            .height(Length::Fill);

        container(panel_content)
            .width(Length::Fixed(Self::width() as f32))
            .height(Length::Fill)
            .style(|_theme: &Theme| container::Style {
                background: Some(Background::Color(parse_color(BG_PRIMARY))),
                border: Border {
                    radius: RADIUS_24.into(),
                    width: 1.0,
                    color: parse_color(BORDER_DEFAULT),
                },
                ..Default::default()
            })
            .into()
    }

    fn view_header(&self) -> Container<'_, AppMessage> {
        container(column![])
            .height(Length::Fixed(self.header_height))
            .width(Length::Fill)
    }

    fn view_content(&self) -> Container<'_, AppMessage> {
        container(column![])
            .height(Length::Fixed(self.content_height))
            .width(Length::Fill)
    }

    fn view_footer(&self) -> Container<'_, AppMessage> {
        container(column![])
            .height(Length::Fixed(self.footer_height))
            .width(Length::Fill)
    }
}

/// Parses a hex color string (e.g., "#141415") into an Iced Color.
fn parse_color(hex: &str) -> Color {
    let hex = hex.strip_prefix('#').unwrap_or(hex);
    let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0);
    let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0);
    let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0);
    Color::from_rgb8(r, g, b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_main_panel_width() {
        assert_eq!(MainPanel::width(), 1543, "Width must match Figma spec");
    }

    #[test]
    fn test_main_panel_background_color() {
        assert_eq!(
            MainPanel::background_color(),
            "#141415",
            "Background color must match Figma spec"
        );
    }

    #[test]
    fn test_main_panel_border_radius() {
        assert_eq!(
            MainPanel::border_radius(),
            24.0,
            "Border radius must match Figma spec"
        );
    }

    #[test]
    fn test_main_panel_default_dimensions() {
        let panel = MainPanel::new();
        assert_eq!(
            panel.content_height, 831.0,
            "Content height must match Figma"
        );
        assert_eq!(panel.footer_height, 32.0, "Footer height must match Figma");
        assert!(panel.header_height > 0.0, "Header height must be positive");
    }

    #[test]
    fn test_parse_color() {
        let color = parse_color("#B2FF22");
        assert!((color.r * 255.0 - 178.0).abs() < 1.0);
        assert!((color.g * 255.0 - 255.0).abs() < 1.0);
        assert!((color.b * 255.0 - 34.0).abs() < 1.0);

        let bg_primary = parse_color("#141415");
        assert!((bg_primary.r * 255.0 - 20.0).abs() < 1.0);
        assert!((bg_primary.g * 255.0 - 20.0).abs() < 1.0);
        assert!((bg_primary.b * 255.0 - 21.0).abs() < 1.0);

        let border_default = parse_color("#2E2F31");
        assert!((border_default.r * 255.0 - 46.0).abs() < 1.0);
        assert!((border_default.g * 255.0 - 47.0).abs() < 1.0);
        assert!((border_default.b * 255.0 - 49.0).abs() < 1.0);
    }
}
