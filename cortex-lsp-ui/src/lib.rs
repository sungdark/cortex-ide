//! cortex-lsp-ui crate - LSP diagnostics and completions UI

use serde::{Deserialize, Serialize};

pub mod code_actions;
pub mod completion;
pub mod diagnostics;
pub mod hover;
pub mod inlay;
pub mod signature;

/// Completion item kind
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum CompletionItemKind {
    #[default]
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
}

/// A completion item for the dropdown
#[derive(Debug, Clone)]
pub struct CompletionItem {
    pub label: String,
    pub kind: CompletionItemKind,
    pub detail: Option<String>,
    pub documentation: Option<String>,
    pub insert_text: Option<String>,
}

/// Position in a text document (line and character)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Position {
    pub line: usize,
    pub character: usize,
}

impl Position {
    pub fn new(line: usize, character: usize) -> Self {
        Self { line, character }
    }
}

/// Range in a text document defined by start and end positions
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Range {
    pub start: Position,
    pub end: Position,
}

impl Range {
    pub fn new(start: Position, end: Position) -> Self {
        Self { start, end }
    }
}

/// Diagnostic severity level
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum DiagnosticSeverity {
    Error = 1,
    Warning = 2,
    Information = 3,
    Hint = 4,
}

/// A diagnostic message
#[derive(Debug, Clone)]
pub struct Diagnostic {
    pub range: Range,
    pub severity: DiagnosticSeverity,
    pub message: String,
    pub source: Option<String>,
    pub code: Option<String>,
}

/// Markup kind for hover content
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkupKind {
    PlainText,
    Markdown,
}

/// Markup content with kind and value
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarkupContent {
    pub kind: MarkupKind,
    pub value: String,
}

impl MarkupContent {
    pub fn new(kind: MarkupKind, value: impl Into<String>) -> Self {
        Self {
            kind,
            value: value.into(),
        }
    }
}

/// Hover contents - either plain string or markup content
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HoverContents {
    String(String),
    Markup(MarkupContent),
}

/// LSP Hover response
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hover {
    pub range: Option<Range>,
    pub contents: HoverContents,
}

impl Hover {
    pub fn new(contents: HoverContents) -> Self {
        Self {
            range: None,
            contents,
        }
    }

    pub fn with_range(mut self, range: Range) -> Self {
        self.range = Some(range);
        self
    }
}

/// Text edit for code actions
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextEdit {
    pub range: Range,
    pub new_text: String,
}

/// Workspace edit containing multiple changes
#[derive(Debug, Clone, Default)]
pub struct WorkspaceEdit {
    pub changes: Vec<(String, Vec<TextEdit>)>,
}

/// Code action kind (e.g., "quickfix", "refactor")
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeActionKind(pub String);

impl CodeActionKind {
    pub fn quick_fix() -> Self {
        Self("quickfix".into())
    }
    pub fn refactor() -> Self {
        Self("refactor".into())
    }
    pub fn refactor_extract() -> Self {
        Self("refactor.extract".into())
    }
    pub fn refactor_inline() -> Self {
        Self("refactor.inline".into())
    }
    pub fn refactor_rewrite() -> Self {
        Self("refactor.rewrite".into())
    }
    pub fn source() -> Self {
        Self("source".into())
    }
    pub fn source_organize_imports() -> Self {
        Self("source.organizeImports".into())
    }
}

/// Code action for quick fixes and refactoring
#[derive(Debug, Clone)]
pub struct CodeAction {
    pub title: String,
    pub kind: Option<CodeActionKind>,
    pub edit: Option<WorkspaceEdit>,
    pub is_preferred: bool,
}

/// Parameter label - either a string or a range within the signature label
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParameterLabel {
    String(String),
    Range(usize, usize),
}

/// Parameter information for a signature
#[derive(Debug, Clone)]
pub struct ParameterInformation {
    pub label: ParameterLabel,
    pub documentation: Option<String>,
}

/// Signature information representing a callable signature
#[derive(Debug, Clone)]
pub struct SignatureInformation {
    pub label: String,
    pub documentation: Option<String>,
    pub parameters: Vec<ParameterInformation>,
}

/// Signature help response from LSP server
#[derive(Debug, Clone)]
pub struct SignatureHelp {
    pub signatures: Vec<SignatureInformation>,
    pub active_signature: usize,
    pub active_parameter: usize,
}

/// Inlay hint kind
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InlayHintKind {
    Type,
    Parameter,
}

/// Inlay hint label - either a string or a list of label parts
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InlayHintLabel {
    String(String),
    Parts(Vec<InlayHintLabelPart>),
}

/// A part of an inlay hint label
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InlayHintLabelPart {
    pub value: String,
    pub location: Option<String>,
}

/// Inlay hint for inline type/parameter display
#[derive(Debug, Clone)]
pub struct InlayHint {
    pub position: Position,
    pub label: InlayHintLabel,
    pub kind: InlayHintKind,
    pub padding_left: bool,
    pub padding_right: bool,
}

/// Master LSP state manager for tracking all LSP features
#[derive(Debug, Clone, Default)]
pub struct LspState {
    pub diagnostics: Vec<Diagnostic>,
    pub completions: Vec<CompletionItem>,
    pub hover: Option<Hover>,
    pub code_actions: Vec<CodeAction>,
    pub signature_help: Option<SignatureHelp>,
    pub inlay_hints: Vec<InlayHint>,
}

impl LspState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clear_diagnostics(&mut self) {
        self.diagnostics.clear();
    }

    pub fn set_diagnostics(&mut self, diagnostics: Vec<Diagnostic>) {
        self.diagnostics = diagnostics;
    }

    pub fn add_diagnostic(&mut self, diagnostic: Diagnostic) {
        self.diagnostics.push(diagnostic);
    }

    pub fn set_completions(&mut self, completions: Vec<CompletionItem>) {
        self.completions = completions;
    }

    pub fn clear_completions(&mut self) {
        self.completions.clear();
    }

    pub fn set_hover(&mut self, hover: Option<Hover>) {
        self.hover = hover;
    }

    pub fn clear_hover(&mut self) {
        self.hover = None;
    }

    pub fn set_code_actions(&mut self, actions: Vec<CodeAction>) {
        self.code_actions = actions;
    }

    pub fn clear_code_actions(&mut self) {
        self.code_actions.clear();
    }

    pub fn set_signature_help(&mut self, help: Option<SignatureHelp>) {
        self.signature_help = help;
    }

    pub fn clear_signature_help(&mut self) {
        self.signature_help = None;
    }

    pub fn set_inlay_hints(&mut self, hints: Vec<InlayHint>) {
        self.inlay_hints = hints;
    }

    pub fn clear_inlay_hints(&mut self) {
        self.inlay_hints.clear();
    }

    pub fn clear_all(&mut self) {
        self.diagnostics.clear();
        self.completions.clear();
        self.hover = None;
        self.code_actions.clear();
        self.signature_help = None;
        self.inlay_hints.clear();
    }

    /// Get diagnostics at a specific position
    pub fn diagnostics_at(&self, position: Position) -> impl Iterator<Item = &Diagnostic> {
        self.diagnostics.iter().filter(move |d| {
            let start = d.range.start;
            let end = d.range.end;
            position.line >= start.line
                && position.line <= end.line
                && (position.line > start.line || position.character >= start.character)
                && (position.line < end.line || position.character <= end.character)
        })
    }

    /// Check if there are any error-level diagnostics
    pub fn has_errors(&self) -> bool {
        self.diagnostics
            .iter()
            .any(|d| matches!(d.severity, DiagnosticSeverity::Error))
    }

    /// Check if there are any warning-level diagnostics
    pub fn has_warnings(&self) -> bool {
        self.diagnostics
            .iter()
            .any(|d| matches!(d.severity, DiagnosticSeverity::Warning))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_position_new() {
        let pos = Position::new(5, 10);
        assert_eq!(pos.line, 5);
        assert_eq!(pos.character, 10);
    }

    #[test]
    fn test_range_new() {
        let range = Range::new(Position::new(1, 5), Position::new(3, 10));
        assert_eq!(range.start.line, 1);
        assert_eq!(range.end.line, 3);
    }

    #[test]
    fn test_position_serialize_deserialize() {
        let pos = Position::new(5, 10);
        let json = serde_json::to_string(&pos).unwrap();
        let deserialized: Position = serde_json::from_str(&json).unwrap();
        assert_eq!(pos, deserialized);
    }

    #[test]
    fn test_range_serialize_deserialize() {
        let range = Range::new(Position::new(1, 5), Position::new(3, 10));
        let json = serde_json::to_string(&range).unwrap();
        let deserialized: Range = serde_json::from_str(&json).unwrap();
        assert_eq!(range, deserialized);
    }

    #[test]
    fn test_lsp_state_new() {
        let state = LspState::new();
        assert!(state.diagnostics.is_empty());
        assert!(state.completions.is_empty());
        assert!(state.hover.is_none());
        assert!(state.code_actions.is_empty());
        assert!(state.signature_help.is_none());
        assert!(state.inlay_hints.is_empty());
    }

    #[test]
    fn test_lsp_state_add_diagnostic() {
        let mut state = LspState::new();
        state.add_diagnostic(Diagnostic {
            range: Range::new(Position::new(0, 0), Position::new(0, 10)),
            severity: DiagnosticSeverity::Error,
            message: "test error".into(),
            source: None,
            code: None,
        });
        assert_eq!(state.diagnostics.len(), 1);
        assert!(state.has_errors());
    }

    #[test]
    fn test_lsp_state_set_completions() {
        let mut state = LspState::new();
        state.set_completions(vec![
            CompletionItem {
                label: "foo".into(),
                kind: CompletionItemKind::Function,
                detail: None,
                documentation: None,
                insert_text: None,
            },
        ]);
        assert_eq!(state.completions.len(), 1);
    }

    #[test]
    fn test_lsp_state_set_hover() {
        let mut state = LspState::new();
        state.set_hover(Some(Hover::new(HoverContents::String("type info".into()))));
        assert!(state.hover.is_some());
    }

    #[test]
    fn test_lsp_state_clear_all() {
        let mut state = LspState::new();
        state.add_diagnostic(Diagnostic {
            range: Range::new(Position::new(0, 0), Position::new(0, 10)),
            severity: DiagnosticSeverity::Error,
            message: "test".into(),
            source: None,
            code: None,
        });
        state.set_completions(vec![CompletionItem {
            label: "foo".into(),
            kind: CompletionItemKind::Function,
            detail: None,
            documentation: None,
            insert_text: None,
        }]);
        state.clear_all();
        assert!(state.diagnostics.is_empty());
        assert!(state.completions.is_empty());
    }

    #[test]
    fn test_lsp_state_has_errors_and_warnings() {
        let mut state = LspState::new();
        state.add_diagnostic(Diagnostic {
            range: Range::new(Position::new(0, 0), Position::new(0, 10)),
            severity: DiagnosticSeverity::Error,
            message: "error".into(),
            source: None,
            code: None,
        });
        state.add_diagnostic(Diagnostic {
            range: Range::new(Position::new(1, 0), Position::new(1, 10)),
            severity: DiagnosticSeverity::Warning,
            message: "warning".into(),
            source: None,
            code: None,
        });
        assert!(state.has_errors());
        assert!(state.has_warnings());
    }

    #[test]
    fn test_lsp_state_diagnostics_at() {
        let mut state = LspState::new();
        state.set_diagnostics(vec![
            Diagnostic {
                range: Range::new(Position::new(1, 0), Position::new(2, 10)),
                severity: DiagnosticSeverity::Error,
                message: "multine error".into(),
                source: None,
                code: None,
            },
            Diagnostic {
                range: Range::new(Position::new(5, 5), Position::new(5, 15)),
                severity: DiagnosticSeverity::Warning,
                message: "single line warning".into(),
                source: None,
                code: None,
            },
        ]);

        // Position inside first diagnostic
        let diags: Vec<_> = state.diagnostics_at(Position::new(1, 5)).collect();
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].message, "multine error");

        // Position inside second diagnostic
        let diags: Vec<_> = state.diagnostics_at(Position::new(5, 10)).collect();
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].message, "single line warning");

        // Position outside any diagnostic
        let diags: Vec<_> = state.diagnostics_at(Position::new(10, 0)).collect();
        assert!(diags.is_empty());
    }
}
