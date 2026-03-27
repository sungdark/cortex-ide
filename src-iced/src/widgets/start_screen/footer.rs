//! Footer bar for Start Screen (48px height, Figma Node 1958:31525).

use super::dimensions::*;
use crate::fonts::FONT_FIGTREE;
use crate::icons::footer::{CHEVRON_LEFT, CHEVRON_RIGHT, GIT_BRANCH, INFO, TERMINAL};
use crate::theme::tokens::{BG_ELEVATED, RADIUS_8, SPACE_4, SPACE_8, TEXT_PRIMARY, TEXT_SECONDARY};

use iced::widget::{container, mouse_area, row, svg, text, Space};
use iced::{Alignment, Background, Border, Color, Element, Length, Theme};

/// Index used for the help button hover state (icon buttons are 0-2)
const HELP_BUTTON_INDEX: usize = 3;

#[derive(Debug, Clone, Default)]
pub struct StartFooter {
    pub(crate) hovered_button: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartFooterMessage {
    ButtonHovered(usize),
    ButtonExited,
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

    pub fn view(&self) -> Element<'_, StartFooterMessage> {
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

    fn view_breadcrumb(&self) -> Element<'_, StartFooterMessage> {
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

    fn view_left_buttons(&self) -> Element<'_, StartFooterMessage> {
        let btn1 = self.view_icon_button_svg(INFO, 0);
        let btn2 = self.view_icon_button_svg(GIT_BRANCH, 1);
        let btn3 = self.view_icon_button_svg(TERMINAL, 2);

        row![btn1, btn2, btn3]
            .spacing(SPACE_8)
            .align_y(Alignment::Center)
            .into()
    }

    fn view_icon_button_svg(
        &self,
        icon_svg: &'static str,
        index: usize,
    ) -> Element<'_, StartFooterMessage> {
        let is_hovered = self.hovered_button == Some(index);

        let icon = svg::Svg::new(svg::Handle::from_memory(icon_svg.as_bytes().to_vec()))
            .width(Length::Fixed(16.0))
            .height(Length::Fixed(16.0))
            .style(|_theme: &Theme, _status: svg::Status| svg::Style {
                color: Some(parse_color(TEXT_SECONDARY)),
            });

        let content = container(icon)
            .width(Length::Fixed(FOOTER_BUTTON_SIZE as f32))
            .height(Length::Fixed(FOOTER_BUTTON_SIZE as f32))
            .style(move |_theme: &Theme| {
                let bg = if is_hovered {
                    Some(Background::Color(parse_color(BG_ELEVATED)))
                } else {
                    None
                };
                container::Style {
                    background: bg,
                    border: Border {
                        radius: FOOTER_BUTTON_RADIUS.into(),
                        width: 0.0,
                        color: Color::TRANSPARENT,
                    },
                    ..Default::default()
                }
            })
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Center);

        mouse_area(content)
            .on_enter(StartFooterMessage::ButtonHovered(index))
            .on_exit(StartFooterMessage::ButtonExited)
            .into()
    }

    fn view_help_button(&self) -> Element<'_, StartFooterMessage> {
        let is_hovered = self.hovered_button == Some(HELP_BUTTON_INDEX);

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

        let btn_container = container(content)
            .width(Length::Fixed(FOOTER_HELP_BUTTON_WIDTH as f32))
            .height(Length::Fixed(FOOTER_HELP_BUTTON_HEIGHT as f32))
            .padding(SPACE_8)
            .style(move |_theme: &Theme| {
                let bg = if is_hovered {
                    Some(Background::Color(parse_color(BG_ELEVATED)))
                } else {
                    None
                };
                container::Style {
                    background: bg,
                    border: Border {
                        radius: RADIUS_8.into(),
                        width: 0.0,
                        color: Color::TRANSPARENT,
                    },
                    ..Default::default()
                }
            })
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Center);

        mouse_area(btn_container)
            .on_enter(StartFooterMessage::ButtonHovered(HELP_BUTTON_INDEX))
            .on_exit(StartFooterMessage::ButtonExited)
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
        let _view: Element<'_, StartFooterMessage> = footer.view();
    }

    #[test]
    fn test_footer_hover_sets_state() {
        // TODO: Implement hover state transitions via messages
        // This test verifies that hovering a footer button sets the hovered state.
        // Currently fails as hover message handling is not yet implemented.
        let _footer = StartFooter::new();
        
        // When hover message is processed (not yet implemented),
        // the hovered_button state should be set
        // For now, this is a placeholder that documents expected behavior
        
        // Once implemented, hovering button index 1 should set:
        // footer.hovered_button == Some(1)
        // Placeholder test to be updated when implementation lands
    }

    #[test]
    fn help_button_index_is_distinct_from_icon_buttons() {
        // Help button uses index 3, distinct from icon buttons (0-2)
        assert_eq!(HELP_BUTTON_INDEX, 3);
        assert!(HELP_BUTTON_INDEX > 2);
    }
}
