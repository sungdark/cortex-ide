use crate::theme::tokens::{
    ACCENT_BLUE, BG_SEGMENT, ICON_ACTION, LOGO_SIZE, RADIUS_10, RADIUS_12, RADIUS_6, SPACE_44,
    SPACE_8, TOGGLE_HEIGHT, TOGGLE_SEGMENT_WIDTH,
};
use iced::border::Radius;
use iced::widget::{container, row, text};
use iced::{Background, Border, Color, Element, Length, Theme};

pub const HEADER_HEIGHT: f32 = 56.0;
pub const HEADER_GAP: f32 = SPACE_44;
pub const LEFT_SECTION_GAP: f32 = SPACE_8;
pub const TOGGLE_WIDTH: u16 = 92;
pub const INDICATOR_WIDTH: u16 = 42;
pub const INDICATOR_HEIGHT: u16 = 28;
pub const WINDOW_BUTTON_SIZE: u16 = 56;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToggleState {
    #[default]
    Vibe,
    Ide,
}

pub struct Header {
    pub toggle_state: ToggleState,
}

impl Default for Header {
    fn default() -> Self {
        Self::new()
    }
}

impl Header {
    pub fn new() -> Self {
        Self {
            toggle_state: ToggleState::Vibe,
        }
    }

    pub fn with_toggle_state(mut self, state: ToggleState) -> Self {
        self.toggle_state = state;
        self
    }

    pub const fn height() -> f32 {
        HEADER_HEIGHT
    }

    pub const fn gap() -> f32 {
        HEADER_GAP
    }

    pub fn view<Message: Clone + 'static>(&self) -> Element<'_, Message> {
        let logo = self.view_logo();
        let toggle = self.view_toggle();
        let controls = self.view_controls();

        row![
            row![logo, toggle]
                .spacing(LEFT_SECTION_GAP as f32)
                .align_y(iced::Alignment::Center),
            controls
        ]
        .spacing(HEADER_GAP as f32)
        .align_y(iced::Alignment::Center)
        .width(Length::Fill)
        .into()
    }

    fn view_logo<Message: Clone + 'static>(&self) -> Element<'_, Message> {
        let logo_text = text("C").size(20).style(|_theme: &Theme| text::Style {
            color: Some(crate::theme::tokens::parse_color_or(
                ICON_ACTION,
                Color::WHITE,
            )),
        });

        container(logo_text)
            .width(Length::Fixed(LOGO_SIZE as f32))
            .height(Length::Fixed(LOGO_SIZE as f32))
            .style(|_theme: &Theme| container::Style {
                background: Some(Background::Color(Color::TRANSPARENT)),
                border: Border {
                    radius: RADIUS_12.into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..Default::default()
            })
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Center)
            .into()
    }

    fn view_toggle<Message: Clone + 'static>(&self) -> Element<'_, Message> {
        let vibe_segment = self.view_vibe_segment();
        let ide_segment = self.view_ide_segment();

        row![vibe_segment, ide_segment]
            .spacing(0)
            .width(Length::Fixed(TOGGLE_WIDTH as f32))
            .height(Length::Fixed(TOGGLE_HEIGHT as f32))
            .into()
    }

    fn view_vibe_segment<Message: Clone + 'static>(&self) -> Element<'_, Message> {
        let is_active = self.toggle_state == ToggleState::Vibe;
        let segment_bg = crate::theme::tokens::parse_color_or(
            BG_SEGMENT,
            Color::from_rgba8(0x1A, 0x1B, 0x1F, 1.0),
        );

        let indicator = if is_active {
            let active_color = crate::theme::tokens::parse_color_or(
                ACCENT_BLUE,
                Color::from_rgba8(0x26, 0x6F, 0xCF, 1.0),
            );
            let label = text("Vibe").size(13.0);
            container(label)
                .width(Length::Fixed(INDICATOR_WIDTH as f32))
                .height(Length::Fixed(INDICATOR_HEIGHT as f32))
                .style(move |_theme: &Theme| container::Style {
                    background: Some(Background::Color(active_color)),
                    border: Border {
                        radius: Radius {
                            top_left: RADIUS_10,
                            top_right: 0.0,
                            bottom_right: 0.0,
                            bottom_left: RADIUS_10,
                        },
                        width: 0.0,
                        color: Color::TRANSPARENT,
                    },
                    ..Default::default()
                })
                .align_x(iced::alignment::Horizontal::Center)
                .align_y(iced::alignment::Vertical::Center)
        } else {
            let label = text("Vibe").size(13.0);
            container(label)
                .width(Length::Fixed(INDICATOR_WIDTH as f32))
                .height(Length::Fixed(INDICATOR_HEIGHT as f32))
                .style(|_theme: &Theme| container::Style {
                    background: None,
                    ..Default::default()
                })
                .align_x(iced::alignment::Horizontal::Center)
                .align_y(iced::alignment::Vertical::Center)
        };

        container(indicator)
            .width(Length::Fixed(TOGGLE_SEGMENT_WIDTH as f32))
            .height(Length::Fixed(TOGGLE_HEIGHT as f32))
            .style(move |_theme: &Theme| container::Style {
                background: Some(Background::Color(segment_bg)),
                border: Border {
                    radius: Radius {
                        top_left: RADIUS_6,
                        top_right: 0.0,
                        bottom_right: 0.0,
                        bottom_left: RADIUS_6,
                    },
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..Default::default()
            })
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Center)
            .into()
    }

    fn view_ide_segment<Message: Clone + 'static>(&self) -> Element<'_, Message> {
        let is_active = self.toggle_state == ToggleState::Ide;
        let segment_bg = crate::theme::tokens::parse_color_or(
            BG_SEGMENT,
            Color::from_rgba8(0x1A, 0x1B, 0x1F, 1.0),
        );

        let indicator = if is_active {
            let active_color = crate::theme::tokens::parse_color_or(
                ACCENT_BLUE,
                Color::from_rgba8(0x26, 0x6F, 0xCF, 1.0),
            );
            let label = text("IDE").size(13.0);
            container(label)
                .width(Length::Fixed(INDICATOR_WIDTH as f32))
                .height(Length::Fixed(INDICATOR_HEIGHT as f32))
                .style(move |_theme: &Theme| container::Style {
                    background: Some(Background::Color(active_color)),
                    border: Border {
                        radius: Radius {
                            top_left: 0.0,
                            top_right: RADIUS_10,
                            bottom_right: RADIUS_10,
                            bottom_left: 0.0,
                        },
                        width: 0.0,
                        color: Color::TRANSPARENT,
                    },
                    ..Default::default()
                })
                .align_x(iced::alignment::Horizontal::Center)
                .align_y(iced::alignment::Vertical::Center)
        } else {
            let label = text("IDE").size(13.0);
            container(label)
                .width(Length::Fixed(INDICATOR_WIDTH as f32))
                .height(Length::Fixed(INDICATOR_HEIGHT as f32))
                .style(|_theme: &Theme| container::Style {
                    background: None,
                    ..Default::default()
                })
                .align_x(iced::alignment::Horizontal::Center)
                .align_y(iced::alignment::Vertical::Center)
        };

        container(indicator)
            .width(Length::Fixed(TOGGLE_SEGMENT_WIDTH as f32))
            .height(Length::Fixed(TOGGLE_HEIGHT as f32))
            .style(move |_theme: &Theme| container::Style {
                background: Some(Background::Color(segment_bg)),
                border: Border {
                    radius: Radius {
                        top_left: 0.0,
                        top_right: RADIUS_6,
                        bottom_right: RADIUS_6,
                        bottom_left: 0.0,
                    },
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..Default::default()
            })
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Center)
            .into()
    }

    fn view_controls<Message: Clone + 'static>(&self) -> Element<'_, Message> {
        let minimize = self.view_control_button("−");
        let maximize = self.view_control_button("□");
        let close = self.view_control_button("×");

        row![minimize, maximize, close]
            .spacing(0)
            .align_y(iced::Alignment::Center)
            .into()
    }

    fn view_control_button<Message: Clone + 'static>(
        &self,
        symbol: &'static str,
    ) -> Element<'_, Message> {
        let btn_text = text(symbol).size(16).style(|_theme: &Theme| text::Style {
            color: Some(crate::theme::tokens::parse_color_or(
                ICON_ACTION,
                Color::WHITE,
            )),
        });

        container(btn_text)
            .width(Length::Fixed(WINDOW_BUTTON_SIZE as f32))
            .height(Length::Fixed(HEADER_HEIGHT as f32))
            .style(|_theme: &Theme| container::Style {
                background: None,
                ..Default::default()
            })
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Center)
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_height_is_56px() {
        assert_eq!(Header::height(), 56.0);
    }

    #[test]
    fn header_gap_is_44px() {
        assert_eq!(Header::gap(), 44.0);
    }

    #[test]
    fn header_default_is_vibe_mode() {
        let header = Header::new();
        assert_eq!(header.toggle_state, ToggleState::Vibe);
    }

    #[test]
    fn header_can_switch_to_ide_mode() {
        let header = Header::new().with_toggle_state(ToggleState::Ide);
        assert_eq!(header.toggle_state, ToggleState::Ide);
    }

    #[test]
    fn header_view_produces_element() {
        let header = Header::new();
        let _view: Element<'_, ()> = header.view();
    }

    #[test]
    fn toggle_width_is_92px() {
        assert_eq!(TOGGLE_WIDTH, 92);
    }

    #[test]
    fn window_button_size_is_56px() {
        assert_eq!(WINDOW_BUTTON_SIZE, 56);
    }
}
