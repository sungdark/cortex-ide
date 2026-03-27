//! Diagnostics state management for gutter display
//!
//! Provides efficient line-based indexing for quick diagnostic lookup.

use crate::{Diagnostic, DiagnosticSeverity};
use std::collections::HashMap;

/// Diagnostics state organized by line
pub struct DiagnosticsState {
    diagnostics: Vec<Diagnostic>,
    by_line: HashMap<usize, Vec<DiagnosticSeverity>>,
}

impl DiagnosticsState {
    /// Create a new empty diagnostics state
    pub fn new() -> Self {
        Self {
            diagnostics: Vec::new(),
            by_line: HashMap::new(),
        }
    }

    /// Set diagnostics and rebuild the line index
    pub fn set_diagnostics(&mut self, diagnostics: Vec<Diagnostic>) {
        self.diagnostics = diagnostics;
        self.rebuild_index();
    }

    /// Clear all diagnostics
    pub fn clear(&mut self) {
        self.diagnostics.clear();
        self.by_line.clear();
    }

    /// Get the most severe diagnostic on a line (Error > Warning > Info > Hint)
    pub fn get_line_severity(&self, line: usize) -> Option<DiagnosticSeverity> {
        self.by_line
            .get(&line)
            .and_then(|severities| severities.iter().min().copied())
    }

    /// Get all diagnostics that span a given line
    pub fn get_line_diagnostics(&self, line: usize) -> Vec<&Diagnostic> {
        self.diagnostics
            .iter()
            .filter(|d| d.range.start.line <= line && d.range.end.line >= line)
            .collect()
    }

    /// Count of error-level diagnostics
    pub fn error_count(&self) -> usize {
        self.diagnostics
            .iter()
            .filter(|d| matches!(d.severity, DiagnosticSeverity::Error))
            .count()
    }

    /// Count of warning-level diagnostics
    pub fn warning_count(&self) -> usize {
        self.diagnostics
            .iter()
            .filter(|d| matches!(d.severity, DiagnosticSeverity::Warning))
            .count()
    }

    /// Count of information-level diagnostics
    pub fn info_count(&self) -> usize {
        self.diagnostics
            .iter()
            .filter(|d| matches!(d.severity, DiagnosticSeverity::Information))
            .count()
    }

    /// Check if there are any diagnostics
    pub fn has_diagnostics(&self) -> bool {
        !self.diagnostics.is_empty()
    }

    /// Rebuild the line-based index from current diagnostics
    fn rebuild_index(&mut self) {
        self.by_line.clear();

        for diag in &self.diagnostics {
            for line in diag.range.start.line..=diag.range.end.line {
                self.by_line.entry(line).or_default().push(diag.severity);
            }
        }
    }
}

impl Default for DiagnosticsState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Position, Range};

    fn make_diagnostic(line: usize, severity: DiagnosticSeverity) -> Diagnostic {
        Diagnostic {
            range: Range {
                start: Position { line, character: 0 },
                end: Position {
                    line,
                    character: 10,
                },
            },
            severity,
            message: "test".into(),
            source: None,
            code: None,
        }
    }

    #[test]
    fn test_severity_by_line() {
        let mut state = DiagnosticsState::new();
        state.set_diagnostics(vec![
            make_diagnostic(0, DiagnosticSeverity::Error),
            make_diagnostic(0, DiagnosticSeverity::Warning),
            make_diagnostic(5, DiagnosticSeverity::Error),
        ]);

        assert_eq!(state.get_line_severity(0), Some(DiagnosticSeverity::Error));
        assert_eq!(state.get_line_severity(5), Some(DiagnosticSeverity::Error));
        assert!(state.get_line_severity(10).is_none());
    }

    #[test]
    fn test_counts() {
        let mut state = DiagnosticsState::new();
        state.set_diagnostics(vec![
            make_diagnostic(0, DiagnosticSeverity::Error),
            make_diagnostic(1, DiagnosticSeverity::Error),
            make_diagnostic(2, DiagnosticSeverity::Warning),
        ]);

        assert_eq!(state.error_count(), 2);
        assert_eq!(state.warning_count(), 1);
    }

    #[test]
    fn test_clear() {
        let mut state = DiagnosticsState::new();
        state.set_diagnostics(vec![make_diagnostic(0, DiagnosticSeverity::Error)]);
        assert!(state.has_diagnostics());

        state.clear();
        assert!(!state.has_diagnostics());
        assert_eq!(state.error_count(), 0);
    }

    #[test]
    fn test_multiline_diagnostic() {
        let mut state = DiagnosticsState::new();
        let diag = Diagnostic {
            range: Range {
                start: Position {
                    line: 1,
                    character: 0,
                },
                end: Position {
                    line: 3,
                    character: 10,
                },
            },
            severity: DiagnosticSeverity::Warning,
            message: "multiline".into(),
            source: None,
            code: None,
        };
        state.set_diagnostics(vec![diag]);

        assert_eq!(
            state.get_line_severity(1),
            Some(DiagnosticSeverity::Warning)
        );
        assert_eq!(
            state.get_line_severity(2),
            Some(DiagnosticSeverity::Warning)
        );
        assert_eq!(
            state.get_line_severity(3),
            Some(DiagnosticSeverity::Warning)
        );
        assert!(state.get_line_severity(0).is_none());
        assert!(state.get_line_severity(4).is_none());
    }

    #[test]
    fn test_get_line_diagnostics() {
        let mut state = DiagnosticsState::new();
        let diag1 = make_diagnostic(5, DiagnosticSeverity::Error);
        let diag2 = make_diagnostic(10, DiagnosticSeverity::Warning);
        state.set_diagnostics(vec![diag1.clone(), diag2.clone()]);

        let line5_diags = state.get_line_diagnostics(5);
        assert_eq!(line5_diags.len(), 1);

        let line7_diags = state.get_line_diagnostics(7);
        assert!(line7_diags.is_empty());
    }
}
