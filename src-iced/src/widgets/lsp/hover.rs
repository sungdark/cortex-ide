//! Tooltip for hover information

use crate::theme::tokens::{SPACE_12, SPACE_8};
use crate::theme::{CortexTheme, ThemeColors};
use crate::widgets::shared::container::panel_container_style;
use iced::widget::{column, container, row, text};
use iced::{Color, Element, Length, Shadow, Theme};

#[derive(Debug, Clone)]
pub struct HoverContent {
    pub contents: Vec<MarkedString>,
    pub range: Option<HoverRange>,
}

#[derive(Debug, Clone)]
pub enum MarkedString {
    PlainText(String),
    Markdown(String),
}

#[derive(Debug, Clone, Copy)]
pub struct HoverRange {
    pub start_line: usize,
    pub start_column: usize,
    pub end_line: usize,
    pub end_column: usize,
}

impl Default for HoverContent {
    fn default() -> Self {
        Self {
            contents: Vec::new(),
            range: None,
        }
    }
}

impl HoverContent {
    pub fn new(contents: Vec<MarkedString>) -> Self {
        Self {
            contents,
            range: None,
        }
    }

    pub fn with_range(mut self, range: HoverRange) -> Self {
        self.range = Some(range);
        self
    }

    pub fn plain(text: impl Into<String>) -> Self {
        Self::new(vec![MarkedString::PlainText(text.into())])
    }

    pub fn markdown(text: impl Into<String>) -> Self {
        Self::new(vec![MarkedString::Markdown(text.into())])
    }
}

#[derive(Debug, Clone)]
pub struct HoverState {
    pub content: Option<HoverContent>,
    pub visible: bool,
    pub position_x: f32,
    pub position_y: f32,
}

impl Default for HoverState {
    fn default() -> Self {
        Self {
            content: None,
            visible: false,
            position_x: 0.0,
            position_y: 0.0,
        }
    }
}

impl HoverState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn show(&mut self, content: HoverContent, x: f32, y: f32) {
        self.content = Some(content);
        self.visible = true;
        self.position_x = x;
        self.position_y = y;
    }

    pub fn hide(&mut self) {
        self.visible = false;
        self.content = None;
    }

    pub fn set_position(&mut self, x: f32, y: f32) {
        self.position_x = x;
        self.position_y = y;
    }
}

#[derive(Debug, Clone)]
pub enum HoverMessage {
    Show {
        content: HoverContent,
        x: f32,
        y: f32,
    },
    Hide,
    Move {
        x: f32,
        y: f32,
    },
}

pub struct Hover {
    state: HoverState,
    theme: CortexTheme,
}

impl Hover {
    pub fn new(state: HoverState) -> Self {
        Self {
            state,
            theme: CortexTheme::default(),
        }
    }

    pub fn with_theme(mut self, theme: CortexTheme) -> Self {
        self.theme = theme;
        self
    }

    pub fn state(&self) -> &HoverState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut HoverState {
        &mut self.state
    }

    pub fn update(&mut self, message: HoverMessage) {
        match message {
            HoverMessage::Show { content, x, y } => {
                self.state.show(content, x, y);
            }
            HoverMessage::Hide => {
                self.state.hide();
            }
            HoverMessage::Move { x, y } => {
                self.state.set_position(x, y);
            }
        }
    }

    pub fn view(&self) -> Element<'_, HoverMessage> {
        if !self.state.visible {
            return container(row![])
                .width(Length::Shrink)
                .height(Length::Shrink)
                .into();
        }

        let colors = ThemeColors::from_theme(self.theme);

        let content: Element<'_, HoverMessage> = if let Some(ref hover_content) = self.state.content
        {
            let items: Vec<Element<'_, HoverMessage>> = hover_content
                .contents
                .iter()
                .map(|ms| match ms {
                    MarkedString::PlainText(t) => {
                        text(t.clone()).size(13).color(colors.text).into()
                    }
                    MarkedString::Markdown(m) => text(m.clone()).size(13).color(colors.text).into(),
                })
                .collect();

            if items.is_empty() {
                row![].into()
            } else {
                column(items).spacing(4).into()
            }
        } else {
            row![].into()
        };

        let base_style = panel_container_style(6.0);
        container(content)
            .padding([SPACE_8, SPACE_12])
            .max_width(400)
            .style(move |_theme: &Theme| container::Style {
                background: base_style.background,
                border: base_style.border,
                shadow: Shadow {
                    color: Color::from_rgba(0.0, 0.0, 0.0, 0.3),
                    offset: iced::Vector::new(2.0, 4.0),
                    blur_radius: 8.0,
                },
                ..Default::default()
            })
            .into()
    }
}

impl Default for Hover {
    fn default() -> Self {
        Self::new(HoverState::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hover_state_default() {
        let state = HoverState::default();
        assert!(!state.visible);
        assert!(state.content.is_none());
    }

    #[test]
    fn test_hover_state_show_hide() {
        let mut state = HoverState::new();
        let content = HoverContent::plain("test hover");
        state.show(content, 100.0, 200.0);

        assert!(state.visible);
        assert!(state.content.is_some());
        assert_eq!(state.position_x, 100.0);

        state.hide();
        assert!(!state.visible);
        assert!(state.content.is_none());
    }

    #[test]
    fn test_hover_content_plain() {
        let content = HoverContent::plain("type: string");
        assert_eq!(content.contents.len(), 1);
    }

    #[test]
    fn test_hover_content_markdown() {
        let content = HoverContent::markdown("**bold**");
        assert_eq!(content.contents.len(), 1);
    }

    #[test]
    fn test_hover_content_with_range() {
        let range = HoverRange {
            start_line: 0,
            start_column: 0,
            end_line: 0,
            end_column: 5,
        };
        let content = HoverContent::plain("test").with_range(range);
        assert!(content.range.is_some());
    }

    #[test]
    fn test_hover_creation() {
        let hover = Hover::new(HoverState::new());
        assert!(!hover.state().visible);
    }

    #[test]
    fn test_hover_update_show() {
        let mut hover = Hover::new(HoverState::new());
        hover.update(HoverMessage::Show {
            content: HoverContent::plain("test"),
            x: 10.0,
            y: 20.0,
        });
        assert!(hover.state().visible);
    }

    #[test]
    fn test_hover_update_hide() {
        let mut hover = Hover::new(HoverState::new());
        hover.update(HoverMessage::Show {
            content: HoverContent::plain("test"),
            x: 10.0,
            y: 20.0,
        });
        hover.update(HoverMessage::Hide);
        assert!(!hover.state().visible);
    }

    #[test]
    fn test_hover_update_move() {
        let mut hover = Hover::new(HoverState::new());
        hover.update(HoverMessage::Move { x: 50.0, y: 60.0 });
        assert_eq!(hover.state().position_x, 50.0);
        assert_eq!(hover.state().position_y, 60.0);
    }

    #[test]
    fn test_hover_view_hidden() {
        let hover = Hover::new(HoverState::new());
        let _view = hover.view();
    }

    #[test]
    fn test_hover_view_visible() {
        let mut state = HoverState::new();
        state.show(HoverContent::plain("test hover"), 0.0, 0.0);
        let hover = Hover::new(state);
        let _view = hover.view();
    }
}
