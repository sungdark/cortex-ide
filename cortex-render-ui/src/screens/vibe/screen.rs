use crate::theme::tokens::{
    VIBE_CONTENT_HEIGHT, VIBE_DROP_SHADOW_BLUR, VIBE_DROP_SHADOW_COLOR, VIBE_DROP_SHADOW_OFFSET_Y,
    VIBE_FOOTER_HEIGHT, VIBE_HEADER_HEIGHT, VIBE_INNER_SHADOW_COLOR, VIBE_SCREEN_BG,
    VIBE_SCREEN_BORDER, VIBE_SCREEN_HEIGHT, VIBE_SCREEN_RADIUS, VIBE_SCREEN_WIDTH,
};
use iced::border::Radius;
use iced::widget::{column, container, text};
use iced::{Background, Border, Color, Shadow};
use iced::{Element, Length, Theme};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VibeScreenState {
    #[default]
    Visible,
    FadingIn,
    FadingOut,
    Hidden,
}

#[derive(Debug, Clone)]
pub enum VibeScreenMessage {
    FadeIn,
    FadeOut,
    AnimationTick(f32),
    HeaderAction,
    FooterAction,
}

pub struct VibeScreen {
    opacity: f32,
    state: VibeScreenState,
    #[allow(dead_code)]
    hovered: bool,
}

impl Default for VibeScreen {
    fn default() -> Self {
        Self::new()
    }
}

impl VibeScreen {
    pub fn new() -> Self {
        Self {
            opacity: 1.0,
            state: VibeScreenState::Visible,
            hovered: false,
        }
    }

    pub fn width() -> u16 {
        VIBE_SCREEN_WIDTH
    }

    pub fn height() -> u16 {
        VIBE_SCREEN_HEIGHT
    }

    pub fn radius() -> f32 {
        VIBE_SCREEN_RADIUS
    }

    pub fn with_opacity(mut self, opacity: f32) -> Self {
        self.opacity = opacity.clamp(0.0, 1.0);
        self
    }

    pub fn with_state(mut self, state: VibeScreenState) -> Self {
        self.state = state;
        self
    }

    pub fn opacity(&self) -> f32 {
        self.opacity
    }

    pub fn state(&self) -> VibeScreenState {
        self.state
    }

    pub fn is_visible(&self) -> bool {
        self.state != VibeScreenState::Hidden && self.opacity > 0.0
    }

    pub fn update(&mut self, message: VibeScreenMessage) {
        match message {
            VibeScreenMessage::FadeIn => {
                self.state = VibeScreenState::FadingIn;
            }
            VibeScreenMessage::FadeOut => {
                self.state = VibeScreenState::FadingOut;
            }
            VibeScreenMessage::AnimationTick(delta) => match self.state {
                VibeScreenState::FadingIn => {
                    self.opacity = (self.opacity + delta).min(1.0);
                    if self.opacity >= 1.0 {
                        self.state = VibeScreenState::Visible;
                    }
                }
                VibeScreenState::FadingOut => {
                    self.opacity = (self.opacity - delta).max(0.0);
                    if self.opacity <= 0.0 {
                        self.state = VibeScreenState::Hidden;
                    }
                }
                _ => {}
            },
            VibeScreenMessage::HeaderAction | VibeScreenMessage::FooterAction => {}
        }
    }

    fn parse_color(hex: &str) -> Color {
        let hex = hex.strip_prefix('#').unwrap_or(hex);
        if hex.len() >= 6 {
            let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0x14);
            let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0x14);
            let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0x15);
            Color::from_rgb8(r, g, b)
        } else {
            Color::from_rgb8(0x14, 0x14, 0x15)
        }
    }

    fn parse_rgba(rgba: &str) -> Color {
        let rgba = rgba.trim_start_matches("rgba(").trim_end_matches(')');
        let parts: Vec<&str> = rgba.split(',').collect();
        if parts.len() == 4 {
            let r: u8 = parts[0].trim().parse().unwrap_or(0);
            let g: u8 = parts[1].trim().parse().unwrap_or(0);
            let b: u8 = parts[2].trim().parse().unwrap_or(0);
            let a: f32 = parts[3].trim().parse().unwrap_or(1.0);
            Color::from_rgba8(r, g, b, a)
        } else {
            Color::TRANSPARENT
        }
    }

    pub fn view(&self) -> Element<'_, VibeScreenMessage> {
        let header = self.view_header();
        let content = self.view_content();
        let footer = self.view_footer();

        let layout = column![header, content, footer].spacing(0);

        let bg_color = Self::parse_color(VIBE_SCREEN_BG);
        let border_color = Self::parse_color(VIBE_SCREEN_BORDER);
        let drop_shadow_color = Self::parse_rgba(VIBE_DROP_SHADOW_COLOR);
        // NOTE: Inner shadow is specified in Figma but Iced does not support inner shadows natively.
        // This would require a custom shader or overlay approach. For now, we parse the color for
        // completeness and potential future implementation.
        // See: https://github.com/iced-rs/iced/issues/2164
        let _inner_shadow_color = Self::parse_rgba(VIBE_INNER_SHADOW_COLOR);

        container(layout)
            .width(Length::Fixed(VIBE_SCREEN_WIDTH as f32))
            .height(Length::Fixed(VIBE_SCREEN_HEIGHT as f32))
            .padding(0)
            .style(move |_theme: &Theme| container::Style {
                background: Some(Background::Color(bg_color)),
                border: Border {
                    radius: Radius::from(VIBE_SCREEN_RADIUS),
                    width: 1.0,
                    color: border_color,
                },
                shadow: Shadow {
                    color: drop_shadow_color,
                    offset: iced::Vector {
                        x: 0.0,
                        y: VIBE_DROP_SHADOW_OFFSET_Y,
                    },
                    blur_radius: VIBE_DROP_SHADOW_BLUR,
                },
                text_color: None,
                snap: true,
            })
            .into()
    }

    fn view_header(&self) -> Element<'_, VibeScreenMessage> {
        let title = text("Vibe").size(16.0).style(|_theme: &Theme| text::Style {
            color: Some(Color::from_rgb8(0xFC, 0xFC, 0xFC)),
        });

        container(title)
            .width(Length::Fill)
            .height(Length::Fixed(VIBE_HEADER_HEIGHT as f32))
            .padding(iced::Padding::from([0, 24]))
            .style(|_theme: &Theme| container::Style {
                background: Some(Background::Color(Color::TRANSPARENT)),
                border: Border {
                    radius: Radius {
                        top_left: VIBE_SCREEN_RADIUS,
                        top_right: VIBE_SCREEN_RADIUS,
                        bottom_right: 0.0,
                        bottom_left: 0.0,
                    },
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                snap: true,
                ..Default::default()
            })
            .align_x(iced::alignment::Horizontal::Left)
            .align_y(iced::alignment::Vertical::Center)
            .into()
    }

    fn view_content(&self) -> Element<'_, VibeScreenMessage> {
        let placeholder = text("Content area")
            .size(14.0)
            .style(|_theme: &Theme| text::Style {
                color: Some(Color::from_rgb8(0x8C, 0x8D, 0x8F)),
            });

        container(placeholder)
            .width(Length::Fill)
            .height(Length::Fixed(VIBE_CONTENT_HEIGHT as f32))
            .padding(iced::Padding::from([0, 12]))
            .style(|_theme: &Theme| container::Style {
                background: Some(Background::Color(Color::TRANSPARENT)),
                snap: true,
                ..Default::default()
            })
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Center)
            .into()
    }

    fn view_footer(&self) -> Element<'_, VibeScreenMessage> {
        let status = text("Ready")
            .size(12.0)
            .style(|_theme: &Theme| text::Style {
                color: Some(Color::from_rgb8(0x8C, 0x8D, 0x8F)),
            });

        container(status)
            .width(Length::Fill)
            .height(Length::Fixed(VIBE_FOOTER_HEIGHT as f32))
            .padding(iced::Padding::from([8, 24]))
            .style(|_theme: &Theme| container::Style {
                background: Some(Background::Color(Color::TRANSPARENT)),
                border: Border {
                    radius: Radius {
                        top_left: 0.0,
                        top_right: 0.0,
                        bottom_right: VIBE_SCREEN_RADIUS,
                        bottom_left: VIBE_SCREEN_RADIUS,
                    },
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                snap: true,
                ..Default::default()
            })
            .align_x(iced::alignment::Horizontal::Left)
            .align_y(iced::alignment::Vertical::Center)
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::tokens::VIBE_INNER_SHADOW_BLUR;

    #[test]
    fn vibe_screen_dimensions_match_figma() {
        assert_eq!(VibeScreen::width(), 1543, "Width must be 1543px from Figma");
        assert_eq!(VibeScreen::height(), 929, "Height must be 929px from Figma");
    }

    #[test]
    fn vibe_screen_radius_matches_figma() {
        assert_eq!(
            VibeScreen::radius(),
            24.0,
            "Corner radius must be 24px from Figma"
        );
    }

    #[test]
    fn vibe_screen_tokens_correct() {
        assert_eq!(VIBE_SCREEN_WIDTH, 1543);
        assert_eq!(VIBE_SCREEN_HEIGHT, 929);
        assert_eq!(VIBE_SCREEN_RADIUS, 24.0);
    }

    #[test]
    fn vibe_screen_background_is_correct_hex() {
        assert_eq!(
            VIBE_SCREEN_BG, "#141415",
            "Background must match Figma #141415"
        );
    }

    #[test]
    fn vibe_screen_border_is_correct_hex() {
        assert_eq!(
            VIBE_SCREEN_BORDER, "#2E2F31",
            "Border must match Figma #2E2F31"
        );
    }

    #[test]
    fn vibe_header_height_matches_figma() {
        assert_eq!(
            VIBE_HEADER_HEIGHT, 56,
            "Header height must be 56px from Figma"
        );
    }

    #[test]
    fn vibe_content_height_matches_figma() {
        assert_eq!(
            VIBE_CONTENT_HEIGHT, 831,
            "Content height must be 831px from Figma"
        );
    }

    #[test]
    fn vibe_footer_height_matches_figma() {
        assert_eq!(
            VIBE_FOOTER_HEIGHT, 42,
            "Footer height must be 42px from Figma"
        );
    }

    #[test]
    fn vibe_drop_shadow_params_match_figma() {
        assert_eq!(
            VIBE_DROP_SHADOW_OFFSET_Y, 4.0,
            "Drop shadow offset Y must be 4px"
        );
        assert_eq!(VIBE_DROP_SHADOW_BLUR, 26.0, "Drop shadow blur must be 26px");
        assert!(
            VIBE_DROP_SHADOW_COLOR.contains("38,36,37"),
            "Drop shadow color RGB must be 38,36,37"
        );
    }

    #[test]
    fn vibe_inner_shadow_params_match_figma() {
        assert_eq!(
            VIBE_INNER_SHADOW_BLUR, 13.1,
            "Inner shadow blur must be 13.1px"
        );
        assert!(
            VIBE_INNER_SHADOW_COLOR.contains("25,23,24"),
            "Inner shadow color RGB must be 25,23,24"
        );
    }

    #[test]
    fn vibe_screen_new_is_visible() {
        let screen = VibeScreen::new();
        assert!(screen.is_visible());
        assert_eq!(screen.state(), VibeScreenState::Visible);
        assert_eq!(screen.opacity(), 1.0);
    }

    #[test]
    fn vibe_screen_fade_out() {
        let mut screen = VibeScreen::new();
        screen.update(VibeScreenMessage::FadeOut);
        assert_eq!(screen.state(), VibeScreenState::FadingOut);
    }

    #[test]
    fn vibe_screen_fade_animation() {
        let mut screen = VibeScreen::new();
        screen.update(VibeScreenMessage::FadeOut);
        screen.update(VibeScreenMessage::AnimationTick(0.5));
        assert!(screen.opacity() < 1.0);
        assert!(screen.opacity() >= 0.5);
    }

    #[test]
    fn vibe_screen_fade_to_hidden() {
        let mut screen = VibeScreen::new();
        screen.update(VibeScreenMessage::FadeOut);
        screen.update(VibeScreenMessage::AnimationTick(2.0));
        assert_eq!(screen.state(), VibeScreenState::Hidden);
        assert!(!screen.is_visible());
    }

    #[test]
    fn vibe_screen_view_produces_element() {
        let screen = VibeScreen::new();
        let _view: Element<'_, VibeScreenMessage> = screen.view();
    }

    #[test]
    fn vibe_screen_with_opacity_clamped() {
        let screen = VibeScreen::new().with_opacity(2.0);
        assert_eq!(screen.opacity(), 1.0);

        let screen = VibeScreen::new().with_opacity(-0.5);
        assert_eq!(screen.opacity(), 0.0);

        let screen = VibeScreen::new().with_opacity(0.5);
        assert_eq!(screen.opacity(), 0.5);
    }
}
