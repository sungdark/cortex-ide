//! Watch expressions panel widget

use crate::theme::{CortexTheme, ThemeColors};
use iced::widget::{button, column, container, row, scrollable, text, text_input};
use iced::{Element, Length};

#[derive(Debug, Clone)]
pub struct WatchExpression {
    pub id: usize,
    pub expression: String,
    pub result: Option<String>,
}

impl WatchExpression {
    pub fn new(id: usize, expression: impl Into<String>) -> Self {
        Self {
            id,
            expression: expression.into(),
            result: None,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct WatchState {
    pub expressions: Vec<WatchExpression>,
    pub new_expression: String,
}

impl WatchState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, expression: String) -> usize {
        let id = self.expressions.len();
        self.expressions.push(WatchExpression::new(id, expression));
        id
    }

    pub fn remove(&mut self, id: usize) -> Option<WatchExpression> {
        if id < self.expressions.len() {
            Some(self.expressions.remove(id))
        } else {
            None
        }
    }

    pub fn count(&self) -> usize {
        self.expressions.len()
    }
}

#[derive(Debug, Clone)]
pub enum WatchMessage {
    AddExpression,
    RemoveExpression(usize),
    NewExpressionChanged(String),
}

pub struct Watch {
    state: WatchState,
    theme: CortexTheme,
}

impl Watch {
    pub fn new(state: WatchState) -> Self {
        Self {
            state,
            theme: CortexTheme::default(),
        }
    }

    pub fn state(&self) -> &WatchState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut WatchState {
        &mut self.state
    }

    pub fn update(&mut self, message: WatchMessage) -> Option<usize> {
        match message {
            WatchMessage::AddExpression => {
                if !self.state.new_expression.is_empty() {
                    let id = self.state.add(self.state.new_expression.clone());
                    self.state.new_expression.clear();
                    Some(id)
                } else {
                    None
                }
            }
            WatchMessage::RemoveExpression(id) => {
                self.state.remove(id);
                None
            }
            WatchMessage::NewExpressionChanged(expr) => {
                self.state.new_expression = expr;
                None
            }
        }
    }

    pub fn view(&self) -> Element<'_, WatchMessage> {
        let _colors = ThemeColors::from_theme(self.theme);

        let input = row![
            text_input("Add expression...", &self.state.new_expression)
                .on_input(WatchMessage::NewExpressionChanged)
                .padding(4)
                .width(Length::Fill),
            button("+").on_press(WatchMessage::AddExpression).padding(4),
        ]
        .spacing(4);

        let mut content = column![input].spacing(2);

        for expr in &self.state.expressions {
            content = content.push(
                row![
                    text(&expr.expression).size(12),
                    button("×")
                        .on_press(WatchMessage::RemoveExpression(expr.id))
                        .padding(2),
                ]
                .spacing(8),
            );
        }

        container(scrollable(content))
            .padding(4)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

impl Default for Watch {
    fn default() -> Self {
        Self::new(WatchState::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_watch_expression_creation() {
        let expr = WatchExpression::new(0, "x + y");
        assert_eq!(expr.id, 0);
        assert_eq!(expr.expression, "x + y");
    }

    #[test]
    fn test_watch_state_new() {
        let state = WatchState::new();
        assert!(state.expressions.is_empty());
    }

    #[test]
    fn test_watch_state_add() {
        let mut state = WatchState::new();
        let id = state.add("x + y".to_string());
        assert_eq!(state.count(), 1);
        assert_eq!(id, 0);
    }

    #[test]
    fn test_watch_state_remove() {
        let mut state = WatchState::new();
        state.add("x".to_string());
        let removed = state.remove(0);
        assert!(removed.is_some());
        assert!(state.expressions.is_empty());
    }

    #[test]
    fn test_watch_update_add() {
        let mut watch = Watch::default();
        watch.state_mut().new_expression = "x".to_string();
        let result = watch.update(WatchMessage::AddExpression);
        assert!(result.is_some());
        assert!(watch.state.new_expression.is_empty());
    }

    #[test]
    fn test_watch_view() {
        let watch = Watch::default();
        let _view = watch.view();
    }
}
