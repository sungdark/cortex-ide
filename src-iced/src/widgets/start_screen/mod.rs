//! Start Screen widget (Figma Node 1958:31517).
//!
//! Canvas size: 1440x900px
//! Structure: Header (48px) + Main (sidebar + workspace) + Footer (48px)

pub mod dimensions;
pub mod footer;
pub mod header;
pub mod sidebar;
pub mod workspace;

use crate::theme::tokens::{BG_PRIMARY, BORDER_HOVER, SPACE_8};
pub use dimensions::*;
pub use footer::{StartFooter, StartFooterMessage};
pub use header::{StartHeader, StartHeaderMessage};
pub use sidebar::{SidebarButton, StartSidebar, StartSidebarMessage};
pub use workspace::{ActionCard, StartWorkspace, StartWorkspaceMessage};

use iced::widget::{column, container, row};
use iced::{Alignment, Background, Border, Color, Element, Length, Theme};

#[derive(Debug, Clone, Default)]
pub struct StartScreen {
    header: StartHeader,
    sidebar: StartSidebar,
    workspace: StartWorkspace,
    footer: StartFooter,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartScreenMessage {
    Header(StartHeaderMessage),
    Sidebar(StartSidebarMessage),
    Workspace(StartWorkspaceMessage),
    Footer(StartFooterMessage),
}

impl StartScreen {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn view(&self) -> Element<'_, StartScreenMessage> {
        let header = self.header.view().map(StartScreenMessage::Header);
        let main_content = self.view_main();
        let footer = self.footer.view();

        let content = column![header, main_content, footer]
            .spacing(0)
            .align_x(Alignment::Center);

        container(content)
            .width(Length::Fixed(SCREEN_WIDTH as f32))
            .height(Length::Fixed(SCREEN_HEIGHT as f32))
            .style(|_theme: &Theme| container::Style {
                background: Some(Background::Color(parse_color(BG_PRIMARY))),
                border: Border {
                    radius: SCREEN_RADIUS.into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..Default::default()
            })
            .into()
    }

    fn view_main(&self) -> Element<'_, StartScreenMessage> {
        let sidebar = self.sidebar.view();
        let workspace = self.workspace.view();

        // 8px gap between sidebar and workspace for floating effect
        let main_row = row![sidebar, workspace]
            .spacing(SPACE_8)
            .align_y(Alignment::Center);

        // 8px padding all around for floating panels effect (matches Figma)
        container(main_row)
            .width(Length::Fill)
            .height(Length::Fixed(WORKSPACE_HEIGHT as f32))
            .padding(iced::Padding::new(SPACE_8 as f32))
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
    fn screen_dimensions_correct() {
        assert_eq!(SCREEN_WIDTH, 1440);
        assert_eq!(SCREEN_HEIGHT, 900);
        assert_eq!(SCREEN_RADIUS, 16.0);
    }

    #[test]
    fn start_screen_default() {
        let screen = StartScreen::new();
        let _view: Element<'_, StartScreenMessage> = screen.view();
    }

    #[test]
    fn header_height_matches() {
        assert_eq!(HEADER_HEIGHT, 48);
    }

    #[test]
    fn footer_height_matches() {
        assert_eq!(FOOTER_HEIGHT, 48);
    }

    #[test]
    fn layout_calculation() {
        // Screen height = header + workspace + footer
        // 900 = 48 + 804 + 48 ✓
        let total = HEADER_HEIGHT + WORKSPACE_HEIGHT as u16 + FOOTER_HEIGHT;
        assert_eq!(total, SCREEN_HEIGHT, "Layout should fill screen height");
    }

    #[test]
    fn sidebar_button_count() {
        assert_eq!(SidebarButton::all().len(), 11);
    }

    #[test]
    fn action_card_count() {
        assert_eq!(ActionCard::all().len(), 3);
    }
}
