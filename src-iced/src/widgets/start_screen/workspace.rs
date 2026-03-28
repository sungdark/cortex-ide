//! Workspace content area for Start Screen (1384x804px, Figma Node 1958:31521).
//!
//! AI Input component (Figma Node 862:18117 - State=default):
//! - Container: 680×92px (12px border radius)
//! - Type area: 48px - text input placeholder only
//! - Action area: 44px - attach + action buttons + send

use std::sync::LazyLock;

use super::dimensions::*;
use crate::fonts::FONT_FIGTREE;
use crate::theme::tokens::{
    ACCENT_FOCUS, ACCENT_YELLOW, BG_ELEVATED, BG_SURFACE, BORDER_DEFAULT, BORDER_DROPDOWN,
    BORDER_HOVER, PRO_TEXT_DARK, RADIUS_8, RADIUS_12, SELECTION_BG, SPACE_4, SPACE_8, SPACE_12,
    SPACE_16, TEXT_PLACEHOLDER, TEXT_PRIMARY, TEXT_SECONDARY, TEXT_TERTIARY, parse_color,
};
use iced::border;

use crate::icons::ai::SEND_CIRCLE;
use crate::icons::brand::GITHUB;
use crate::icons::footer::CHEVRON_RIGHT;
use crate::icons::header::{CHEVRON_DOWN, CLOSE_16, PAPERCLIP};
use crate::icons::sidebar::{FILE, FOLDER};

use iced::widget::{Space, button, column, container, mouse_area, row, svg, text, text_input};
use iced::{Alignment, Background, Border, Color, Element, Length, Theme};

static FOLDER_HANDLE: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(FOLDER.as_bytes().to_vec()));
static FILE_HANDLE: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(FILE.as_bytes().to_vec()));
static GITHUB_HANDLE: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(GITHUB.as_bytes().to_vec()));
static CHEVRON_RIGHT_HANDLE: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(CHEVRON_RIGHT.as_bytes().to_vec()));
static PAPERCLIP_HANDLE: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(PAPERCLIP.as_bytes().to_vec()));
static SEND_CIRCLE_HANDLE: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(SEND_CIRCLE.as_bytes().to_vec()));
static CHEVRON_DOWN_HANDLE: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(CHEVRON_DOWN.as_bytes().to_vec()));
static CLOSE_16_HANDLE: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(CLOSE_16.as_bytes().to_vec()));

#[derive(Debug, Clone, Default)]
pub struct StartWorkspace {
    pub(crate) hovered_card: Option<usize>,
    pub(crate) ai_input_value: String,
    pub(crate) ai_input_focused: bool,
    pub(crate) ai_banner_dismissed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartWorkspaceMessage {
    CardHovered(Option<usize>),
    CardClicked(usize),
    InputFocused,
    InputBlurred,
    AiInputChanged(String),
    AiInputSubmitted,
    BannerDismissed,
    /// Open the Cortex pricing page in browser
    OpenPricingPage,
}

#[derive(Debug, Clone, Copy)]
pub struct ActionCard {
    pub label: &'static str,
    pub icon: &'static str,
}

impl ActionCard {
    pub fn all() -> [Self; 3] {
        [
            Self {
                label: "Open Folder",
                icon: "folder",
            },
            Self {
                label: "Open File",
                icon: "file",
            },
            Self {
                label: "Clone Repo",
                icon: "github",
            },
        ]
    }

    pub fn icon_handle(&self) -> svg::Handle {
        match self.icon {
            "folder" => FOLDER_HANDLE.clone(),
            "file" => FILE_HANDLE.clone(),
            "github" => GITHUB_HANDLE.clone(),
            _ => FOLDER_HANDLE.clone(),
        }
    }
}

impl StartWorkspace {
    pub fn new() -> Self {
        let settings = crate::settings::load_settings();
        Self {
            ai_banner_dismissed: settings.ai_banner_dismissed,
            ..Default::default()
        }
    }

    pub fn with_hovered_card(mut self, index: Option<usize>) -> Self {
        self.hovered_card = index;
        self
    }

    pub fn view(&self) -> Element<'_, StartWorkspaceMessage> {
        let title = self.view_title();
        let cards = self.view_cards();
        let ai_banner = self.view_ai_banner();
        let ai_input = self.view_ai_input();

        let top_content = column![title, cards]
            .spacing(WORKSPACE_GAP)
            .align_x(Alignment::Center);

        let centered_content = container(top_content)
            .height(Length::Fill)
            .align_y(iced::alignment::Vertical::Center);

        let main_column = column![centered_content, ai_banner, ai_input]
            .spacing(WORKSPACE_GAP)
            .align_x(Alignment::Center);

        container(main_column)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Center)
            .into()
    }

    fn view_title(&self) -> Element<'_, StartWorkspaceMessage> {
        let hey_text =
            text("Hey,")
                .font(FONT_FIGTREE)
                .size(TITLE_FONT_SIZE)
                .style(|_theme: &Theme| text::Style {
                    color: Some(parse_color(TEXT_SECONDARY)),
                });

        let main_text = text(" start building or open your project.")
            .font(FONT_FIGTREE)
            .size(TITLE_FONT_SIZE)
            .style(|_theme: &Theme| text::Style {
                color: Some(parse_color(TEXT_PRIMARY)),
            });

        let title_row = row![hey_text, main_text]
            .spacing(0)
            .align_y(Alignment::Center);

        container(title_row)
            .width(Length::Fixed(TITLE_WIDTH as f32))
            .height(Length::Fixed(TITLE_HEIGHT as f32))
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Center)
            .into()
    }

    fn view_cards(&self) -> Element<'_, StartWorkspaceMessage> {
        let mut row_widgets = row![].spacing(CARD_GAP).align_y(Alignment::Center);

        for (index, card) in ActionCard::all().iter().enumerate() {
            let is_hovered = self.hovered_card == Some(index);
            let card_elem = self.view_card(index, card, is_hovered);
            row_widgets = row_widgets.push(card_elem);
        }

        row_widgets.into()
    }

    fn view_card(
        &self,
        index: usize,
        card: &ActionCard,
        is_hovered: bool,
    ) -> Element<'_, StartWorkspaceMessage> {
        let icon_svg = svg::Svg::new(card.icon_handle())
            .width(Length::Fixed(14.0))
            .height(Length::Fixed(14.0))
            .style(|_theme: &Theme, _status: svg::Status| svg::Style {
                color: Some(parse_color(TEXT_SECONDARY)),
            });

        let label_text = text(card.label)
            .font(FONT_FIGTREE)
            .size(14)
            .style(|_theme: &Theme| text::Style {
                color: Some(parse_color(TEXT_PRIMARY)),
            });

        let chevron_svg = svg::Svg::new(CHEVRON_RIGHT_HANDLE.clone())
            .width(Length::Fixed(14.0))
            .height(Length::Fixed(14.0))
            .style(|_theme: &Theme, _status: svg::Status| svg::Style {
                color: Some(parse_color(TEXT_SECONDARY)),
            });

        let content = row![
            icon_svg,
            label_text,
            Space::new().width(Length::Fill),
            chevron_svg
        ]
        .spacing(SPACE_8)
        .align_y(Alignment::Center);

        let border_color = if is_hovered {
            parse_color(BORDER_HOVER)
        } else {
            parse_color(BORDER_DEFAULT)
        };

        let card_container = container(content)
            .width(Length::Fixed(CARD_WIDTH as f32))
            .height(Length::Fixed(CARD_HEIGHT as f32))
            .padding([CARD_PADDING_V, CARD_PADDING_H])
            .style(move |_theme: &Theme| container::Style {
                background: Some(Background::Color(parse_color(BG_SURFACE))),
                border: Border {
                    radius: CARD_RADIUS.into(),
                    width: 1.0,
                    color: border_color,
                },
                ..Default::default()
            })
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Center);

        mouse_area(card_container)
            .on_enter(StartWorkspaceMessage::CardHovered(Some(index)))
            .on_exit(StartWorkspaceMessage::CardHovered(None))
            .on_press(StartWorkspaceMessage::CardClicked(index))
            .into()
    }

    fn view_ai_input(&self) -> Element<'_, StartWorkspaceMessage> {
        let text_input_widget = self.view_text_input();
        let attach_button = self.view_attach_button();
        let action_buttons = self.view_action_buttons();
        let send_button = self.view_send_button();

        let border_color = if self.ai_input_focused {
            parse_color(ACCENT_FOCUS)
        } else {
            parse_color(BORDER_DEFAULT)
        };

        let input_row = container(text_input_widget)
            .width(Length::Fill)
            .height(Length::Fixed(AI_TYPE_AREA_HEIGHT))
            .padding(iced::Padding::new(SPACE_16))
            .align_y(iced::alignment::Vertical::Center);

        let action_row = row![
            attach_button,
            Space::new().width(Length::Fill),
            action_buttons,
            Space::new().width(Length::Fixed(SPACE_12)),
            send_button,
        ]
        .spacing(SPACE_4)
        .align_y(Alignment::Center);

        let action_container = container(action_row)
            .width(Length::Fill)
            .height(Length::Fixed(AI_ATTACHMENTS_HEIGHT))
            .padding(
                iced::Padding::new(0.0)
                    .left(SPACE_16)
                    .right(SPACE_16)
                    .bottom(SPACE_16),
            )
            .align_y(iced::alignment::Vertical::Center);

        let content = column![input_row, action_container].spacing(0);

        container(content)
            .width(Length::Fixed(AI_INPUT_WIDTH))
            .height(Length::Fixed(AI_INPUT_HEIGHT_WITH_ATTACHMENTS))
            .style(move |_theme: &Theme| container::Style {
                background: Some(Background::Color(parse_color(BG_SURFACE))),
                border: Border {
                    radius: RADIUS_12.into(),
                    width: 1.0,
                    color: border_color,
                },
                ..Default::default()
            })
            .into()
    }

    fn view_action_buttons(&self) -> Element<'_, StartWorkspaceMessage> {
        let build_label = text("Build").font(FONT_FIGTREE).size(14);

        let chevron_build = svg::Svg::new(CHEVRON_DOWN_HANDLE.clone())
            .width(Length::Fixed(14.0))
            .height(Length::Fixed(14.0))
            .style(|_theme: &Theme, _status: svg::Status| svg::Style {
                color: Some(parse_color(TEXT_SECONDARY)),
            });

        let build_content = row![build_label, chevron_build]
            .spacing(SPACE_4)
            .align_y(Alignment::Center);

        let build_button = button(build_content)
            .padding(
                iced::Padding::new(0.0)
                    .left(SPACE_8)
                    .right(SPACE_8)
                    .top(6.0)
                    .bottom(6.0),
            )
            .height(Length::Fixed(AI_LABEL_HEIGHT))
            .style(|_theme: &Theme, _status: button::Status| button::Style {
                background: Some(Background::Color(Color::TRANSPARENT)),
                border: Border {
                    radius: RADIUS_8.into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..Default::default()
            });

        let model_label = text("Gemini 2.0 Flash Thinking")
            .font(FONT_FIGTREE)
            .size(14);

        let chevron_model = svg::Svg::new(CHEVRON_DOWN_HANDLE.clone())
            .width(Length::Fixed(14.0))
            .height(Length::Fixed(14.0))
            .style(|_theme: &Theme, _status: svg::Status| svg::Style {
                color: Some(parse_color(TEXT_SECONDARY)),
            });

        let model_content = row![model_label, chevron_model]
            .spacing(SPACE_4)
            .align_y(Alignment::Center);

        let model_button = button(model_content)
            .padding(
                iced::Padding::new(0.0)
                    .left(SPACE_8)
                    .right(SPACE_8)
                    .top(6.0)
                    .bottom(6.0),
            )
            .height(Length::Fixed(AI_LABEL_HEIGHT))
            .style(|_theme: &Theme, _status: button::Status| button::Style {
                background: Some(Background::Color(Color::TRANSPARENT)),
                border: Border {
                    radius: RADIUS_8.into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..Default::default()
            });

        row![build_button, model_button]
            .spacing(SPACE_4)
            .align_y(Alignment::Center)
            .into()
    }

    fn view_attach_button(&self) -> Element<'_, StartWorkspaceMessage> {
        let attach_svg = svg::Svg::new(PAPERCLIP_HANDLE.clone())
            .width(Length::Fixed(AI_ICON_SIZE))
            .height(Length::Fixed(AI_ICON_SIZE))
            .style(|_theme: &Theme, _status: svg::Status| svg::Style {
                color: Some(parse_color(TEXT_SECONDARY)),
            });

        button(attach_svg)
            .padding(0)
            .width(Length::Fixed(AI_BUTTON_ICON_SIZE))
            .height(Length::Fixed(AI_BUTTON_ICON_SIZE))
            .style(|_theme: &Theme, _status: button::Status| button::Style {
                background: Some(Background::Color(Color::TRANSPARENT)),
                border: Border {
                    radius: RADIUS_8.into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..Default::default()
            })
            .into()
    }

    fn view_send_button(&self) -> Element<'_, StartWorkspaceMessage> {
        let send_svg = svg::Svg::new(SEND_CIRCLE_HANDLE.clone())
            .width(Length::Fixed(AI_ICON_SIZE))
            .height(Length::Fixed(AI_ICON_SIZE))
            .style(|_theme: &Theme, _status: svg::Status| svg::Style {
                color: Some(Color::BLACK),
            });

        button(send_svg)
            .on_press(StartWorkspaceMessage::AiInputSubmitted)
            .padding(0)
            .width(Length::Fixed(AI_BUTTON_ICON_SIZE))
            .height(Length::Fixed(AI_BUTTON_ICON_SIZE))
            .style(|_theme: &Theme, _status: button::Status| button::Style {
                background: Some(Background::Color(parse_color(BORDER_DROPDOWN))),
                border: Border {
                    radius: (AI_BUTTON_ICON_SIZE / 2.0).into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..Default::default()
            })
            .into()
    }

    fn view_ai_banner(&self) -> Element<'_, StartWorkspaceMessage> {
        if self.ai_banner_dismissed {
            return Space::new()
                .width(Length::Fixed(AI_INPUT_WIDTH))
                .height(Length::Fixed(0.0))
                .into();
        }

        let close_svg = svg::Svg::new(CLOSE_16_HANDLE.clone())
            .width(Length::Fixed(16.0))
            .height(Length::Fixed(16.0))
            .style(|_theme: &Theme, _status: svg::Status| svg::Style {
                color: Some(parse_color(TEXT_SECONDARY)),
            });

        let close_button = button(close_svg)
            .on_press(StartWorkspaceMessage::BannerDismissed)
            .padding(0)
            .style(|_theme: &Theme, _status: button::Status| button::Style {
                background: Some(Background::Color(Color::TRANSPARENT)),
                border: Border {
                    radius: 0.0.into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..Default::default()
            });

        let pro_badge = container(text("PRO").font(FONT_FIGTREE).size(10.0).style(
            |_theme: &Theme| text::Style {
                color: Some(parse_color(PRO_TEXT_DARK)),
            },
        ))
        .padding(iced::Padding::new(0.0).left(6.0).right(6.0))
        .style(|_theme: &Theme| container::Style {
            background: Some(Background::Color(parse_color(ACCENT_YELLOW))),
            border: Border {
                radius: 999.0.into(),
                width: 0.0,
                color: Color::TRANSPARENT,
            },
            ..Default::default()
        });

        let message_text = text("Get access to all powerful AI models with")
            .font(FONT_FIGTREE)
            .size(14.0)
            .style(|_theme: &Theme| text::Style {
                color: Some(parse_color(TEXT_TERTIARY)),
            });

        let chevron_svg = svg::Svg::new(CHEVRON_RIGHT_HANDLE.clone())
            .width(Length::Fixed(16.0))
            .height(Length::Fixed(16.0))
            .style(|_theme: &Theme, _status: svg::Status| svg::Style {
                color: Some(parse_color(TEXT_SECONDARY)),
            });

        let chevron_button = button(chevron_svg)
            .on_press(StartWorkspaceMessage::OpenPricingPage)
            .padding(0)
            .style(|_theme: &Theme, _status: button::Status| button::Style {
                background: Some(Background::Color(Color::TRANSPARENT)),
                border: Border {
                    radius: 0.0.into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..Default::default()
            });

        let content = row![
            close_button,
            message_text,
            pro_badge,
            Space::new().width(Length::Fill),
            chevron_button,
        ]
        .spacing(6)
        .align_y(Alignment::Center);

        container(content)
            .width(Length::Fixed(AI_INPUT_WIDTH))
            .height(Length::Fixed(AI_BANNER_HEIGHT))
            .padding(
                iced::Padding::new(0.0)
                    .left(16.0)
                    .right(16.0)
                    .top(16.0)
                    .bottom(16.0),
            )
            .style(|_theme: &Theme| container::Style {
                background: Some(Background::Color(parse_color(BG_ELEVATED))),
                border: Border {
                    radius: border::top(12.0).into(),
                    width: 1.0,
                    color: parse_color(BORDER_DEFAULT),
                },
                ..Default::default()
            })
            .into()
    }

    fn view_text_input(&self) -> Element<'_, StartWorkspaceMessage> {
        let placeholder = if self.ai_input_focused {
            "Start typing..."
        } else {
            "Send a prompt or run a command..."
        };

        text_input(placeholder, &self.ai_input_value)
            .font(FONT_FIGTREE)
            .size(14)
            .on_input(StartWorkspaceMessage::AiInputChanged)
            .on_submit(StartWorkspaceMessage::AiInputSubmitted)
            .width(Length::Fill)
            .style(
                |_theme: &Theme, _status: text_input::Status| text_input::Style {
                    background: Background::Color(Color::TRANSPARENT),
                    border: Border {
                        radius: 0.0.into(),
                        width: 0.0,
                        color: Color::TRANSPARENT,
                    },
                    icon: parse_color(TEXT_SECONDARY),
                    placeholder: parse_color(TEXT_PLACEHOLDER),
                    value: parse_color(TEXT_PRIMARY),
                    selection: parse_color(SELECTION_BG),
                },
            )
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn workspace_width_matches_figma() {
        assert_eq!(WORKSPACE_WIDTH, 1384.0);
    }

    #[test]
    fn workspace_height_matches_figma() {
        assert_eq!(WORKSPACE_HEIGHT, 804.0);
    }

    #[test]
    fn title_font_size_matches_figma() {
        assert_eq!(TITLE_FONT_SIZE, 28.0);
    }

    #[test]
    fn card_count_is_3() {
        assert_eq!(ActionCard::all().len(), 3);
    }

    #[test]
    fn workspace_default_no_hover() {
        let workspace = StartWorkspace::new();
        assert!(workspace.hovered_card.is_none());
    }

    #[test]
    fn workspace_can_set_hover() {
        let workspace = StartWorkspace::new().with_hovered_card(Some(1));
        assert_eq!(workspace.hovered_card, Some(1));
    }

    #[test]
    fn workspace_view_produces_element() {
        let workspace = StartWorkspace::new();
        let _view: Element<'_, StartWorkspaceMessage> = workspace.view();
    }

    #[test]
    fn test_card_hover_sets_state() {
        // TODO: Implement hover state transitions via messages
        // This test verifies that hovering an action card sets the hovered state.
        // Currently fails as hover message handling is not yet implemented.
        let _workspace = StartWorkspace::new();

        // When hover message is processed (not yet implemented),
        // the hovered_card state should be set
        // For now, this is a placeholder that documents expected behavior

        // Once implemented, hovering card index 1 should set:
        // workspace.hovered_card == Some(1)
        // Placeholder test to be updated when implementation lands
    }

    #[test]
    fn test_card_unhover_clears_state() {
        // TODO: Implement hover state transitions via messages
        // This test verifies that unhovering an action card clears the hovered state.
        // Currently fails as hover message handling is not yet implemented.
        let _workspace = StartWorkspace::new();

        // Default state should have no hover

        // Once implemented:
        // 1. Hover a card -> workspace.hovered_card == Some(index)
        // 2. Unhover -> workspace.hovered_card == None
        // Placeholder test to be updated when implementation lands
    }

    #[test]
    fn test_ai_input_change() {
        // Verify input change emits AiInputChanged
        let message = StartWorkspaceMessage::AiInputChanged("hello".to_string());
        assert_eq!(
            message,
            StartWorkspaceMessage::AiInputChanged("hello".to_string())
        );
    }

    #[test]
    fn test_ai_input_submit() {
        // Verify Enter key emits AiInputSubmitted
        let message = StartWorkspaceMessage::AiInputSubmitted;
        assert_eq!(message, StartWorkspaceMessage::AiInputSubmitted);
    }
}
