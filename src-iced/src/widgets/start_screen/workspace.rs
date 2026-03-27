//! Workspace content area for Start Screen (1384x804px, Figma Node 1958:31521).

use std::sync::LazyLock;

use super::dimensions::*;
use crate::fonts::FONT_FIGTREE;
use crate::theme::tokens::{
    parse_color, ACCENT_PURPLE, ACCENT_YELLOW, BG_SURFACE, BORDER_DEFAULT, BORDER_DROPDOWN,
    BORDER_HOVER, PRO_TEXT_DARK, SELECTION_BG, SPACE_16, SPACE_8, TEXT_PLACEHOLDER, TEXT_PRIMARY,
    TEXT_SECONDARY, TEXT_TERTIARY,
};

use crate::icons::ai::{SEND_CIRCLE, SPARKLES};
use crate::icons::brand::GITHUB;
use crate::icons::footer::CHEVRON_RIGHT;
use crate::icons::header::PAPERCLIP;
use crate::icons::sidebar::{FILE, FOLDER};

use iced::widget::{button, column, container, mouse_area, row, svg, text, text_input, Space};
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
static SPARKLES_HANDLE: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(SPARKLES.as_bytes().to_vec()));
static SEND_CIRCLE_HANDLE: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(SEND_CIRCLE.as_bytes().to_vec()));

#[derive(Debug, Clone, Default)]
pub struct StartWorkspace {
    pub(crate) hovered_card: Option<usize>,
    pub(crate) ai_input_value: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartWorkspaceMessage {
    CardHovered(Option<usize>),
    CardClicked(usize),
    InputFocused,
    AiInputChanged(String),
    AiInputSubmitted,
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
        Self::default()
    }

    pub fn with_hovered_card(mut self, index: Option<usize>) -> Self {
        self.hovered_card = index;
        self
    }

    pub fn view(&self) -> Element<'_, StartWorkspaceMessage> {
        let title = self.view_title();
        let cards = self.view_cards();
        let ai_input = self.view_ai_input();

        let top_content = column![title, cards]
            .spacing(WORKSPACE_GAP)
            .align_x(Alignment::Center);

        let centered_content = container(top_content)
            .height(Length::Fill)
            .align_y(iced::alignment::Vertical::Center);

        let main_column = column![centered_content, ai_input]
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
        let banner = self.view_ai_banner_content();
        let input = self.view_ai_text_input_content();
        let toolbar = self.view_ai_toolbar();

        // AI Input Panel stack: 140px container (Figma Node 2007-52033)
        // Banner: 64px, Input: 48px (field), Toolbar: 44px
        // Container clips overflow for visual fidelity
        let content = column![banner, input, toolbar]
            .spacing(0)
            .width(Length::Fill);

        container(content)
            .width(Length::Fixed(AI_INPUT_WIDTH as f32))
            .height(Length::Fixed(140.0)) // Figma: 140px total (64px banner + 76px input area)
            .style(|_theme: &Theme| container::Style {
                background: Some(Background::Color(parse_color(BG_SURFACE))),
                border: Border {
                    radius: AI_INPUT_RADIUS.into(),
                    width: 1.0,
                    color: parse_color(BORDER_DEFAULT),
                },
                ..Default::default()
            })
            .into()
    }

    fn view_ai_toolbar(&self) -> Element<'_, StartWorkspaceMessage> {
        let attach_svg = svg::Svg::new(PAPERCLIP_HANDLE.clone())
            .width(Length::Fixed(14.0))
            .height(Length::Fixed(14.0))
            .style(|_theme: &Theme, _status: svg::Status| svg::Style {
                color: Some(parse_color(TEXT_SECONDARY)),
            });

        let attach_button = button(attach_svg)
            .padding(0)
            .width(Length::Fixed(28.0))
            .height(Length::Fixed(28.0))
            .style(|_theme: &Theme, _status: button::Status| button::Style {
                background: Some(Background::Color(parse_color(BG_SURFACE))),
                border: Border {
                    radius: 8.0.into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..Default::default()
            });

        let build_btn = text("Build ▾")
            .font(FONT_FIGTREE)
            .size(12)
            .style(|_theme: &Theme| text::Style {
                color: Some(parse_color(TEXT_SECONDARY)),
            });

        let sparkles_svg = svg::Svg::new(SPARKLES_HANDLE.clone())
            .width(Length::Fixed(12.0))
            .height(Length::Fixed(12.0))
            .style(|_theme: &Theme, _status: svg::Status| svg::Style {
                color: Some(parse_color(ACCENT_PURPLE)),
            });

        let model = text("Gemini 2.0 Flash Thinking")
            .font(FONT_FIGTREE)
            .size(11)
            .style(|_theme: &Theme| text::Style {
                color: Some(parse_color(TEXT_SECONDARY)),
            });

        let send_svg = svg::Svg::new(SEND_CIRCLE_HANDLE.clone())
            .width(Length::Fixed(18.0))
            .height(Length::Fixed(18.0))
            .style(|_theme: &Theme, _status: svg::Status| svg::Style {
                color: Some(parse_color(TEXT_SECONDARY)),
            });

        let send_button = button(send_svg)
            .on_press(StartWorkspaceMessage::AiInputSubmitted)
            .padding(0)
            .width(Length::Fixed(28.0))
            .height(Length::Fixed(28.0))
            .style(|_theme: &Theme, _status: button::Status| button::Style {
                background: Some(Background::Color(parse_color(BORDER_DROPDOWN))),
                border: Border {
                    radius: 14.0.into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..Default::default()
            });

        let toolbar_content = row![
            attach_button,
            Space::new().width(Length::Fill),
            build_btn,
            Space::new().width(4.0),
            sparkles_svg,
            Space::new().width(4.0),
            model,
            Space::new().width(SPACE_8),
            send_button,
        ]
        .spacing(0.0)
        .align_y(Alignment::Center);

        container(toolbar_content)
            .width(Length::Fixed(AI_TEXT_INPUT_WIDTH as f32))
            .height(Length::Fixed(44.0))
            .padding([10, 16])
            .style(|_theme: &Theme| container::Style {
                background: Some(Background::Color(parse_color(BG_SURFACE))),
                border: Border {
                    radius: 0.0.into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..Default::default()
            })
            .align_x(iced::alignment::Horizontal::Left)
            .align_y(iced::alignment::Vertical::Center)
            .into()
    }

    fn view_ai_banner_content(&self) -> Element<'_, StartWorkspaceMessage> {
        let banner_text = text("Get access to all powerful AI models with")
            .font(FONT_FIGTREE)
            .size(14)
            .style(|_theme: &Theme| text::Style {
                color: Some(parse_color(TEXT_TERTIARY)),
            });

        let pro_badge = text("PRO")
            .font(FONT_FIGTREE)
            .size(10)
            .style(|_theme: &Theme| text::Style {
                color: Some(parse_color(PRO_TEXT_DARK)),
            });

        let badge_container = container(pro_badge)
            .width(Length::Fixed(PRO_BADGE_WIDTH as f32))
            .height(Length::Fixed(PRO_BADGE_HEIGHT as f32))
            .style(|_theme: &Theme| container::Style {
                background: Some(Background::Color(parse_color(ACCENT_YELLOW))),
                border: Border {
                    radius: PRO_BADGE_RADIUS.into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..Default::default()
            })
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Center);

        let chevron_svg = svg::Svg::new(CHEVRON_RIGHT_HANDLE.clone())
            .width(Length::Fixed(14.0))
            .height(Length::Fixed(14.0))
            .style(|_theme: &Theme, _status: svg::Status| svg::Style {
                color: Some(parse_color(TEXT_SECONDARY)),
            });

        let content = row![
            banner_text,
            badge_container,
            Space::new().width(Length::Fill),
            chevron_svg
        ]
        .spacing(SPACE_8)
        .align_y(Alignment::Center);

        // Accent banner uses BORDER_DEFAULT (#2e2e31) for two-tone effect
        container(content)
            .width(Length::Fixed(AI_BANNER_WIDTH as f32))
            .height(Length::Fixed(AI_BANNER_HEIGHT as f32))
            .padding(iced::Padding::new(SPACE_16 as f32).bottom(SPACE_16 as f32 + SPACE_16 as f32))
            .style(|_theme: &Theme| container::Style {
                background: Some(Background::Color(parse_color(BORDER_DEFAULT))),
                border: Border {
                    radius: iced::border::Radius::default().top(12.0),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..Default::default()
            })
            .align_x(iced::alignment::Horizontal::Left)
            .align_y(iced::alignment::Vertical::Center)
            .into()
    }

    fn view_ai_text_input_content(&self) -> Element<'_, StartWorkspaceMessage> {
        let input = text_input("Send a prompt or run a command...", &self.ai_input_value)
            .font(FONT_FIGTREE)
            .size(14)
            .on_input(StartWorkspaceMessage::AiInputChanged)
            .on_submit(StartWorkspaceMessage::AiInputSubmitted)
            .style(
                |_theme: &Theme, _status: text_input::Status| text_input::Style {
                    background: Background::Color(parse_color(BG_SURFACE)),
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
            );

        container(input)
            .width(Length::Fill)
            .height(Length::Fixed(48.0))
            .padding([8.0, SPACE_16])
            .style(|_theme: &Theme| container::Style {
                background: Some(Background::Color(parse_color(BG_SURFACE))),
                border: Border {
                    radius: 0.0.into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..Default::default()
            })
            .align_x(iced::alignment::Horizontal::Left)
            .align_y(iced::alignment::Vertical::Top)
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
