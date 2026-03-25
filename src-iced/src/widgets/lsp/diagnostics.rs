//! Diagnostic squiggles and panel

use crate::theme::{CortexTheme, ThemeColors};
use iced::widget::{column, container, row, scrollable, text};
use iced::{Color, Element, Length};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DiagnosticSeverity {
    Error,
    Warning,
    Information,
    Hint,
}

impl DiagnosticSeverity {
    pub fn color(&self, colors: &ThemeColors) -> Color {
        match self {
            DiagnosticSeverity::Error => colors.error,
            DiagnosticSeverity::Warning => colors.warning,
            DiagnosticSeverity::Information => colors.info,
            DiagnosticSeverity::Hint => colors.text_muted,
        }
    }

    pub fn icon(&self) -> &'static str {
        match self {
            DiagnosticSeverity::Error => "✕",
            DiagnosticSeverity::Warning => "⚠",
            DiagnosticSeverity::Information => "ℹ",
            DiagnosticSeverity::Hint => "💡",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Diagnostic {
    pub severity: DiagnosticSeverity,
    pub message: String,
    pub source: Option<String>,
    pub code: Option<String>,
    pub line: usize,
    pub column: usize,
    pub end_line: usize,
    pub end_column: usize,
}

impl Diagnostic {
    pub fn new(
        severity: DiagnosticSeverity,
        message: impl Into<String>,
        line: usize,
        column: usize,
    ) -> Self {
        Self {
            severity,
            message: message.into(),
            source: None,
            code: None,
            line,
            column,
            end_line: line,
            end_column: column,
        }
    }

    pub fn error(message: impl Into<String>, line: usize, column: usize) -> Self {
        Self::new(DiagnosticSeverity::Error, message, line, column)
    }

    pub fn warning(message: impl Into<String>, line: usize, column: usize) -> Self {
        Self::new(DiagnosticSeverity::Warning, message, line, column)
    }

    pub fn hint(message: impl Into<String>, line: usize, column: usize) -> Self {
        Self::new(DiagnosticSeverity::Hint, message, line, column)
    }

    pub fn with_source(mut self, source: impl Into<String>) -> Self {
        self.source = Some(source.into());
        self
    }

    pub fn with_code(mut self, code: impl Into<String>) -> Self {
        self.code = Some(code.into());
        self
    }
}

#[derive(Debug, Clone, Default)]
pub struct DiagnosticsState {
    pub diagnostics: HashMap<String, Vec<Diagnostic>>,
    pub selected_index: Option<usize>,
    pub panel_visible: bool,
    pub filter: Option<DiagnosticSeverity>,
}

impl DiagnosticsState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_diagnostics(&mut self, uri: String, diagnostics: Vec<Diagnostic>) {
        self.diagnostics.insert(uri, diagnostics);
    }

    pub fn clear_diagnostics(&mut self, uri: &str) {
        self.diagnostics.remove(uri);
    }

    pub fn all_diagnostics(&self) -> Vec<&Diagnostic> {
        self.diagnostics.values().flat_map(|v| v.iter()).collect()
    }

    pub fn errors_count(&self) -> usize {
        self.all_diagnostics()
            .iter()
            .filter(|d| d.severity == DiagnosticSeverity::Error)
            .count()
    }

    pub fn warnings_count(&self) -> usize {
        self.all_diagnostics()
            .iter()
            .filter(|d| d.severity == DiagnosticSeverity::Warning)
            .count()
    }

    pub fn toggle_panel(&mut self) {
        self.panel_visible = !self.panel_visible;
    }

    pub fn set_filter(&mut self, severity: Option<DiagnosticSeverity>) {
        self.filter = severity;
    }
}

#[derive(Debug, Clone)]
pub enum DiagnosticsMessage {
    TogglePanel,
    SelectDiagnostic(usize),
    ClearFilter,
    FilterBy(DiagnosticSeverity),
    GoToDiagnostic { line: usize, column: usize },
}

pub struct Diagnostics {
    state: DiagnosticsState,
    theme: CortexTheme,
}

impl Diagnostics {
    pub fn new(state: DiagnosticsState) -> Self {
        Self {
            state,
            theme: CortexTheme::default(),
        }
    }

    pub fn with_theme(mut self, theme: CortexTheme) -> Self {
        self.theme = theme;
        self
    }

    pub fn state(&self) -> &DiagnosticsState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut DiagnosticsState {
        &mut self.state
    }

    pub fn update(&mut self, message: DiagnosticsMessage) -> Option<(usize, usize)> {
        match message {
            DiagnosticsMessage::TogglePanel => {
                self.state.toggle_panel();
                None
            }
            DiagnosticsMessage::SelectDiagnostic(idx) => {
                self.state.selected_index = Some(idx);
                let all = self.state.all_diagnostics();
                all.get(idx).map(|d| (d.line, d.column))
            }
            DiagnosticsMessage::ClearFilter => {
                self.state.set_filter(None);
                None
            }
            DiagnosticsMessage::FilterBy(severity) => {
                self.state.set_filter(Some(severity));
                None
            }
            DiagnosticsMessage::GoToDiagnostic { line, column } => Some((line, column)),
        }
    }

    pub fn view_status(&self) -> Element<'_, DiagnosticsMessage> {
        let colors = ThemeColors::from_theme(self.theme);
        let errors = self.state.errors_count();
        let warnings = self.state.warnings_count();

        container(
            row![
                text(format!("{} {}", DiagnosticSeverity::Error.icon(), errors))
                    .size(12)
                    .color(if errors > 0 {
                        colors.error
                    } else {
                        colors.text_muted
                    }),
                text(format!(
                    "{} {}",
                    DiagnosticSeverity::Warning.icon(),
                    warnings
                ))
                .size(12)
                .color(if warnings > 0 {
                    colors.warning
                } else {
                    colors.text_muted
                }),
            ]
            .spacing(12),
        )
        .padding([4, 8])
        .style(move |_theme| container::Style {
            background: Some(iced::Background::Color(colors.surface)),
            border: iced::Border {
                radius: 4.0.into(),
                width: 1.0,
                color: colors.border,
            },
            ..Default::default()
        })
        .into()
    }

    pub fn view_panel(&self) -> Element<'_, DiagnosticsMessage> {
        if !self.state.panel_visible {
            return container(row![])
                .width(Length::Shrink)
                .height(Length::Shrink)
                .into();
        }

        let colors = ThemeColors::from_theme(self.theme);
        let all_diagnostics = self.state.all_diagnostics();
        let filtered: Vec<_> = if let Some(filter) = self.state.filter {
            all_diagnostics
                .into_iter()
                .filter(|d| d.severity == filter)
                .collect()
        } else {
            all_diagnostics
        };

        let items: Vec<Element<'_, DiagnosticsMessage>> = filtered
            .iter()
            .enumerate()
            .map(|(idx, diag)| {
                let severity_color = diag.severity.color(&colors);
                let is_selected = self.state.selected_index == Some(idx);

                container(
                    row![
                        text(diag.severity.icon()).size(14).color(severity_color),
                        column![
                            text(&diag.message).size(12).color(colors.text),
                            text(format!(
                                "Line {}, Column {}",
                                diag.line + 1,
                                diag.column + 1
                            ))
                            .size(10)
                            .color(colors.text_muted),
                        ]
                        .spacing(2),
                    ]
                    .spacing(8)
                    .align_y(iced::Alignment::Center),
                )
                .padding([8, 12])
                .width(Length::Fill)
                .style(move |_theme| container::Style {
                    background: Some(iced::Background::Color(if is_selected {
                        Color::from_rgba(colors.accent.r, colors.accent.g, colors.accent.b, 0.15)
                    } else {
                        Color::TRANSPARENT
                    })),
                    border: iced::Border {
                        radius: 0.0.into(),
                        width: 0.0,
                        color: Color::TRANSPARENT,
                    },
                    ..Default::default()
                })
                .into()
            })
            .collect();

        let content = if items.is_empty() {
            column![text("No diagnostics").size(12).color(colors.text_muted),]
        } else {
            column(items).spacing(0)
        };

        container(scrollable(content))
            .padding(0)
            .width(Length::Fill)
            .height(Length::FillPortion(3))
            .style(move |_theme| container::Style {
                background: Some(iced::Background::Color(colors.elevated)),
                border: iced::Border {
                    radius: 4.0.into(),
                    width: 1.0,
                    color: colors.border,
                },
                ..Default::default()
            })
            .into()
    }
}

impl Default for Diagnostics {
    fn default() -> Self {
        Self::new(DiagnosticsState::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_diagnostic_severity_color() {
        let colors = ThemeColors::dark();
        assert_eq!(DiagnosticSeverity::Error.color(&colors), colors.error);
        assert_eq!(DiagnosticSeverity::Warning.color(&colors), colors.warning);
    }

    #[test]
    fn test_diagnostic_creation() {
        let diag = Diagnostic::error("test error", 0, 0);
        assert_eq!(diag.message, "test error");
        assert_eq!(diag.severity, DiagnosticSeverity::Error);
    }

    #[test]
    fn test_diagnostic_with_source() {
        let diag = Diagnostic::warning("test", 0, 0).with_source("eslint");
        assert_eq!(diag.source, Some("eslint".to_string()));
    }

    #[test]
    fn test_diagnostics_state_default() {
        let state = DiagnosticsState::default();
        assert!(!state.panel_visible);
        assert!(state.diagnostics.is_empty());
    }

    #[test]
    fn test_diagnostics_state_add() {
        let mut state = DiagnosticsState::new();
        state.add_diagnostics("file.ts".to_string(), vec![Diagnostic::error("err", 0, 0)]);
        assert_eq!(state.all_diagnostics().len(), 1);
    }

    #[test]
    fn test_diagnostics_state_counts() {
        let mut state = DiagnosticsState::new();
        state.add_diagnostics(
            "file.ts".to_string(),
            vec![
                Diagnostic::error("err1", 0, 0),
                Diagnostic::error("err2", 1, 0),
                Diagnostic::warning("warn1", 2, 0),
            ],
        );
        assert_eq!(state.errors_count(), 2);
        assert_eq!(state.warnings_count(), 1);
    }

    #[test]
    fn test_diagnostics_toggle_panel() {
        let mut state = DiagnosticsState::new();
        state.toggle_panel();
        assert!(state.panel_visible);
        state.toggle_panel();
        assert!(!state.panel_visible);
    }

    #[test]
    fn test_diagnostics_view_status() {
        let diag = Diagnostics::new(DiagnosticsState::new());
        let _view = diag.view_status();
    }

    #[test]
    fn test_diagnostics_update_toggle() {
        let mut diag = Diagnostics::new(DiagnosticsState::new());
        diag.update(DiagnosticsMessage::TogglePanel);
        assert!(diag.state().panel_visible);
    }

    #[test]
    fn test_diagnostics_update_filter() {
        let mut diag = Diagnostics::new(DiagnosticsState::new());
        diag.update(DiagnosticsMessage::FilterBy(DiagnosticSeverity::Error));
        assert_eq!(diag.state().filter, Some(DiagnosticSeverity::Error));
    }
}
