use tree_sitter::{Node, Parser, Tree};

/// Supported languages for syntax parsing
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    Rust,
    TypeScript,
    TypeScriptTSX,
    Python,
}

impl Language {
    /// Get file extension for this language
    pub fn extension(&self) -> &'static str {
        match self {
            Language::Rust => "rs",
            Language::TypeScript => "ts",
            Language::TypeScriptTSX => "tsx",
            Language::Python => "py",
        }
    }

    /// Infer language from file extension
    pub fn from_extension(ext: &str) -> Option<Self> {
        match ext {
            "rs" => Some(Language::Rust),
            "ts" => Some(Language::TypeScript),
            "tsx" => Some(Language::TypeScriptTSX),
            "py" => Some(Language::Python),
            _ => None,
        }
    }
}

/// Syntax engine using tree-sitter for incremental parsing
pub struct SyntaxEngine {
    parser: Parser,
    tree: Option<Tree>,
    language: Option<Language>,
}

impl SyntaxEngine {
    /// Create a new syntax engine with no language set
    pub fn new() -> Self {
        let parser = Parser::new();
        Self {
            parser,
            tree: None,
            language: None,
        }
    }

    /// Set the language and configure the parser
    pub fn set_language(&mut self, lang: Language) -> Result<(), tree_sitter::LanguageError> {
        match lang {
            Language::Rust => {
                self.parser
                    .set_language(&tree_sitter_rust::LANGUAGE.into())?;
            }
            Language::TypeScript => {
                self.parser
                    .set_language(&tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into())?;
            }
            Language::TypeScriptTSX => {
                self.parser
                    .set_language(&tree_sitter_typescript::LANGUAGE_TSX.into())?;
            }
            Language::Python => {
                self.parser
                    .set_language(&tree_sitter_python::LANGUAGE.into())?;
            }
        }
        self.language = Some(lang);
        Ok(())
    }

    /// Parse source code and return reference to syntax tree
    pub fn parse(&mut self, source: &str) -> Option<&Tree> {
        self.tree = self.parser.parse(source, None);
        self.tree.as_ref()
    }

    /// Incremental parse after edit, reusing old tree for efficiency
    pub fn parse_with_old(&mut self, source: &str, old_tree: &Tree) -> Option<&Tree> {
        self.tree = self.parser.parse_with(
            &mut |byte, _| {
                if byte < source.len() {
                    &source.as_bytes()[byte..]
                } else {
                    &[]
                }
            },
            Some(old_tree),
        );
        self.tree.as_ref()
    }

    /// Get current syntax tree
    pub fn tree(&self) -> Option<&Tree> {
        self.tree.as_ref()
    }

    /// Get root node of current tree
    pub fn root(&self) -> Option<Node<'_>> {
        self.tree.as_ref().map(|t| t.root_node())
    }

    /// Get currently set language
    pub fn language(&self) -> Option<Language> {
        self.language
    }
}

impl Default for SyntaxEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rust_parse() {
        let mut engine = SyntaxEngine::new();
        engine.set_language(Language::Rust).unwrap();
        let tree = engine.parse("fn main() {}");
        assert!(tree.is_some());

        let root = engine.root().unwrap();
        assert_eq!(root.kind(), "source_file");
    }

    #[test]
    fn test_python_parse() {
        let mut engine = SyntaxEngine::new();
        engine.set_language(Language::Python).unwrap();
        let tree = engine.parse("def hello():\n    print('Hello')");
        assert!(tree.is_some());

        let root = engine.root().unwrap();
        assert_eq!(root.kind(), "module");
    }

    #[test]
    fn test_typescript_parse() {
        let mut engine = SyntaxEngine::new();
        engine.set_language(Language::TypeScript).unwrap();
        let tree = engine.parse("const x: number = 42;");
        assert!(tree.is_some());

        let root = engine.root().unwrap();
        assert_eq!(root.kind(), "program");
    }

    #[test]
    fn test_tsx_parse() {
        let mut engine = SyntaxEngine::new();
        engine.set_language(Language::TypeScriptTSX).unwrap();
        let tree = engine.parse("const elem = <div>Hello</div>;");
        assert!(tree.is_some());

        let root = engine.root().unwrap();
        assert_eq!(root.kind(), "program");
    }

    #[test]
    fn test_language_extension() {
        assert_eq!(Language::Rust.extension(), "rs");
        assert_eq!(Language::TypeScript.extension(), "ts");
        assert_eq!(Language::TypeScriptTSX.extension(), "tsx");
        assert_eq!(Language::Python.extension(), "py");
    }

    #[test]
    fn test_language_from_extension() {
        assert_eq!(Language::from_extension("rs"), Some(Language::Rust));
        assert_eq!(Language::from_extension("ts"), Some(Language::TypeScript));
        assert_eq!(
            Language::from_extension("tsx"),
            Some(Language::TypeScriptTSX)
        );
        assert_eq!(Language::from_extension("py"), Some(Language::Python));
        assert_eq!(Language::from_extension("unknown"), None);
    }

    #[test]
    fn test_incremental_parse() {
        let mut engine = SyntaxEngine::new();
        engine.set_language(Language::Rust).unwrap();

        // Initial parse
        let _ = engine.parse("fn main() {}");
        let old_tree = engine.tree().unwrap().clone();

        // Incremental parse
        let tree = engine.parse_with_old("fn main() { let x = 1; }", &old_tree);
        assert!(tree.is_some());
    }
}
