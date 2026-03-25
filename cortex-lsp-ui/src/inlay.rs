use crate::{InlayHint, InlayHintKind};
use std::collections::HashMap;

/// Inlay hints state organized by line
pub struct InlayState {
    hints: Vec<InlayHint>,
    by_line: HashMap<usize, Vec<usize>>,
    enabled: bool,
}

impl InlayState {
    pub fn new() -> Self {
        Self {
            hints: Vec::new(),
            by_line: HashMap::new(),
            enabled: true,
        }
    }
    
    pub fn set_hints(&mut self, hints: Vec<InlayHint>) {
        self.hints = hints;
        self.rebuild_index();
    }
    
    pub fn clear(&mut self) {
        self.hints.clear();
        self.by_line.clear();
    }
    
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }
    
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }
    
    pub fn get_line_hints(&self, line: usize) -> Vec<&InlayHint> {
        if !self.enabled {
            return Vec::new();
        }
        
        self.by_line
            .get(&line)
            .map(|indices| indices.iter().map(|&i| &self.hints[i]).collect())
            .unwrap_or_default()
    }
    
    pub fn get_hints_for_range(&self, start_line: usize, end_line: usize) -> Vec<&InlayHint> {
        if !self.enabled {
            return Vec::new();
        }
        
        self.hints
            .iter()
            .filter(|h| h.position.line >= start_line && h.position.line <= end_line)
            .collect()
    }
    
    pub fn hint_count(&self) -> usize {
        self.hints.len()
    }
    
    pub fn type_hints_count(&self) -> usize {
        self.hints.iter()
            .filter(|h| matches!(h.kind, InlayHintKind::Type))
            .count()
    }
    
    pub fn parameter_hints_count(&self) -> usize {
        self.hints.iter()
            .filter(|h| matches!(h.kind, InlayHintKind::Parameter))
            .count()
    }
    
    fn rebuild_index(&mut self) {
        self.by_line.clear();
        
        for (i, hint) in self.hints.iter().enumerate() {
            self.by_line
                .entry(hint.position.line)
                .or_default()
                .push(i);
        }
    }
}

impl Default for InlayState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{InlayHintLabel, Position};
    
    fn make_hint(line: usize, character: usize, kind: InlayHintKind) -> InlayHint {
        InlayHint {
            position: Position { line, character },
            label: InlayHintLabel::String(": i32".into()),
            kind,
            padding_left: true,
            padding_right: false,
        }
    }
    
    #[test]
    fn test_line_hints() {
        let mut state = InlayState::new();
        state.set_hints(vec![
            make_hint(0, 5, InlayHintKind::Type),
            make_hint(0, 10, InlayHintKind::Parameter),
            make_hint(5, 5, InlayHintKind::Type),
        ]);
        
        let line_0_hints = state.get_line_hints(0);
        assert_eq!(line_0_hints.len(), 2);
        
        let line_5_hints = state.get_line_hints(5);
        assert_eq!(line_5_hints.len(), 1);
    }
    
    #[test]
    fn test_disabled() {
        let mut state = InlayState::new();
        state.set_hints(vec![make_hint(0, 5, InlayHintKind::Type)]);
        state.set_enabled(false);
        
        assert_eq!(state.get_line_hints(0).len(), 0);
        assert!(!state.is_enabled());
    }
    
    #[test]
    fn test_counts() {
        let mut state = InlayState::new();
        state.set_hints(vec![
            make_hint(0, 5, InlayHintKind::Type),
            make_hint(1, 5, InlayHintKind::Type),
            make_hint(2, 5, InlayHintKind::Parameter),
        ]);
        
        assert_eq!(state.type_hints_count(), 2);
        assert_eq!(state.parameter_hints_count(), 1);
    }
}
