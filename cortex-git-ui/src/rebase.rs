//! Git interactive rebase types.

use serde::{Deserialize, Serialize};

/// Action to perform on a commit during rebase.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RebaseAction {
    Pick,
    Reword,
    Edit,
    Squash,
    Fixup,
    Drop,
}

impl Default for RebaseAction {
    fn default() -> Self {
        Self::Pick
    }
}

/// A single entry in the rebase todo list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RebaseTodo {
    pub action: RebaseAction,
    pub commit_sha: String,
    pub short_sha: String,
    pub message: String,
    pub order: usize,
}

impl RebaseTodo {
    pub fn new(
        action: RebaseAction,
        sha: impl Into<String>,
        short: impl Into<String>,
        message: impl Into<String>,
        order: usize,
    ) -> Self {
        Self {
            action,
            commit_sha: sha.into(),
            short_sha: short.into(),
            message: message.into(),
            order,
        }
    }
}

/// State for the interactive rebase editor.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RebaseState {
    pub todos: Vec<RebaseTodo>,
    pub current_index: Option<usize>,
    pub is_active: bool,
    pub onto_branch: Option<String>,
}

impl RebaseState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn move_up(&mut self, index: usize) -> bool {
        if index > 0 && index < self.todos.len() {
            self.todos.swap(index, index - 1);
            self.todos[index].order = index;
            self.todos[index - 1].order = index - 1;
            true
        } else {
            false
        }
    }

    pub fn move_down(&mut self, index: usize) -> bool {
        if index < self.todos.len().saturating_sub(1) {
            self.todos.swap(index, index + 1);
            self.todos[index].order = index;
            self.todos[index + 1].order = index + 1;
            true
        } else {
            false
        }
    }

    pub fn set_action(&mut self, index: usize, action: RebaseAction) -> bool {
        if let Some(todo) = self.todos.get_mut(index) {
            todo.action = action;
            true
        } else {
            false
        }
    }

    pub fn drop(&mut self, index: usize) -> Option<RebaseTodo> {
        if index < self.todos.len() {
            let removed = self.todos.remove(index);
            for (i, todo) in self.todos.iter_mut().enumerate().skip(index) {
                todo.order = i;
            }
            Some(removed)
        } else {
            None
        }
    }

    pub fn squashes_count(&self) -> usize {
        self.todos
            .iter()
            .filter(|t| matches!(t.action, RebaseAction::Squash | RebaseAction::Fixup))
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_todo(order: usize) -> RebaseTodo {
        RebaseTodo::new(
            RebaseAction::Pick,
            format!("sha{}", order),
            format!("s{}", order),
            format!("msg{}", order),
            order,
        )
    }

    #[test]
    fn test_rebase_action_default() {
        let action = RebaseAction::default();
        assert_eq!(action, RebaseAction::Pick);
    }

    #[test]
    fn test_rebase_todo_new() {
        let todo = RebaseTodo::new(RebaseAction::Reword, "abc", "a", "test", 0);
        assert_eq!(todo.action, RebaseAction::Reword);
        assert_eq!(todo.order, 0);
    }

    #[test]
    fn test_rebase_state_move() {
        let mut state = RebaseState::new();
        state.todos.push(test_todo(0));
        state.todos.push(test_todo(1));
        state.todos.push(test_todo(2));

        assert!(state.move_up(0) == false);
        assert!(state.move_up(1) == true);
        assert_eq!(state.todos[0].short_sha, "s1");

        assert!(state.move_down(0) == true);
        assert_eq!(state.todos[0].short_sha, "s0");
    }

    #[test]
    fn test_rebase_state_set_action() {
        let mut state = RebaseState::new();
        state.todos.push(test_todo(0));
        state.set_action(0, RebaseAction::Squash);
        assert_eq!(state.todos[0].action, RebaseAction::Squash);
    }

    #[test]
    fn test_rebase_state_drop() {
        let mut state = RebaseState::new();
        state.todos.push(test_todo(0));
        state.todos.push(test_todo(1));
        let removed = state.drop(0);
        assert!(removed.is_some());
        assert_eq!(state.todos.len(), 1);
        assert_eq!(state.todos[0].order, 0);
    }
}
