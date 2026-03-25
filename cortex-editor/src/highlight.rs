use std::collections::HashMap;

/// Syntax token types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TokenType {
    Keyword,
    String,
    Number,
    Comment,
    Function,
    Variable,
    Type,
    Operator,
    Punctuation,
}

/// RGB color
#[derive(Debug, Clone, Copy)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }
}

/// Theme for syntax highlighting
pub struct HighlightTheme {
    colors: HashMap<TokenType, Color>,
}

impl HighlightTheme {
    pub fn dark() -> Self {
        let mut colors = HashMap::new();
        colors.insert(TokenType::Keyword, Color::new(255, 121, 198));   // Pink
        colors.insert(TokenType::String, Color::new(230, 219, 116));    // Yellow
        colors.insert(TokenType::Number, Color::new(174, 129, 255));   // Purple
        colors.insert(TokenType::Comment, Color::new(117, 113, 94));   // Gray
        colors.insert(TokenType::Function, Color::new(102, 217, 239));  // Cyan
        colors.insert(TokenType::Variable, Color::new(248, 248, 242));  // White
        colors.insert(TokenType::Type, Color::new(230, 219, 116));      // Yellow
        colors.insert(TokenType::Operator, Color::new(249, 38, 114));   // Red
        colors.insert(TokenType::Punctuation, Color::new(248, 248, 242)); // White
        Self { colors }
    }

    pub fn light() -> Self {
        let mut colors = HashMap::new();
        colors.insert(TokenType::Keyword, Color::new(150, 0, 150));     // Purple
        colors.insert(TokenType::String, Color::new(163, 21, 21));      // Red
        colors.insert(TokenType::Number, Color::new(9, 134, 88));       // Green
        colors.insert(TokenType::Comment, Color::new(106, 115, 125));   // Gray
        colors.insert(TokenType::Function, Color::new(0, 0, 255));      // Blue
        colors.insert(TokenType::Variable, Color::new(0, 0, 0));        // Black
        colors.insert(TokenType::Type, Color::new(43, 145, 175));       // Teal
        colors.insert(TokenType::Operator, Color::new(0, 0, 0));        // Black
        colors.insert(TokenType::Punctuation, Color::new(0, 0, 0));     // Black
        Self { colors }
    }

    pub fn get(&self, token_type: TokenType) -> Option<&Color> {
        self.colors.get(&token_type)
    }
}

/// Map tree-sitter node types to our token types
pub fn classify_node(node_type: &str) -> Option<TokenType> {
    match node_type {
        "fn" | "let" | "mut" | "if" | "else" | "for" | "while" | "match" | "return" | "pub" | "struct" | "enum" | "impl" | "use" | "mod" | "const" | "type" => Some(TokenType::Keyword),
        "string_literal" | "raw_string_literal" => Some(TokenType::String),
        "integer_literal" | "float_literal" => Some(TokenType::Number),
        "line_comment" | "block_comment" => Some(TokenType::Comment),
        "function_item" | "identifier" => Some(TokenType::Function),
        "type_identifier" => Some(TokenType::Type),
        _ => None,
    }
}

impl Default for HighlightTheme {
    fn default() -> Self {
        Self::dark()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_theme_colors() {
        let theme = HighlightTheme::dark();
        assert!(theme.get(TokenType::Keyword).is_some());
    }

    #[test]
    fn test_classify() {
        assert_eq!(classify_node("fn"), Some(TokenType::Keyword));
        assert_eq!(classify_node("string_literal"), Some(TokenType::String));
    }
}
