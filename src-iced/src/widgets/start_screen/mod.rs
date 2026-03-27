//! Start Screen widget (Figma Node 1958:31517).
//!
//! Canvas size: 1440x900px
//! Structure: Header (48px) + Main (sidebar + workspace) + Footer (48px)

pub mod dimensions;
pub mod footer;
pub mod header;
pub mod sidebar;
pub mod workspace;

use crate::theme::tokens::{BG_PRIMARY, SPACE_8};
pub use dimensions::*;
pub use footer::{StartFooter, StartFooterMessage};
pub use header::{StartHeader, StartHeaderMessage};
pub use sidebar::{SidebarButton, StartSidebar, StartSidebarMessage};
pub use workspace::{ActionCard, StartWorkspace, StartWorkspaceMessage};

use iced::widget::{column, container, mouse_area, row};
use iced::{Alignment, Background, Border, Color, Element, Length, Task, Theme};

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

    /// Updates the start screen state based on the given message.
    ///
    /// Routes messages to child components and handles state changes
    /// for sidebar selected index, workspace hovered card, and footer hovered button.
    pub fn update(&mut self, message: StartScreenMessage) -> Task<StartScreenMessage> {
        match message {
            StartScreenMessage::Header(msg) => {
                // Handle header messages (hover states, clicks)
                // Header actions (minimize, maximize, close, drag) are handled by the parent app
                self.header.update(msg);
                Task::none()
            }
            StartScreenMessage::Sidebar(msg) => {
                // Handle sidebar messages (update selected_index)
                match msg {
                    StartSidebarMessage::ButtonClicked(index) => {
                        self.sidebar = self.sidebar.clone().with_selected(Some(index));
                    }
                }
                Task::none()
            }
            StartScreenMessage::Workspace(msg) => {
                // Handle workspace messages (ai input, card hover)
                match msg {
                    StartWorkspaceMessage::CardClicked(index) => {
                        // Card clicked - state change handled here
                        // Future: trigger file open dialog
                        let _ = index;
                    }
                    StartWorkspaceMessage::CardHovered(index) => {
                        self.workspace = self.workspace.clone().with_hovered_card(index);
                    }
                    StartWorkspaceMessage::InputFocused => {
                        // Input focused - no state change needed yet
                    }
                    StartWorkspaceMessage::AiInputChanged(value) => {
                        self.workspace.ai_input_value = value;
                    }
                    StartWorkspaceMessage::AiInputSubmitted => {
                        // Submit AI prompt - clear input after submission
                        self.workspace.ai_input_value.clear();
                    }
                }
                Task::none()
            }
            StartScreenMessage::Footer(msg) => {
                // Handle footer messages (button hovers)
                match msg {
                    StartFooterMessage::ButtonHovered(index) => {
                        self.footer = self.footer.clone().with_hovered_button(Some(index));
                    }
                    StartFooterMessage::ButtonExited => {
                        self.footer = self.footer.clone().with_hovered_button(None);
                    }
                    StartFooterMessage::HelpClicked => {
                        // Help button has hover background, no click action needed
                    }
                }
                Task::none()
            }
        }
    }

    pub fn view(&self) -> Element<'_, StartScreenMessage> {
        let header = self.header.view().map(StartScreenMessage::Header);
        let main_content = self.view_main();
        let footer = self.footer.view().map(StartScreenMessage::Footer);

        let mut content_col = column![header, main_content, footer]
            .spacing(0)
            .align_x(Alignment::Center);

        if let Some(dropdown_idx) = self.header.active_dropdown() {
            let dropdown = StartHeader::view_dropdown(dropdown_idx).map(StartScreenMessage::Header);

            let dropdown_area = mouse_area(dropdown)
                .on_enter(StartScreenMessage::Header(
                    StartHeaderMessage::DropdownEntered,
                ))
                .on_exit(StartScreenMessage::Header(
                    StartHeaderMessage::DropdownExited,
                ));

            content_col = content_col.push(dropdown_area);
        }

        let container_widget = container(content_col)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_theme: &Theme| container::Style {
                background: Some(Background::Color(parse_color(BG_PRIMARY))),
                border: Border {
                    radius: SCREEN_RADIUS.into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..Default::default()
            });

        mouse_area(container_widget)
            .on_press(StartScreenMessage::Header(
                StartHeaderMessage::DropdownClosed,
            ))
            .into()
    }

    fn view_main(&self) -> Element<'_, StartScreenMessage> {
        let sidebar = self.sidebar.view().map(StartScreenMessage::Sidebar);
        let workspace = self.workspace.view().map(StartScreenMessage::Workspace);

        // 8px gap between sidebar and workspace for floating effect
        let main_row = row![sidebar, workspace]
            .spacing(SPACE_8)
            .align_y(Alignment::Start);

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

    #[test]
    fn update_sidebar_button_clicked() {
        let mut screen = StartScreen::new();
        let _ = screen.update(StartScreenMessage::Sidebar(
            StartSidebarMessage::ButtonClicked(2),
        ));
        assert_eq!(screen.sidebar.selected_index, Some(2));
    }

    #[test]
    fn update_workspace_ai_input_changed() {
        let mut screen = StartScreen::new();
        let _ = screen.update(StartScreenMessage::Workspace(
            StartWorkspaceMessage::AiInputChanged("Hello, AI!".to_string()),
        ));
        assert_eq!(screen.workspace.ai_input_value, "Hello, AI!");
    }

    #[test]
    fn update_workspace_ai_input_submitted() {
        let mut screen = StartScreen::new();
        screen.workspace.ai_input_value = "test input".to_string();
        let _ = screen.update(StartScreenMessage::Workspace(
            StartWorkspaceMessage::AiInputSubmitted,
        ));
        assert!(screen.workspace.ai_input_value.is_empty());
    }

    #[test]
    fn update_footer_button_hovered() {
        let mut screen = StartScreen::new();
        let _ = screen.update(StartScreenMessage::Footer(
            StartFooterMessage::ButtonHovered(1),
        ));
        assert_eq!(screen.footer.hovered_button, Some(1));
    }

    #[test]
    fn update_footer_button_exited() {
        let mut screen = StartScreen::new();
        screen.footer.hovered_button = Some(2);
        let _ = screen.update(StartScreenMessage::Footer(StartFooterMessage::ButtonExited));
        assert!(screen.footer.hovered_button.is_none());
    }
}
