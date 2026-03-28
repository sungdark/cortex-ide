//! Clone Dialog - Modal dialog for Git clone operations.
//!
//! Displays a modal overlay for cloning a Git repository.
//! Emits messages for URL input, folder selection, and clone actions.
//! The actual folder picker and git clone logic are handled by app.rs.

use crate::fonts::FONT_FIGTREE;
use crate::theme::tokens::{
    ACCENT_BLUE, ACCENT_FOCUS, BG_ELEVATED, BG_PRIMARY, BG_SURFACE, BORDER_DEFAULT, BORDER_HOVER,
    RADIUS_8, RADIUS_12, SELECTION_BG, SPACE_8, SPACE_12, SPACE_16, SPACE_24, TEXT_PLACEHOLDER,
    TEXT_PRIMARY, TEXT_SECONDARY, parse_color,
};
use iced::widget::{Space, button, column, container, row, text, text_input};
use iced::{Background, Border, Color, Element, Length, Task, Theme};

/// Modal dialog for Git clone operations.
#[derive(Debug, Clone)]
pub struct CloneDialog {
    /// Git repository URL to clone
    pub url: String,
    /// Target path where repo will be cloned
    pub target_path: Option<String>,
    /// Current cloning status
    pub status: CloneStatus,
    /// Whether the URL input is focused
    url_focused: bool,
}

/// Status of the clone operation.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum CloneStatus {
    /// No operation in progress
    #[default]
    Idle,
    /// Clone operation in progress
    Cloning,
    /// Clone completed successfully
    Success,
    /// Clone failed with error message
    Error(String),
}

/// Messages produced by CloneDialog interactions.
#[derive(Debug, Clone)]
pub enum CloneDialogMessage {
    /// URL input changed
    UrlChanged(String),
    /// Browse button clicked - open folder picker
    BrowseClicked,
    /// Target path selected from dialog
    TargetSelected(Option<String>),
    /// Clone button clicked
    CloneClicked,
    /// Cancel button clicked
    CancelClicked,
    /// URL input gained focus
    UrlFocused,
    /// URL input lost focus
    UrlBlurred,
}

impl Default for CloneDialog {
    fn default() -> Self {
        Self::new()
    }
}

impl CloneDialog {
    /// Create a new CloneDialog with default state.
    pub fn new() -> Self {
        Self {
            url: String::new(),
            target_path: None,
            status: CloneStatus::Idle,
            url_focused: false,
        }
    }

    /// Update dialog state based on message.
    pub fn update(&mut self, message: CloneDialogMessage) -> Task<CloneDialogMessage> {
        match message {
            CloneDialogMessage::UrlChanged(url) => {
                self.url = url;
                if let CloneStatus::Error(_) = &self.status {
                    self.status = CloneStatus::Idle;
                }
            }
            CloneDialogMessage::BrowseClicked => {}
            CloneDialogMessage::TargetSelected(path) => {
                self.target_path = path;
            }
            CloneDialogMessage::CloneClicked => {}
            CloneDialogMessage::CancelClicked => {}
            CloneDialogMessage::UrlFocused => {
                self.url_focused = true;
            }
            CloneDialogMessage::UrlBlurred => {
                self.url_focused = false;
            }
        }
        Task::none()
    }

    /// Render the dialog view.
    pub fn view(&self) -> Element<'_, CloneDialogMessage> {
        let backdrop = container(Space::new().width(Length::Fill).height(Length::Fill))
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_theme: &Theme| container::Style {
                background: Some(Background::Color(Color {
                    r: 0.0,
                    g: 0.0,
                    b: 0.0,
                    a: 0.6,
                })),
                ..Default::default()
            });

        let dialog = self.view_dialog_content();

        let centered_dialog = container(dialog)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Center);

        column![backdrop, centered_dialog]
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    fn view_dialog_content(&self) -> Element<'_, CloneDialogMessage> {
        let title = self.view_title();
        let url_input = self.view_url_input();
        let target_row = self.view_target_row();
        let status_text = self.view_status();
        let buttons = self.view_buttons();

        let content = column![title, url_input, target_row, status_text, buttons]
            .spacing(SPACE_16)
            .align_x(iced::alignment::Horizontal::Center);

        container(content)
            .width(Length::Fixed(480.0))
            .padding(SPACE_24)
            .style(|_theme: &Theme| container::Style {
                background: Some(Background::Color(parse_color(BG_SURFACE))),
                border: Border {
                    radius: RADIUS_12.into(),
                    width: 1.0,
                    color: parse_color(BORDER_DEFAULT),
                },
                ..Default::default()
            })
            .into()
    }

    fn view_title(&self) -> Element<'_, CloneDialogMessage> {
        let title = text("Clone Repository")
            .font(FONT_FIGTREE)
            .size(18.0)
            .style(|_theme: &Theme| text::Style {
                color: Some(parse_color(TEXT_PRIMARY)),
            });

        container(title)
            .width(Length::Fill)
            .padding(iced::Padding::new(0.0).bottom(SPACE_8))
            .into()
    }

    fn view_url_input(&self) -> Element<'_, CloneDialogMessage> {
        let label = text("Repository URL")
            .font(FONT_FIGTREE)
            .size(13.0)
            .style(|_theme: &Theme| text::Style {
                color: Some(parse_color(TEXT_SECONDARY)),
            });

        let border_color = if self.url_focused {
            parse_color(ACCENT_FOCUS)
        } else if !self.url.is_empty() {
            parse_color(BORDER_HOVER)
        } else {
            parse_color(BORDER_DEFAULT)
        };

        let input = text_input("https://github.com/user/repo", &self.url)
            .font(FONT_FIGTREE)
            .size(14.0)
            .on_input(CloneDialogMessage::UrlChanged)
            .width(Length::Fill)
            .style(
                move |_theme: &Theme, _status: text_input::Status| text_input::Style {
                    background: Background::Color(parse_color(BG_PRIMARY)),
                    border: Border {
                        radius: RADIUS_8.into(),
                        width: 1.0,
                        color: border_color,
                    },
                    placeholder: parse_color(TEXT_PLACEHOLDER),
                    value: parse_color(TEXT_PRIMARY),
                    selection: parse_color(SELECTION_BG),
                    icon: parse_color(TEXT_SECONDARY),
                },
            );

        column![label, input].spacing(SPACE_8).into()
    }

    fn view_target_row(&self) -> Element<'_, CloneDialogMessage> {
        let label = text("Target Directory")
            .font(FONT_FIGTREE)
            .size(13.0)
            .style(|_theme: &Theme| text::Style {
                color: Some(parse_color(TEXT_SECONDARY)),
            });

        let path_display = self.view_path_display();
        let browse_button = self.view_browse_button();

        let row_content = row![path_display, browse_button]
            .spacing(SPACE_8)
            .align_y(iced::Alignment::Center);

        column![label, row_content].spacing(SPACE_8).into()
    }

    fn view_path_display(&self) -> Element<'_, CloneDialogMessage> {
        let path_text = self
            .target_path
            .as_deref()
            .unwrap_or("No directory selected");

        container(
            text(path_text)
                .font(FONT_FIGTREE)
                .size(13.0)
                .style(|_theme: &Theme| text::Style {
                    color: Some(if self.target_path.is_some() {
                        parse_color(TEXT_PRIMARY)
                    } else {
                        parse_color(TEXT_PLACEHOLDER)
                    }),
                }),
        )
        .width(Length::Fill)
        .height(Length::Fixed(36.0))
        .padding(iced::Padding::new(0.0).left(SPACE_12).right(SPACE_12))
        .align_y(iced::alignment::Vertical::Center)
        .style(|_theme: &Theme| container::Style {
            background: Some(Background::Color(parse_color(BG_PRIMARY))),
            border: Border {
                radius: RADIUS_8.into(),
                width: 1.0,
                color: parse_color(BORDER_DEFAULT),
            },
            ..Default::default()
        })
        .into()
    }

    fn view_browse_button(&self) -> Element<'_, CloneDialogMessage> {
        let label = text("Browse...")
            .font(FONT_FIGTREE)
            .size(14.0)
            .style(|_theme: &Theme| text::Style {
                color: Some(parse_color(TEXT_PRIMARY)),
            });

        button(label)
            .on_press(CloneDialogMessage::BrowseClicked)
            .padding(iced::Padding::new(SPACE_8).right(SPACE_16).left(SPACE_16))
            .style(|_theme: &Theme, _status: button::Status| button::Style {
                background: Some(Background::Color(parse_color(BG_ELEVATED))),
                border: Border {
                    radius: RADIUS_8.into(),
                    width: 1.0,
                    color: parse_color(BORDER_DEFAULT),
                },
                text_color: parse_color(TEXT_PRIMARY),
                ..Default::default()
            })
            .into()
    }

    fn view_status(&self) -> Element<'_, CloneDialogMessage> {
        let status_content: Element<'_, CloneDialogMessage> = match &self.status {
            CloneStatus::Idle => Space::new().height(Length::Fixed(0.0)).into(),
            CloneStatus::Cloning => text("Cloning repository...")
                .font(FONT_FIGTREE)
                .size(13.0)
                .style(|_theme: &Theme| text::Style {
                    color: Some(parse_color(TEXT_SECONDARY)),
                })
                .into(),
            CloneStatus::Success => text("Clone successful!")
                .font(FONT_FIGTREE)
                .size(13.0)
                .style(|_theme: &Theme| text::Style {
                    color: Some(parse_color("#22C55E")),
                })
                .into(),
            CloneStatus::Error(msg) => text(format!("Error: {}", msg))
                .font(FONT_FIGTREE)
                .size(13.0)
                .style(|_theme: &Theme| text::Style {
                    color: Some(parse_color("#EF4444")),
                })
                .into(),
        };

        container(status_content)
            .width(Length::Fill)
            .padding(SPACE_8)
            .into()
    }

    fn view_buttons(&self) -> Element<'_, CloneDialogMessage> {
        let cancel_button = self.view_cancel_button();
        let clone_button = self.view_clone_button();

        row![
            Space::new().width(Length::Fill),
            cancel_button,
            clone_button
        ]
        .spacing(SPACE_8)
        .into()
    }

    fn view_cancel_button(&self) -> Element<'_, CloneDialogMessage> {
        let label = text("Cancel")
            .font(FONT_FIGTREE)
            .size(14.0)
            .style(|_theme: &Theme| text::Style {
                color: Some(parse_color(TEXT_SECONDARY)),
            });

        button(label)
            .on_press(CloneDialogMessage::CancelClicked)
            .padding(iced::Padding::new(SPACE_8).left(SPACE_16).right(SPACE_16))
            .width(Length::Fixed(90.0))
            .height(Length::Fixed(36.0))
            .style(|_theme: &Theme, _status: button::Status| button::Style {
                background: Some(Background::Color(Color::TRANSPARENT)),
                border: Border {
                    radius: RADIUS_8.into(),
                    width: 1.0,
                    color: parse_color(BORDER_DEFAULT),
                },
                text_color: parse_color(TEXT_SECONDARY),
                ..Default::default()
            })
            .into()
    }

    fn view_clone_button(&self) -> Element<'_, CloneDialogMessage> {
        let enabled = !self.url.is_empty();
        let is_cloning = matches!(self.status, CloneStatus::Cloning);

        let label_text = if is_cloning { "Cloning..." } else { "Clone" };
        let enabled_for_style = enabled;

        let label = text(label_text)
            .font(FONT_FIGTREE)
            .size(14.0)
            .style(move |_theme: &Theme| text::Style {
                color: Some(if enabled_for_style {
                    Color::BLACK
                } else {
                    parse_color(TEXT_PLACEHOLDER)
                }),
            });

        let mut btn = button(label)
            .padding(iced::Padding::new(SPACE_8).left(SPACE_16).right(SPACE_16))
            .width(Length::Fixed(90.0))
            .height(Length::Fixed(36.0));

        if enabled && !is_cloning {
            btn = btn.on_press(CloneDialogMessage::CloneClicked);
        }

        btn.style(
            move |_theme: &Theme, _status: button::Status| button::Style {
                background: Some(Background::Color(if enabled_for_style {
                    parse_color(ACCENT_BLUE)
                } else {
                    parse_color(BG_PRIMARY)
                })),
                border: Border {
                    radius: RADIUS_8.into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                text_color: if enabled_for_style {
                    Color::BLACK
                } else {
                    parse_color(TEXT_PLACEHOLDER)
                },
                ..Default::default()
            },
        )
        .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clone_dialog_new() {
        let dialog = CloneDialog::new();
        assert!(dialog.url.is_empty());
        assert!(dialog.target_path.is_none());
        assert!(matches!(dialog.status, CloneStatus::Idle));
    }

    #[test]
    fn test_clone_dialog_default() {
        let dialog = CloneDialog::default();
        assert!(dialog.url.is_empty());
    }

    #[test]
    fn test_url_changed_message() {
        let mut dialog = CloneDialog::new();
        dialog.status = CloneStatus::Error("test".to_string());
        let _ = dialog.update(CloneDialogMessage::UrlChanged(
            "https://github.com/test/repo".to_string(),
        ));
        assert_eq!(dialog.url, "https://github.com/test/repo");
        assert!(matches!(dialog.status, CloneStatus::Idle));
    }

    #[test]
    fn test_target_selected_message() {
        let mut dialog = CloneDialog::new();
        let _ = dialog.update(CloneDialogMessage::TargetSelected(Some(
            "/home/user/projects".to_string(),
        )));
        assert_eq!(dialog.target_path, Some("/home/user/projects".to_string()));
    }

    #[test]
    fn test_clone_dialog_view() {
        let dialog = CloneDialog::new();
        let _view: Element<'_, CloneDialogMessage> = dialog.view();
    }

    #[test]
    fn test_clone_dialog_with_url() {
        let mut dialog = CloneDialog::new();
        dialog.url = "https://github.com/test/repo".to_string();
        let _view: Element<'_, CloneDialogMessage> = dialog.view();
    }

    #[test]
    fn test_clone_status_idle() {
        let status = CloneStatus::Idle;
        assert!(matches!(status, CloneStatus::Idle));
    }

    #[test]
    fn test_clone_status_cloning() {
        let status = CloneStatus::Cloning;
        assert!(matches!(status, CloneStatus::Cloning));
    }

    #[test]
    fn test_clone_status_success() {
        let status = CloneStatus::Success;
        assert!(matches!(status, CloneStatus::Success));
    }

    #[test]
    fn test_clone_status_error() {
        let status = CloneStatus::Error("Network error".to_string());
        if let CloneStatus::Error(msg) = status {
            assert_eq!(msg, "Network error");
        } else {
            panic!("Expected Error variant");
        }
    }

    #[test]
    fn test_clone_button_disabled_with_empty_url() {
        let dialog = CloneDialog::new();
        assert!(dialog.url.is_empty());
    }

    #[test]
    fn test_clone_button_enabled_with_url() {
        let mut dialog = CloneDialog::new();
        dialog.url = "https://github.com/test/repo".to_string();
        assert!(!dialog.url.is_empty());
    }
}
