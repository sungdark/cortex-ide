//! Code block module
//!
//! Provides code block representation for AI chat responses.

use serde::{Deserialize, Serialize};

/// A code block extracted from AI response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeBlock {
    pub language: String,
    pub code: String,
    pub line_count: usize,
    pub is_editable: bool,
    pub filename: Option<String>,
    pub start_line: Option<usize>,
    pub end_line: Option<usize>,
    pub metadata: CodeBlockMetadata,
}

impl Default for CodeBlock {
    fn default() -> Self {
        Self::new()
    }
}

impl CodeBlock {
    pub fn new() -> Self {
        Self {
            language: String::new(),
            code: String::new(),
            line_count: 0,
            is_editable: false,
            filename: None,
            start_line: None,
            end_line: None,
            metadata: CodeBlockMetadata::default(),
        }
    }

    pub fn with_language(mut self, language: impl Into<String>) -> Self {
        self.language = language.into();
        self
    }

    pub fn with_code(mut self, code: impl Into<String>) -> Self {
        let code = code.into();
        self.line_count = code.lines().count();
        self.code = code;
        self
    }

    pub fn editable(mut self, editable: bool) -> Self {
        self.is_editable = editable;
        self
    }

    pub fn with_filename(mut self, filename: impl Into<String>) -> Self {
        self.filename = Some(filename.into());
        self
    }

    pub fn with_line_range(mut self, start: usize, end: usize) -> Self {
        self.start_line = Some(start);
        self.end_line = Some(end);
        self
    }

    pub fn with_metadata(mut self, metadata: CodeBlockMetadata) -> Self {
        self.metadata = metadata;
        self
    }

    pub fn is_empty(&self) -> bool {
        self.code.is_empty()
    }

    pub fn is_multi_line(&self) -> bool {
        self.line_count > 1
    }

    pub fn has_language(&self) -> bool {
        !self.language.is_empty()
    }

    pub fn has_filename(&self) -> bool {
        self.filename.is_some()
    }

    pub fn lines(&self) -> std::str::Lines<'_> {
        self.code.lines()
    }

    pub fn first_line(&self) -> Option<&str> {
        self.code.lines().next()
    }

    pub fn last_line(&self) -> Option<&str> {
        self.code.lines().next_back()
    }

    pub fn len(&self) -> usize {
        self.code.len()
    }

    pub fn char_count(&self) -> usize {
        self.code.chars().count()
    }

    pub fn update_code(&mut self, code: impl Into<String>) {
        let new_code = code.into();
        self.line_count = new_code.lines().count();
        self.code = new_code;
    }

    pub fn set_language(&mut self, language: impl Into<String>) {
        self.language = language.into();
    }

    pub fn set_editable(&mut self, editable: bool) {
        self.is_editable = editable;
    }

    pub fn set_filename(&mut self, filename: Option<String>) {
        self.filename = filename;
    }

    pub fn to_markdown(&self) -> String {
        format!("```{}\n{}\n```", self.language, self.code)
    }
}

/// Additional metadata for code blocks
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CodeBlockMetadata {
    pub is_complete: bool,
    pub is_truncated: bool,
    pub has_syntax_error: bool,
    pub syntax_error_message: Option<String>,
    pub indent_size: usize,
    pub uses_tabs: bool,
    pub detected_framework: Option<String>,
    pub imports: Vec<String>,
    pub exports: Vec<String>,
}

impl CodeBlockMetadata {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn complete(mut self) -> Self {
        self.is_complete = true;
        self
    }

    pub fn truncated(mut self) -> Self {
        self.is_truncated = true;
        self
    }

    pub fn with_syntax_error(mut self, message: impl Into<String>) -> Self {
        self.has_syntax_error = true;
        self.syntax_error_message = Some(message.into());
        self
    }

    pub fn with_indent(mut self, size: usize, uses_tabs: bool) -> Self {
        self.indent_size = size;
        self.uses_tabs = uses_tabs;
        self
    }

    pub fn with_framework(mut self, framework: impl Into<String>) -> Self {
        self.detected_framework = Some(framework.into());
        self
    }

    pub fn add_import(mut self, import: impl Into<String>) -> Self {
        self.imports.push(import.into());
        self
    }

    pub fn add_export(mut self, export: impl Into<String>) -> Self {
        self.exports.push(export.into());
        self
    }
}

/// Parser for extracting code blocks from text
pub struct CodeBlockParser;

impl CodeBlockParser {
    /// Extracts all code blocks from markdown text
    pub fn parse(text: &str) -> Vec<CodeBlock> {
        let mut blocks = Vec::new();
        let mut in_code_block = false;
        let mut current_language = String::new();
        let mut current_code = String::new();

        for line in text.lines() {
            if line.starts_with("```") {
                if in_code_block {
                    blocks.push(
                        CodeBlock::new()
                            .with_language(current_language.clone())
                            .with_code(current_code.clone())
                            .editable(true),
                    );
                    current_language.clear();
                    current_code.clear();
                    in_code_block = false;
                } else {
                    current_language = line.trim_start_matches('`').trim().to_string();
                    in_code_block = true;
                }
            } else if in_code_block {
                if !current_code.is_empty() {
                    current_code.push('\n');
                }
                current_code.push_str(line);
            }
        }

        blocks
    }

    /// Parses a single code block at a specific location
    pub fn parse_single(text: &str, start_pos: usize) -> Option<CodeBlock> {
        let text = &text[start_pos..];
        if !text.starts_with("```") {
            return None;
        }

        let end_header = text.find('\n')?;
        let language = text[3..end_header].trim().to_string();

        let code_start = end_header + 1;
        let code_end = text[code_start..]
            .find("\n```")
            .map(|i| code_start + i)
            .unwrap_or(text.len());

        let code = text[code_start..code_end].to_string();

        Some(
            CodeBlock::new()
                .with_language(language)
                .with_code(code)
                .editable(true),
        )
    }

    /// Renders code blocks back to markdown
    pub fn render(blocks: &[CodeBlock]) -> String {
        blocks
            .iter()
            .map(|b| b.to_markdown())
            .collect::<Vec<_>>()
            .join("\n\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_code_block_creation() {
        let block = CodeBlock::new()
            .with_language("rust")
            .with_code("fn main() {}");

        assert_eq!(block.language, "rust");
        assert_eq!(block.code, "fn main() {}");
        assert_eq!(block.line_count, 1);
    }

    #[test]
    fn test_code_block_multiline() {
        let code = "fn main() {\n    println!(\"Hello\");\n}";
        let block = CodeBlock::new().with_code(code);

        assert!(block.is_multi_line());
        assert_eq!(block.line_count, 3);
    }

    #[test]
    fn test_code_block_checks() {
        let block = CodeBlock::new().with_language("rust").with_code("code");
        assert!(block.has_language());
        assert!(!block.is_empty());

        let empty = CodeBlock::new();
        assert!(!empty.has_language());
        assert!(empty.is_empty());
    }

    #[test]
    fn test_code_block_filename() {
        let block = CodeBlock::new()
            .with_filename("src/main.rs")
            .with_line_range(1, 10);

        assert!(block.has_filename());
        assert_eq!(block.filename, Some("src/main.rs".to_string()));
        assert_eq!(block.start_line, Some(1));
        assert_eq!(block.end_line, Some(10));
    }

    #[test]
    fn test_code_block_update() {
        let mut block = CodeBlock::new().with_code("line1");
        block.update_code("line1\nline2\nline3");

        assert_eq!(block.line_count, 3);
    }

    #[test]
    fn test_code_block_to_markdown() {
        let block = CodeBlock::new()
            .with_language("rust")
            .with_code("fn main() {}");

        let md = block.to_markdown();
        assert!(md.starts_with("```rust\n"));
        assert!(md.ends_with("```"));
    }

    #[test]
    fn test_code_block_metadata() {
        let meta = CodeBlockMetadata::new()
            .complete()
            .with_indent(4, false)
            .with_framework("React");

        assert!(meta.is_complete);
        assert_eq!(meta.indent_size, 4);
        assert!(!meta.uses_tabs);
        assert_eq!(meta.detected_framework, Some("React".to_string()));
    }

    #[test]
    fn test_code_block_metadata_syntax_error() {
        let meta = CodeBlockMetadata::new().with_syntax_error("Unexpected token");

        assert!(meta.has_syntax_error);
        assert_eq!(
            meta.syntax_error_message,
            Some("Unexpected token".to_string())
        );
    }

    #[test]
    fn test_code_block_metadata_imports_exports() {
        let meta = CodeBlockMetadata::new()
            .add_import("react")
            .add_import("useState")
            .add_export("MyComponent");

        assert_eq!(meta.imports.len(), 2);
        assert_eq!(meta.exports.len(), 1);
    }

    #[test]
    fn test_parser_parse() {
        let text = "Here's some code:\n\n```rust\nfn main() {}\n```\n\nAnd more text.";
        let blocks = CodeBlockParser::parse(text);

        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].language, "rust");
        assert_eq!(blocks[0].code, "fn main() {}");
    }

    #[test]
    fn test_parser_parse_multiple() {
        let text = "```rust\ncode1\n```\nText between\n```python\ncode2\n```";
        let blocks = CodeBlockParser::parse(text);

        assert_eq!(blocks.len(), 2);
        assert_eq!(blocks[0].language, "rust");
        assert_eq!(blocks[1].language, "python");
    }

    #[test]
    fn test_parser_parse_empty_language() {
        let text = "```\ncode without language\n```";
        let blocks = CodeBlockParser::parse(text);

        assert_eq!(blocks.len(), 1);
        assert!(blocks[0].language.is_empty());
    }

    #[test]
    fn test_parser_render() {
        let blocks = vec![
            CodeBlock::new()
                .with_language("rust")
                .with_code("fn main() {}"),
            CodeBlock::new()
                .with_language("python")
                .with_code("print('hi')"),
        ];

        let rendered = CodeBlockParser::render(&blocks);
        assert!(rendered.contains("```rust"));
        assert!(rendered.contains("```python"));
    }

    #[test]
    fn test_code_block_lines() {
        let block = CodeBlock::new().with_code("line1\nline2\nline3");

        let lines: Vec<_> = block.lines().collect();
        assert_eq!(lines.len(), 3);
        assert_eq!(block.first_line(), Some("line1"));
        assert_eq!(block.last_line(), Some("line3"));
    }
}
