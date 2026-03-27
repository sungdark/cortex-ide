//! Footer bar for Start Screen (48px height, Figma Node 1958:31525).

use super::dimensions::*;
use crate::fonts::FONT_FIGTREE;
use crate::icons::footer::{CHEVRON_LEFT, CHEVRON_RIGHT, GIT_BRANCH, INFO, TERMINAL};
use crate::theme::tokens::{RADIUS_8, SPACE_4, SPACE_8, TEXT_PRIMARY, TEXT_SECONDARY};

use iced::widget::{container, row, svg, text, Space};
use iced::{Alignment, Border, Color, Element, Length, Theme};

#[derive(Debug, Clone, Default)]
pub struct StartFooter {
    hovered_button: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartFooterMessage {
    LeftButtonClicked(usize),
    HelpClicked,
}

impl StartFooter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_hovered_button(mut self, index: Option<usize>) -> Self {
        self.hovered_button = index;
        self
    }

    pub fn view<Message: Clone + 'static>(&self) -> Element<'_, Message> {
        let left_buttons = self.view_left_buttons();
        let breadcrumb = self.view_breadcrumb();
        let spacer = Space::with_width(Length::Fill);
        let help_button = self.view_help_button();

        row![left_buttons, breadcrumb, spacer, help_button]
            .spacing(SPACE_8)
            .align_y(Alignment::Center)
            .width(Length::Fill)
            .height(Length::Fixed(FOOTER_HEIGHT as f32))
            .padding(SPACE_8)
            .into()
    }

    fn view_breadcrumb<Message: Clone + 'static>(&self) -> Element<'_, Message> {
        let items = ["Open Project", "src", "components"];
        let mut breadcrumb_row = row![].spacing(SPACE_4).align_y(Alignment::Center);

        for (i, item) in items.iter().enumerate() {
            let item_text = text(*item)
                .font(FONT_FIGTREE)
                .size(13)
                .style(|_theme: &Theme| text::Style {
                    color: Some(parse_color(TEXT_SECONDARY)),
                });

            let item_container = container(item_text)
                .padding([4, 8])
                .style(|_theme: &Theme| container::Style {
                    background: None,
                    border: Border {
                        radius: RADIUS_8.into(),
                        width: 0.0,
                        color: Color::TRANSPARENT,
                    },
                    ..Default::default()
                })
                .align_x(iced::alignment::Horizontal::Center)
                .align_y(iced::alignment::Vertical::Center);

            breadcrumb_row = breadcrumb_row.push(item_container);

            if i < items.len() - 1 {
                let chevron_svg =
                    svg::Svg::new(svg::Handle::from_memory(CHEVRON_RIGHT.as_bytes().to_vec()))
                        .width(Length::Fixed(16.0))
                        .height(Length::Fixed(16.0))
                        .style(|_theme: &Theme, _status: svg::Status| svg::Style {
                            color: Some(parse_color(TEXT_SECONDARY)),
                        });
                breadcrumb_row = breadcrumb_row.push(chevron_svg);
            }
        }

        breadcrumb_row.into()
    }

    fn view_left_buttons<Message: Clone + 'static>(&self) -> Element<'_, Message> {
        let btn1 = self.view_icon_button_svg(INFO);
        let btn2 = self.view_icon_button_svg(GIT_BRANCH);
        let btn3 = self.view_icon_button_svg(TERMINAL);

        row![btn1, btn2, btn3]
            .spacing(SPACE_8)
            .align_y(Alignment::Center)
            .into()
    }

    fn view_icon_button_svg<Message: Clone + 'static>(
        &self,
        icon_svg: &'static str,
    ) -> Element<'_, Message> {
        let icon = svg::Svg::new(svg::Handle::from_memory(icon_svg.as_bytes().to_vec()))
            .width(Length::Fixed(16.0))
            .height(Length::Fixed(16.0))
            .style(|_theme: &Theme, _status: svg::Status| svg::Style {
                color: Some(parse_color(TEXT_SECONDARY)),
            });

        container(icon)
            .width(Length::Fixed(FOOTER_BUTTON_SIZE as f32))
            .height(Length::Fixed(FOOTER_BUTTON_SIZE as f32))
            .style(|_theme: &Theme| container::Style {
                background: None,
                border: Border {
                    radius: FOOTER_BUTTON_RADIUS.into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..Default::default()
            })
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Center)
            .into()
    }

    fn view_help_button<Message: Clone + 'static>(&self) -> Element<'_, Message> {
        let chevron_svg = svg::Svg::new(svg::Handle::from_memory(CHEVRON_LEFT.as_bytes().to_vec()))
            .width(Length::Fixed(16.0))
            .height(Length::Fixed(16.0))
            .style(|_theme: &Theme, _status: svg::Status| svg::Style {
                color: Some(parse_color(TEXT_SECONDARY)),
            });

        let label = text("Code Navigation Help")
            .font(FONT_FIGTREE)
            .size(14)
            .style(|_theme: &Theme| text::Style {
                color: Some(parse_color(TEXT_PRIMARY)),
            });

        let terminal_svg = svg::Svg::new(svg::Handle::from_memory(TERMINAL.as_bytes().to_vec()))
            .width(Length::Fixed(16.0))
            .height(Length::Fixed(16.0))
            .style(|_theme: &Theme, _status: svg::Status| svg::Style {
                color: Some(parse_color(TEXT_SECONDARY)),
            });

        let content = row![chevron_svg, label, terminal_svg]
            .spacing(SPACE_8)
            .align_y(Alignment::Center);

        container(content)
            .width(Length::Fixed(FOOTER_HELP_BUTTON_WIDTH as f32))
            .height(Length::Fixed(FOOTER_HELP_BUTTON_HEIGHT as f32))
            .padding(SPACE_8)
            .style(|_theme: &Theme| container::Style {
                background: None,
                border: Border {
                    radius: RADIUS_8.into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..Default::default()
            })
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Center)
            .into()
    }
}

fn parse_color(hex: &str) -> Color {
    match Color::parse(hex) {
        Some(color) => color,
        None => {
            let hex = hex.strip_prefix('#').unwrap_or(hex);
            if hex.len() >= 6 {
                let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0);
                let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0);
                let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0);
                Color::from_rgb8(r, g, b)
            } else {
                Color::WHITE
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn footer_height_matches_figma() {
        assert_eq!(FOOTER_HEIGHT, 48);
    }

    #[test]
    fn footer_gap_matches_figma() {
        assert_eq!(FOOTER_GAP, 40);
    }

    #[test]
    fn footer_button_size_matches_figma() {
        assert_eq!(FOOTER_BUTTON_SIZE, 32);
    }

    #[test]
    fn footer_help_button_width_matches_figma() {
        assert_eq!(FOOTER_HELP_BUTTON_WIDTH, 176);
    }

    #[test]
    fn footer_default_no_hover() {
        let footer = StartFooter::new();
        assert!(footer.hovered_button.is_none());
    }

    #[test]
    fn footer_can_set_hover() {
        let footer = StartFooter::new().with_hovered_button(Some(1));
        assert_eq!(footer.hovered_button, Some(1));
    }

    #[test]
    fn footer_view_produces_element() {
        let footer = StartFooter::new();
        let _view: Element<'_, ()> = footer.view();
    }
}
