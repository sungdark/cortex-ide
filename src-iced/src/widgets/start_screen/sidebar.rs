//! Sidebar for Start Screen (40px width, 400px height, Figma Node 1958:31520).

use super::dimensions::*;
use crate::icons::sidebar::{
    ACCOUNT, BOOK, BRUSH, FOLDER, GIT, GRID, MAP, PLAY, PLUGINS, SEARCH, USERS,
};
use crate::theme::tokens::{
    BG_ELEVATED, BG_SURFACE, BORDER_DEFAULT, ICON_DEFAULT, ICON_SELECTED, RADIUS_8,
};
use iced::widget::{button, column, container, svg};
use iced::{Alignment, Background, Border, Color, Element, Length, Theme};

#[derive(Debug, Clone, Default)]
pub struct StartSidebar {
    pub(crate) selected_index: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SidebarButton {
    Explorer,
    Search,
    Git,
    Debug,
    Extensions,
    Terminal,
    AI,
    Settings,
    Account,
    Help,
    Feedback,
}

impl SidebarButton {
    pub fn all() -> [Self; 11] {
        [
            Self::Explorer,
            Self::Search,
            Self::Git,
            Self::Debug,
            Self::Extensions,
            Self::Terminal,
            Self::AI,
            Self::Settings,
            Self::Account,
            Self::Help,
            Self::Feedback,
        ]
    }

    /// Returns the SVG icon data for this button
    pub fn icon_data(&self) -> &'static str {
        match self {
            Self::Explorer => FOLDER,
            Self::Search => SEARCH,
            Self::Git => GIT,
            Self::Debug => PLAY,
            Self::Extensions => PLUGINS,
            Self::Terminal => GRID,
            Self::AI => USERS,
            Self::Settings => BRUSH,
            Self::Account => ACCOUNT,
            Self::Help => BOOK,
            Self::Feedback => MAP,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartSidebarMessage {
    ButtonClicked(usize),
}

impl StartSidebar {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_selected(mut self, index: Option<usize>) -> Self {
        self.selected_index = index;
        self
    }

    pub fn view(&self) -> Element<'_, StartSidebarMessage> {
        let mut buttons = column![]
            .spacing(SIDEBAR_BUTTON_GAP)
            .align_x(Alignment::Center);

        for (index, button) in SidebarButton::all().iter().enumerate() {
            let is_selected = self.selected_index == Some(index);
            let btn = self.view_button(button, index, is_selected);
            buttons = buttons.push(btn);
        }

        // Inner button column (transparent background for buttons)
        let button_container = container(buttons)
            .padding(SIDEBAR_PADDING)
            .style(|_theme: &Theme| container::Style {
                background: None,
                border: Border {
                    radius: 0.0.into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..Default::default()
            })
            .align_x(iced::alignment::Horizontal::Center);

        // Outer floating container with BG_SURFACE background and BORDER_DEFAULT border
        container(button_container)
            .width(Length::Fixed(SIDEBAR_WIDTH as f32))
            .height(Length::Fixed(SIDEBAR_CONTAINER_HEIGHT as f32))
            .style(|_theme: &Theme| container::Style {
                background: Some(Background::Color(parse_color(BG_SURFACE))),
                border: Border {
                    radius: SIDEBAR_RADIUS.into(),
                    width: 1.0,
                    color: parse_color(BORDER_DEFAULT),
                },
                ..Default::default()
            })
            .align_x(iced::alignment::Horizontal::Center)
            .into()
    }

    fn view_button(
        &self,
        btn: &SidebarButton,
        index: usize,
        is_selected: bool,
    ) -> Element<'_, StartSidebarMessage> {
        let icon_color = if is_selected {
            parse_color(ICON_SELECTED)
        } else {
            parse_color(ICON_DEFAULT)
        };

        let icon_svg = svg::Svg::new(svg::Handle::from_memory(
            btn.icon_data().as_bytes().to_vec(),
        ))
        .width(Length::Fixed(16.0))
        .height(Length::Fixed(16.0))
        .style(move |_theme: &Theme, _status: svg::Status| svg::Style {
            color: Some(icon_color),
        });

        button(icon_svg)
            .style(move |_theme: &Theme, status: button::Status| {
                let bg = match status {
                    button::Status::Hovered => parse_color(BG_ELEVATED),
                    _ => Color::TRANSPARENT,
                };
                button::Style {
                    background: Some(Background::Color(bg)),
                    border: Border {
                        radius: RADIUS_8.into(),
                        width: 0.0,
                        color: Color::TRANSPARENT,
                    },
                    ..Default::default()
                }
            })
            .padding(0)
            .width(Length::Fixed(SIDEBAR_BUTTON_SIZE as f32))
            .height(Length::Fixed(SIDEBAR_BUTTON_SIZE as f32))
            .on_press(StartSidebarMessage::ButtonClicked(index))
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
    fn sidebar_width_matches_figma() {
        assert_eq!(SIDEBAR_WIDTH, 40);
    }

    #[test]
    fn sidebar_height_matches_figma() {
        assert_eq!(SIDEBAR_CONTAINER_HEIGHT, 400);
    }

    #[test]
    fn sidebar_button_count_is_11() {
        assert_eq!(SidebarButton::all().len(), 11);
    }

    #[test]
    fn sidebar_default_no_selection() {
        let sidebar = StartSidebar::new();
        assert!(sidebar.selected_index.is_none());
    }

    #[test]
    fn sidebar_can_set_selection() {
        let sidebar = StartSidebar::new().with_selected(Some(2));
        assert_eq!(sidebar.selected_index, Some(2));
    }

    #[test]
    fn sidebar_view_produces_element() {
        let sidebar = StartSidebar::new();
        let _view: Element<'_, StartSidebarMessage> = sidebar.view();
    }

    #[test]
    fn sidebar_icon_data_is_valid_svg() {
        for button in SidebarButton::all() {
            let icon_data = button.icon_data();
            assert!(icon_data.starts_with("<svg"), "Icon should start with <svg");
            assert!(icon_data.contains("</svg>"), "Icon should end with </svg>");
        }
    }
}
