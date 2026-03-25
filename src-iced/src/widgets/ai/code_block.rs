//! Code block rendering in chat

use crate::theme::{CortexTheme, ThemeColors};
use iced::widget::{container, text};
use iced::{Element, Length};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CodeLanguage {
    Rust,
    TypeScript,
    JavaScript,
    Python,
    Go,
    Unknown,
}

impl CodeLanguage {
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "rust" | "rs" => CodeLanguage::Rust,
            "typescript" | "ts" | "tsx" => CodeLanguage::TypeScript,
            "javascript" | "js" | "jsx" => CodeLanguage::JavaScript,
            "python" | "py" => CodeLanguage::Python,
            "go" | "golang" => CodeLanguage::Go,
            _ => CodeLanguage::Unknown,
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            CodeLanguage::Rust => "Rust",
            CodeLanguage::TypeScript => "TypeScript",
            CodeLanguage::JavaScript => "JavaScript",
            CodeLanguage::Python => "Python",
            CodeLanguage::Go => "Go",
            CodeLanguage::Unknown => "Code",
        }
    }
}

#[derive(Debug, Clone)]
pub struct CodeBlock {
    pub code: String,
    pub language: CodeLanguage,
}

impl CodeBlock {
    pub fn new(code: impl Into<String>, language: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            language: CodeLanguage::from_str(&language.into()),
        }
    }

    pub fn line_count(&self) -> usize {
        self.code.lines().count()
    }

    pub fn char_count(&self) -> usize {
        self.code.len()
    }

    pub fn is_empty(&self) -> bool {
        self.code.trim().is_empty()
    }

    pub fn view(&self, colors: &ThemeColors) -> Element<'_, ()> {
        let bg_color = colors.elevated;
        container(text(&self.code).size(12))
            .padding(12)
            .width(Length::Fill)
            .style(move |_theme| container::Style {
                background: Some(iced::Background::Color(bg_color)),
                ..Default::default()
            })
            .into()
    }
}

#[derive(Debug, Clone)]
pub enum CodeBlockAction {
    Copy,
    Insert,
}

pub struct CodeBlockRenderer {
    theme: CortexTheme,
    max_lines: usize,
}

impl CodeBlockRenderer {
    pub fn new() -> Self {
        Self {
            theme: CortexTheme::default(),
            max_lines: 100,
        }
    }

    pub fn with_max_lines(mut self, max: usize) -> Self {
        self.max_lines = max;
        self
    }

    pub fn render<'a>(&self, block: &'a CodeBlock) -> Element<'a, ()> {
        let colors = ThemeColors::from_theme(self.theme);
        let bg_color = colors.elevated;
        container(text(&block.code).size(12))
            .padding(12)
            .width(Length::Fill)
            .style(move |_theme| container::Style {
                background: Some(iced::Background::Color(bg_color)),
                ..Default::default()
            })
            .into()
    }
}

impl Default for CodeBlockRenderer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_code_language_from_str() {
        assert_eq!(CodeLanguage::from_str("rust"), CodeLanguage::Rust);
        assert_eq!(CodeLanguage::from_str("rs"), CodeLanguage::Rust);
        assert_eq!(CodeLanguage::from_str("python"), CodeLanguage::Python);
    }

    #[test]
    fn test_code_language_display_name() {
        assert_eq!(CodeLanguage::Rust.display_name(), "Rust");
        assert_eq!(CodeLanguage::Python.display_name(), "Python");
    }

    #[test]
    fn test_code_block_creation() {
        let block = CodeBlock::new("fn main() {}", "rust");
        assert_eq!(block.code, "fn main() {}");
        assert_eq!(block.language, CodeLanguage::Rust);
    }

    #[test]
    fn test_code_block_line_count() {
        let block = CodeBlock::new("line1\nline2\nline3", "rust");
        assert_eq!(block.line_count(), 3);
    }

    #[test]
    fn test_code_block_char_count() {
        let block = CodeBlock::new("hello", "rust");
        assert_eq!(block.char_count(), 5);
    }

    #[test]
    fn test_code_block_is_empty() {
        let block = CodeBlock::new("", "rust");
        assert!(block.is_empty());

        let block = CodeBlock::new("code", "rust");
        assert!(!block.is_empty());
    }

    #[test]
    fn test_code_block_view() {
        let colors = ThemeColors::dark();
        let block = CodeBlock::new("fn main() {}", "rust");
        let _view = block.view(&colors);
    }

    #[test]
    fn test_code_block_renderer_new() {
        let renderer = CodeBlockRenderer::new();
        assert_eq!(renderer.max_lines, 100);
    }

    #[test]
    fn test_code_block_renderer_render() {
        let renderer = CodeBlockRenderer::new().with_max_lines(10);
        let block = CodeBlock::new("test", "rust");
        let _view = renderer.render(&block);
    }

    #[test]
    fn test_code_block_action_variants() {
        let _action = CodeBlockAction::Copy;
        let _action = CodeBlockAction::Insert;
    }
}
