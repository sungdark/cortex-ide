//! Variables tree with expansion widget

use crate::theme::tokens::SPACE_4;
use crate::theme::{CortexTheme, ThemeColors};
use iced::widget::{column, container, scrollable, text};
use iced::{Element, Length};

#[derive(Debug, Clone)]
pub struct Variable {
    pub name: String,
    pub value: String,
    pub var_type: String,
    pub children: Vec<Variable>,
}

impl Variable {
    pub fn new(
        name: impl Into<String>,
        value: impl Into<String>,
        var_type: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            value: value.into(),
            var_type: var_type.into(),
            children: Vec::new(),
        }
    }

    pub fn with_children(mut self, children: Vec<Variable>) -> Self {
        self.children = children;
        self
    }

    pub fn child_count(&self) -> usize {
        self.children.len()
    }
}

#[derive(Debug, Clone)]
pub struct Scope {
    pub name: String,
    pub variables: Vec<Variable>,
}

impl Scope {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            variables: Vec::new(),
        }
    }

    pub fn with_variables(mut self, variables: Vec<Variable>) -> Self {
        self.variables = variables;
        self
    }
}

#[derive(Debug, Clone, Default)]
pub struct VariablesState {
    pub scopes: Vec<Scope>,
}

impl VariablesState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_scopes(&mut self, scopes: Vec<Scope>) {
        self.scopes = scopes;
    }

    pub fn total_variables(&self) -> usize {
        self.scopes.iter().map(|s| s.variables.len()).sum()
    }
}

#[derive(Debug, Clone)]
pub enum VariablesMessage {
    ToggleVar(String),
    ExpandAll,
    CollapseAll,
}

pub struct Variables {
    state: VariablesState,
    theme: CortexTheme,
}

impl Variables {
    pub fn new(state: VariablesState) -> Self {
        Self {
            state,
            theme: CortexTheme::default(),
        }
    }

    pub fn state(&self) -> &VariablesState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut VariablesState {
        &mut self.state
    }

    pub fn view(&self) -> Element<'_, VariablesMessage> {
        let colors = ThemeColors::from_theme(self.theme);
        let mut content = column![].spacing(2);

        for scope in &self.state.scopes {
            content = content.push(text(&scope.name).size(11).color(colors.text_muted));
            for var in &scope.variables {
                content = content.push(text(format!("{} = {}", var.name, var.value)).size(12));
            }
        }

        container(scrollable(content))
            .padding(SPACE_4)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

impl Default for Variables {
    fn default() -> Self {
        Self::new(VariablesState::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_variable_creation() {
        let var = Variable::new("x", "42", "i32");
        assert_eq!(var.name, "x");
        assert_eq!(var.value, "42");
    }

    #[test]
    fn test_variable_with_children() {
        let var = Variable::new("obj", "{}", "Object")
            .with_children(vec![Variable::new("a", "1", "i32")]);
        assert_eq!(var.child_count(), 1);
    }

    #[test]
    fn test_scope_creation() {
        let scope = Scope::new("Locals");
        assert_eq!(scope.name, "Locals");
    }

    #[test]
    fn test_variables_state_new() {
        let state = VariablesState::new();
        assert!(state.scopes.is_empty());
    }

    #[test]
    fn test_variables_state_total() {
        let mut state = VariablesState::new();
        state.set_scopes(vec![
            Scope::new("Locals").with_variables(vec![Variable::new("a", "1", "i32")]),
        ]);
        assert_eq!(state.total_variables(), 1);
    }

    #[test]
    fn test_variables_view() {
        let vars = Variables::default();
        let _view = vars.view();
    }
}
