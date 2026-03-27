//! Header bar for Start Screen (48px height, Figma Node 1958:31518).

use super::dimensions::*;
use crate::fonts::FONT_FIGTREE;
use crate::icons::header::{
    CHEVRON_DOWN, CLOSE_16, COPY_16, LAYOUT_FULLSCREEN, LAYOUT_PANEL, LAYOUT_SPLIT, MINIMIZE_16,
};
use crate::icons::sidebar::HOME;
use crate::theme::tokens::{
    BG_SURFACE, BORDER_DEFAULT, ICON_ACTION, ICON_DEFAULT, RADIUS_12, RADIUS_4, RADIUS_8, SPACE_12,
    SPACE_4, TEXT_PRIMARY, TEXT_SECONDARY,
};

use iced::widget::{button, container, mouse_area, row, svg, text};
use iced::{Alignment, Background, Border, Color, Element, Length, Theme};

/// Menu items for the header navigation
const MENU_ITEMS: [&str; 10] = [
    "File",
    "Edit",
    "Selection",
    "View",
    "Go",
    "Terminal",
    "Run",
    "Git",
    "Developer",
    "Help",
];

#[derive(Debug, Clone, Default)]
pub struct StartHeader {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartHeaderMessage {
    VibeClicked,
    IdeClicked,
    OpenFileClicked,
    MenuClicked(usize),
    MinimizeClicked,
    MaximizeClicked,
    CloseClicked,
    DragWindow,
}

impl StartHeader {
    pub fn new() -> Self {
        Self {}
    }

    pub fn view(&self) -> Element<'_, StartHeaderMessage> {
        let left_section = self.view_left_section();
        let right_section = self.view_right_section();

        let content = row![left_section, right_section]
            .spacing(HEADER_GAP)
            .align_y(Alignment::Center)
            .width(Length::Fill)
            .height(Length::Fixed(HEADER_HEIGHT as f32));

        mouse_area(content)
            .on_press(StartHeaderMessage::DragWindow)
            .into()
    }

    fn view_left_section(&self) -> Element<'_, StartHeaderMessage> {
        let logo = self.view_logo();
        let breadcrumb = self.view_breadcrumb();
        let open_file_btn = self.view_open_file_button();
        let menu_bar = self.view_menu_bar();

        row![logo, breadcrumb, open_file_btn, menu_bar]
            .spacing(SPACE_12)
            .align_y(Alignment::Center)
            .into()
    }

    fn view_menu_bar(&self) -> Element<'_, StartHeaderMessage> {
        let mut menu_row = row![].spacing(SPACE_4).align_y(Alignment::Center);

        for menu_item in MENU_ITEMS.iter() {
            let item_text = text(*menu_item)
                .font(FONT_FIGTREE)
                .size(13)
                .style(|_theme: &Theme| text::Style {
                    color: Some(parse_color(TEXT_SECONDARY)),
                });

            let item_container = container(item_text)
                .padding([MENU_ITEM_PADDING_V as f32, MENU_ITEM_PADDING_H as f32])
                .style(|_theme: &Theme| container::Style {
                    background: None,
                    border: Border {
                        radius: 4.0.into(),
                        width: 0.0,
                        color: Color::TRANSPARENT,
                    },
                    ..Default::default()
                })
                .align_x(iced::alignment::Horizontal::Center)
                .align_y(iced::alignment::Vertical::Center);

            menu_row = menu_row.push(item_container);
        }

        menu_row.into()
    }

    fn view_logo(&self) -> Element<'_, StartHeaderMessage> {
        let logo_svg = svg::Svg::new(svg::Handle::from_memory(HOME.as_bytes().to_vec()))
            .width(Length::Fixed(16.0))
            .height(Length::Fixed(16.0))
            .style(|_theme: &Theme, _status: svg::Status| svg::Style {
                color: Some(parse_color(TEXT_PRIMARY)),
            });

        container(logo_svg)
            .width(Length::Fixed(LOGO_SIZE as f32))
            .height(Length::Fixed(LOGO_SIZE as f32))
            .style(|_theme: &Theme| container::Style {
                background: Some(Background::Color(parse_color(BG_SURFACE))),
                border: Border {
                    radius: RADIUS_12.into(),
                    width: 1.0,
                    color: parse_color(BORDER_DEFAULT),
                },
                ..Default::default()
            })
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Center)
            .into()
    }

    fn view_breadcrumb(&self) -> Element<'_, StartHeaderMessage> {
        let vibe_text = text("Vibe ")
            .font(FONT_FIGTREE)
            .size(13)
            .style(|_theme: &Theme| text::Style {
                color: Some(parse_color(TEXT_SECONDARY)),
            });

        let ide_text = text("IDE")
            .font(FONT_FIGTREE)
            .size(13)
            .style(|_theme: &Theme| text::Style {
                color: Some(parse_color(TEXT_PRIMARY)),
            });

        let content = row![vibe_text, ide_text]
            .spacing(SPACE_4)
            .align_y(Alignment::Center);

        container(content)
            .width(Length::Fixed(TAB_CONTAINER_WIDTH as f32))
            .height(Length::Fixed(32.0))
            .style(|_theme: &Theme| container::Style {
                background: Some(Background::Color(parse_color(BG_SURFACE))),
                border: Border {
                    radius: RADIUS_8.into(),
                    width: 1.0,
                    color: parse_color(BORDER_DEFAULT),
                },
                ..Default::default()
            })
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Center)
            .into()
    }

    fn view_open_file_button(&self) -> Element<'_, StartHeaderMessage> {
        let btn_text = text("Open File")
            .font(FONT_FIGTREE)
            .size(13.0)
            .style(|_theme: &Theme| text::Style {
                color: Some(parse_color(TEXT_PRIMARY)),
            });
        let chevron_svg = svg::Svg::new(svg::Handle::from_memory(CHEVRON_DOWN.as_bytes().to_vec()))
            .width(Length::Fixed(12.0))
            .height(Length::Fixed(12.0))
            .style(|_theme: &Theme, _status: svg::Status| svg::Style {
                color: Some(parse_color(TEXT_SECONDARY)),
            });
        let content = row![btn_text, chevron_svg]
            .spacing(4)
            .align_y(Alignment::Center);
        container(content)
            .width(Length::Fixed(OPEN_FILE_BUTTON_WIDTH as f32))
            .height(Length::Fixed(32.0))
            .style(|_theme: &Theme| container::Style {
                background: Some(Background::Color(parse_color(BG_SURFACE))),
                border: Border {
                    radius: RADIUS_8.into(),
                    width: 1.0,
                    color: parse_color(BORDER_DEFAULT),
                },
                ..Default::default()
            })
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Center)
            .into()
    }

    fn view_right_section(&self) -> Element<'_, StartHeaderMessage> {
        let layout_toggles = self.view_layout_toggles();
        let window_controls = self.view_window_controls();

        row![layout_toggles, window_controls]
            .spacing(SPACE_12)
            .align_y(Alignment::Center)
            .into()
    }

    fn view_layout_toggles(&self) -> Element<'_, StartHeaderMessage> {
        let panel_btn = self.view_layout_button(LAYOUT_PANEL);
        let split_btn = self.view_layout_button(LAYOUT_SPLIT);
        let fullscreen_btn = self.view_layout_button(LAYOUT_FULLSCREEN);

        row![panel_btn, split_btn, fullscreen_btn]
            .spacing(SPACE_4)
            .align_y(Alignment::Center)
            .into()
    }

    fn view_layout_button(&self, icon_svg: &'static str) -> Element<'_, StartHeaderMessage> {
        let icon = svg::Svg::new(svg::Handle::from_memory(icon_svg.as_bytes().to_vec()))
            .width(Length::Fixed(16.0))
            .height(Length::Fixed(16.0))
            .style(|_theme: &Theme, _status: svg::Status| svg::Style {
                color: Some(parse_color(ICON_DEFAULT)),
            });

        container(icon)
            .width(Length::Fixed(20.0))
            .height(Length::Fixed(20.0))
            .style(|_theme: &Theme| container::Style {
                background: None,
                border: Border {
                    radius: RADIUS_4.into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..Default::default()
            })
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Center)
            .into()
    }

    fn view_window_controls(&self) -> Element<'_, StartHeaderMessage> {
        let minimize_icon =
            svg::Svg::new(svg::Handle::from_memory(MINIMIZE_16.as_bytes().to_vec()))
                .width(Length::Fixed(16.0))
                .height(Length::Fixed(16.0))
                .style(|_theme: &Theme, _status: svg::Status| svg::Style {
                    color: Some(parse_color(ICON_ACTION)),
                });

        let maximize_icon = svg::Svg::new(svg::Handle::from_memory(COPY_16.as_bytes().to_vec()))
            .width(Length::Fixed(16.0))
            .height(Length::Fixed(16.0))
            .style(|_theme: &Theme, _status: svg::Status| svg::Style {
                color: Some(parse_color(ICON_ACTION)),
            });

        let close_icon = svg::Svg::new(svg::Handle::from_memory(CLOSE_16.as_bytes().to_vec()))
            .width(Length::Fixed(16.0))
            .height(Length::Fixed(16.0))
            .style(|_theme: &Theme, _status: svg::Status| svg::Style {
                color: Some(parse_color(ICON_ACTION)),
            });

        row![
            button(minimize_icon)
                .on_press(StartHeaderMessage::MinimizeClicked)
                .style(|_theme: &Theme, status: button::Status| {
                    let bg = match status {
                        button::Status::Hovered => parse_color("#3B3B3F"),
                        _ => Color::TRANSPARENT,
                    };
                    button::Style {
                        background: Some(Background::Color(bg)),
                        ..Default::default()
                    }
                })
                .padding(0)
                .width(Length::Fixed(WINDOW_CONTROL_WIDTH as f32))
                .height(Length::Fixed(HEADER_HEIGHT as f32)),
            button(maximize_icon)
                .on_press(StartHeaderMessage::MaximizeClicked)
                .style(|_theme: &Theme, status: button::Status| {
                    let bg = match status {
                        button::Status::Hovered => parse_color("#3B3B3F"),
                        _ => Color::TRANSPARENT,
                    };
                    button::Style {
                        background: Some(Background::Color(bg)),
                        ..Default::default()
                    }
                })
                .padding(0)
                .width(Length::Fixed(WINDOW_CONTROL_WIDTH as f32))
                .height(Length::Fixed(HEADER_HEIGHT as f32)),
            button(close_icon)
                .on_press(StartHeaderMessage::CloseClicked)
                .style(|_theme: &Theme, status: button::Status| {
                    let bg = match status {
                        button::Status::Hovered => parse_color("#3B3B3F"),
                        _ => Color::TRANSPARENT,
                    };
                    button::Style {
                        background: Some(Background::Color(bg)),
                        ..Default::default()
                    }
                })
                .padding(0)
                .width(Length::Fixed(WINDOW_CONTROL_WIDTH as f32))
                .height(Length::Fixed(HEADER_HEIGHT as f32)),
        ]
        .spacing(0)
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
    fn header_height_matches_figma() {
        assert_eq!(HEADER_HEIGHT, 48);
    }

    #[test]
    fn header_gap_matches_figma() {
        assert_eq!(HEADER_GAP, 609);
    }

    #[test]
    fn start_header_view_produces_element() {
        let header = StartHeader::new();
        let _view: Element<'_, StartHeaderMessage> = header.view();
    }

    #[test]
    fn header_menu_item_count_is_10() {
        assert_eq!(MENU_ITEMS.len(), 10);
    }
}
