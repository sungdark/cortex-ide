use crate::theme::tokens::{
    BG_PRIMARY, BORDER_DEFAULT, FONT_SIZE_BODY, RADIUS_24, SOURCE_CONTROL_HEADER_HEIGHT,
    SOURCE_CONTROL_PANEL_HEIGHT, SOURCE_CONTROL_PANEL_WIDTH, SPACE_12, SPACE_16, TEXT_PRIMARY,
    TEXT_SECONDARY,
};
use iced::widget::{button, column, container, row, text};
use iced::{Alignment, Background, Border, Color, Element, Length, Theme};

use super::EmptyState;

pub struct SourceControlPanel {
    branch: String,
    empty_state: EmptyState,
    is_empty: bool,
}

#[derive(Debug, Clone)]
pub enum SourceControlMessage {
    SelectBranch,
    Refresh,
}

impl SourceControlPanel {
    pub fn new() -> Self {
        Self {
            branch: "main".to_string(),
            empty_state: EmptyState::new(),
            is_empty: true,
        }
    }

    pub fn with_branch(mut self, branch: impl Into<String>) -> Self {
        self.branch = branch.into();
        self
    }

    pub fn with_files(mut self, has_files: bool) -> Self {
        self.is_empty = !has_files;
        self
    }

    pub fn update(&mut self, message: SourceControlMessage) {
        match message {
            SourceControlMessage::SelectBranch | SourceControlMessage::Refresh => {}
        }
    }

    fn view_branch_header(&self) -> Element<'_, SourceControlMessage> {
        let branch_icon = text("⎇")
            .size(14)
            .color(crate::theme::tokens::parse_color(TEXT_PRIMARY));

        let branch_btn = button(
            row![branch_icon, text(&self.branch).size(FONT_SIZE_BODY)]
                .spacing(SPACE_12)
                .align_y(Alignment::Center),
        )
        .padding([SPACE_12, SPACE_16])
        .on_press(SourceControlMessage::SelectBranch)
        .style(|_theme: &Theme, _status: button::Status| button::Style {
            background: Some(Background::Color(Color::TRANSPARENT)),
            text_color: crate::theme::tokens::parse_color(TEXT_PRIMARY),
            border: Border {
                radius: 8.0.into(),
                width: 1.0,
                color: crate::theme::tokens::parse_color(BORDER_DEFAULT),
            },
            ..Default::default()
        });

        let actions = row![].spacing(SPACE_12);

        row![branch_btn, actions]
            .spacing(SPACE_12)
            .align_y(Alignment::Center)
            .width(Length::Fill)
            .into()
    }

    fn view_header(&self) -> Element<'_, SourceControlMessage> {
        container(self.view_branch_header())
            .padding([SPACE_12, SPACE_16])
            .width(Length::Fill)
            .height(SOURCE_CONTROL_HEADER_HEIGHT)
            .style(|_theme: &Theme| container::Style {
                background: Some(Background::Color(Color::TRANSPARENT)),
                text_color: None,
                border: Border {
                    radius: 0.0.into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                shadow: Default::default(),
                snap: true,
            })
            .into()
    }

    pub fn view(&self) -> Element<'_, SourceControlMessage> {
        let header = self.view_header();

        let content: Element<'_, SourceControlMessage> = if self.is_empty {
            container(
                self.empty_state
                    .view()
                    .map(|_| SourceControlMessage::Refresh),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
        } else {
            text("Files changed")
                .size(FONT_SIZE_BODY)
                .color(crate::theme::tokens::parse_color(TEXT_SECONDARY))
                .into()
        };

        let layout = column![header, content].spacing(0).height(Length::Fill);

        container(layout)
            .width(SOURCE_CONTROL_PANEL_WIDTH)
            .height(SOURCE_CONTROL_PANEL_HEIGHT)
            .style(|_theme: &Theme| container::Style {
                background: Some(Background::Color(crate::theme::tokens::parse_color(
                    BG_PRIMARY,
                ))),
                text_color: None,
                border: Border {
                    radius: RADIUS_24.into(),
                    width: 1.0,
                    color: crate::theme::tokens::parse_color(BORDER_DEFAULT),
                },
                shadow: iced::Shadow {
                    color: Color::from_rgba(0.26, 0.24, 0.25, 0.38),
                    offset: iced::Vector::new(0.0, 4.0),
                    blur_radius: 26.0,
                },
                snap: true,
            })
            .into()
    }
}

impl Default for SourceControlPanel {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_creation() {
        let panel = SourceControlPanel::new();
        assert!(panel.is_empty);
        assert_eq!(panel.branch, "main");
    }

    #[test]
    fn panel_with_custom_branch() {
        let panel = SourceControlPanel::new().with_branch("develop");
        assert_eq!(panel.branch, "develop");
    }

    #[test]
    fn panel_with_files() {
        let panel = SourceControlPanel::new().with_files(true);
        assert!(!panel.is_empty);
    }

    #[test]
    fn panel_dimensions_match_figma() {
        assert_eq!(SOURCE_CONTROL_PANEL_WIDTH, 1543.0);
        assert_eq!(SOURCE_CONTROL_PANEL_HEIGHT, 929.0);
    }

    #[test]
    fn panel_corner_radius_matches_figma() {
        assert_eq!(RADIUS_24, 24.0);
    }

    #[test]
    fn panel_colors_match_figma() {
        assert_eq!(BG_PRIMARY, "#141415");
        assert_eq!(BORDER_DEFAULT, "#2E2F31");
    }

    #[test]
    fn panel_header_height_matches_figma() {
        assert_eq!(SOURCE_CONTROL_HEADER_HEIGHT, 56.0);
    }

    #[test]
    fn panel_view_renders() {
        let panel = SourceControlPanel::new();
        let _view: Element<'_, SourceControlMessage> = panel.view();
    }
}
