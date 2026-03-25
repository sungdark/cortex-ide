use crate::CodeAction;

/// Code actions state
pub struct CodeActionsState {
    actions: Vec<CodeAction>,
    selected_index: usize,
    visible: bool,
}

impl CodeActionsState {
    pub fn new() -> Self {
        Self {
            actions: Vec::new(),
            selected_index: 0,
            visible: false,
        }
    }
    
    pub fn set_actions(&mut self, actions: Vec<CodeAction>) {
        self.actions = actions;
        self.visible = !self.actions.is_empty();
        self.selected_index = 0;
    }
    
    pub fn clear(&mut self) {
        self.actions.clear();
        self.visible = false;
    }
    
    pub fn select_next(&mut self) {
        if !self.actions.is_empty() {
            self.selected_index = (self.selected_index + 1) % self.actions.len();
        }
    }
    
    pub fn select_previous(&mut self) {
        if !self.actions.is_empty() {
            self.selected_index = self.selected_index.saturating_sub(1);
        }
    }
    
    pub fn selected_action(&self) -> Option<&CodeAction> {
        self.actions.get(self.selected_index)
    }
    
    pub fn is_visible(&self) -> bool {
        self.visible
    }
    
    pub fn show(&mut self) {
        if !self.actions.is_empty() {
            self.visible = true;
        }
    }
    
    pub fn hide(&mut self) {
        self.visible = false;
    }
    
    pub fn actions(&self) -> &[CodeAction] {
        &self.actions
    }
    
    pub fn action_count(&self) -> usize {
        self.actions.len()
    }
    
    pub fn has_preferred(&self) -> bool {
        self.actions.iter().any(|a| a.is_preferred)
    }
    
    pub fn preferred_action(&self) -> Option<&CodeAction> {
        self.actions.iter().find(|a| a.is_preferred)
    }
}

impl Default for CodeActionsState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    fn make_action(title: &str, preferred: bool) -> CodeAction {
        CodeAction {
            title: title.into(),
            kind: None,
            edit: None,
            is_preferred: preferred,
        }
    }
    
    #[test]
    fn test_navigation() {
        let mut state = CodeActionsState::new();
        state.set_actions(vec![
            make_action("Fix 1", false),
            make_action("Fix 2", false),
        ]);
        
        assert_eq!(state.selected_index, 0);
        state.select_next();
        assert_eq!(state.selected_index, 1);
        state.select_next();
        assert_eq!(state.selected_index, 0);
    }
    
    #[test]
    fn test_preferred() {
        let mut state = CodeActionsState::new();
        state.set_actions(vec![
            make_action("Fix 1", false),
            make_action("Fix 2 (preferred)", true),
        ]);
        
        assert!(state.has_preferred());
        assert_eq!(state.preferred_action().unwrap().title, "Fix 2 (preferred)");
    }
}
