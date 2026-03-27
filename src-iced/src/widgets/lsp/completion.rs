//! Code completion dropdown widget

use crate::theme::{CortexTheme, ThemeColors};
use iced::widget::{column, container, scrollable, text};
use iced::{Color, Element, Length, Theme};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompletionItem {
    pub label: String,
    pub detail: Option<String>,
    pub documentation: Option<String>,
    pub kind: CompletionKind,
    pub sort_text: String,
    pub insert_text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompletionKind {
    Text,
    Method,
    Function,
    Constructor,
    Field,
    Variable,
    Class,
    Interface,
    Module,
    Property,
    Unit,
    Value,
    Enum,
    Keyword,
    Snippet,
    Color,
    File,
    Reference,
    Folder,
    EnumMember,
    Constant,
    Struct,
    Event,
    Operator,
    TypeParameter,
    Unknown,
}

impl CompletionKind {
    pub fn icon(&self) -> &'static str {
        match self {
            CompletionKind::Text => "Aa",
            CompletionKind::Method => "m",
            CompletionKind::Function => "f",
            CompletionKind::Constructor => "c",
            CompletionKind::Field => "field",
            CompletionKind::Variable => "v",
            CompletionKind::Class => "C",
            CompletionKind::Interface => "I",
            CompletionKind::Module => "M",
            CompletionKind::Property => "p",
            CompletionKind::Unit => "U",
            CompletionKind::Value => "V",
            CompletionKind::Enum => "E",
            CompletionKind::Keyword => "K",
            CompletionKind::Snippet => "S",
            CompletionKind::Color => "#",
            CompletionKind::File => "F",
            CompletionKind::Reference => "R",
            CompletionKind::Folder => "D",
            CompletionKind::EnumMember => "e",
            CompletionKind::Constant => "const",
            CompletionKind::Struct => "struct",
            CompletionKind::Event => "E",
            CompletionKind::Operator => "op",
            CompletionKind::TypeParameter => "T",
            CompletionKind::Unknown => "?",
        }
    }

    pub fn color(&self, colors: &ThemeColors) -> Color {
        match self {
            CompletionKind::Method | CompletionKind::Function => colors.info,
            CompletionKind::Class | CompletionKind::Struct | CompletionKind::Interface => {
                colors.success
            }
            CompletionKind::Variable | CompletionKind::Field => colors.accent,
            CompletionKind::Keyword => colors.warning,
            CompletionKind::Constant => colors.info,
            _ => colors.text_muted,
        }
    }
}

impl Default for CompletionItem {
    fn default() -> Self {
        Self {
            label: String::new(),
            detail: None,
            documentation: None,
            kind: CompletionKind::Unknown,
            sort_text: String::new(),
            insert_text: String::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct CompletionState {
    pub items: Vec<CompletionItem>,
    pub selected_index: usize,
    pub visible: bool,
    pub position_x: f32,
    pub position_y: f32,
    pub max_height: f32,
}

impl Default for CompletionState {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            selected_index: 0,
            visible: false,
            position_x: 0.0,
            position_y: 0.0,
            max_height: 200.0,
        }
    }
}

impl CompletionState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_items(&mut self, items: Vec<CompletionItem>) {
        self.items = items;
        self.selected_index = 0;
    }

    pub fn show(&mut self, x: f32, y: f32) {
        self.visible = true;
        self.position_x = x;
        self.position_y = y;
    }

    pub fn hide(&mut self) {
        self.visible = false;
        self.items.clear();
        self.selected_index = 0;
    }

    pub fn select_next(&mut self) {
        if !self.items.is_empty() {
            self.selected_index = (self.selected_index + 1) % self.items.len();
        }
    }

    pub fn select_prev(&mut self) {
        if !self.items.is_empty() {
            self.selected_index = if self.selected_index == 0 {
                self.items.len() - 1
            } else {
                self.selected_index - 1
            };
        }
    }

    pub fn selected_item(&self) -> Option<&CompletionItem> {
        self.items.get(self.selected_index)
    }
}

#[derive(Debug, Clone)]
pub enum CompletionMessage {
    SelectNext,
    SelectPrev,
    Accept,
    Cancel,
    ItemHovered(usize),
}

pub struct Completion {
    state: CompletionState,
    theme: CortexTheme,
}

impl Completion {
    pub fn new(state: CompletionState) -> Self {
        Self {
            state,
            theme: CortexTheme::default(),
        }
    }

    pub fn with_theme(mut self, theme: CortexTheme) -> Self {
        self.theme = theme;
        self
    }

    pub fn state(&self) -> &CompletionState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut CompletionState {
        &mut self.state
    }

    pub fn update(&mut self, message: CompletionMessage) -> Option<CompletionItem> {
        match message {
            CompletionMessage::SelectNext => {
                self.state.select_next();
                None
            }
            CompletionMessage::SelectPrev => {
                self.state.select_prev();
                None
            }
            CompletionMessage::Accept => {
                let item = self.state.selected_item().cloned();
                self.state.hide();
                item
            }
            CompletionMessage::Cancel => {
                self.state.hide();
                None
            }
            CompletionMessage::ItemHovered(idx) => {
                if idx < self.state.items.len() {
                    self.state.selected_index = idx;
                }
                None
            }
        }
    }

    pub fn view(&self) -> Element<'_, CompletionMessage> {
        if !self.state.visible || self.state.items.is_empty() {
            return container(column![])
                .width(Length::Shrink)
                .height(Length::Shrink)
                .into();
        }

        let colors = ThemeColors::from_theme(self.theme);

        let items: Vec<Element<'_, CompletionMessage>> = self
            .state
            .items
            .iter()
            .enumerate()
            .map(|(idx, item)| {
                let _is_selected = idx == self.state.selected_index;

                container(
                    column![
                        text(format!("{} {}", item.kind.icon(), item.label)).size(13),
                        item.detail
                            .as_ref()
                            .map(|d| { text(d.clone()).size(11) })
                            .unwrap_or_else(|| text("").size(11)),
                    ]
                    .spacing(2),
                )
                .padding([4, 8])
                .width(Length::Fill)
                .into()
            })
            .collect();

        let list = column(items).spacing(0);

        container(scrollable(list))
            .padding(0)
            .width(Length::Fixed(300.0))
            .max_height(self.state.max_height)
            .style(move |_theme: &Theme| container::Style {
                background: Some(iced::Background::Color(colors.elevated)),
                border: iced::Border {
                    radius: 6.0.into(),
                    width: 1.0,
                    color: colors.border,
                },
                ..Default::default()
            })
            .into()
    }
}

impl Default for Completion {
    fn default() -> Self {
        Self::new(CompletionState::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_completion_state_default() {
        let state = CompletionState::default();
        assert!(!state.visible);
        assert!(state.items.is_empty());
        assert_eq!(state.selected_index, 0);
    }

    #[test]
    fn test_completion_state_show_hide() {
        let mut state = CompletionState::new();
        state.show(100.0, 200.0);
        assert!(state.visible);
        assert_eq!(state.position_x, 100.0);

        state.hide();
        assert!(!state.visible);
        assert!(state.items.is_empty());
    }

    #[test]
    fn test_completion_state_navigation() {
        let mut state = CompletionState::new();
        state.set_items(vec![
            CompletionItem {
                label: "foo".into(),
                ..Default::default()
            },
            CompletionItem {
                label: "bar".into(),
                ..Default::default()
            },
        ]);

        state.select_next();
        assert_eq!(state.selected_index, 1);

        state.select_next();
        assert_eq!(state.selected_index, 0);

        state.select_prev();
        assert_eq!(state.selected_index, 1);
    }

    #[test]
    fn test_completion_kind_icon() {
        assert_eq!(CompletionKind::Function.icon(), "f");
        assert_eq!(CompletionKind::Class.icon(), "C");
        assert_eq!(CompletionKind::Variable.icon(), "v");
    }

    #[test]
    fn test_completion_item_default() {
        let item = CompletionItem::default();
        assert!(item.label.is_empty());
        assert!(item.detail.is_none());
    }

    #[test]
    fn test_completion_update_accept() {
        let mut state = CompletionState::new();
        state.set_items(vec![CompletionItem {
            label: "test".into(),
            ..Default::default()
        }]);
        state.show(0.0, 0.0);

        let mut completion = Completion::new(state);
        let accepted = completion.update(CompletionMessage::Accept);
        assert!(accepted.is_some());
        assert!(!completion.state().visible);
    }

    #[test]
    fn test_completion_update_cancel() {
        let mut state = CompletionState::new();
        state.set_items(vec![CompletionItem {
            label: "test".into(),
            ..Default::default()
        }]);
        state.show(0.0, 0.0);

        let mut completion = Completion::new(state);
        completion.update(CompletionMessage::Cancel);
        assert!(!completion.state().visible);
    }

    #[test]
    fn test_completion_view_hidden() {
        let completion = Completion::new(CompletionState::new());
        let _view = completion.view();
    }

    #[test]
    fn test_completion_view_visible() {
        let mut state = CompletionState::new();
        state.set_items(vec![CompletionItem {
            label: "test".into(),
            kind: CompletionKind::Function,
            ..Default::default()
        }]);
        state.show(0.0, 0.0);
        let completion = Completion::new(state);
        let _view = completion.view();
    }
}
