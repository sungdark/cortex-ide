//! File icon enumeration and matching logic
//!
//! Provides file type detection based on filename/extension with support for:
//! - Special filenames (Dockerfile, Makefile, etc.)
//! - Hidden files (dotfiles)
//! - Extension-based detection
//! - React-specific handling (.tsx/.jsx → React, not TypeScript/JavaScript)

use std::path::Path;

/// Icon types for files based on extension/filename.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FileIcon {
    /// Directory/folder
    Folder,
    /// Open directory/folder
    FolderOpen,
    /// Generic file (default)
    File,
    /// Rust source file (.rs)
    Rust,
    /// TypeScript file (.ts, NOT .tsx which is React)
    TypeScript,
    /// JavaScript file (.js, NOT .jsx which is React)
    JavaScript,
    /// React component (.tsx, .jsx)
    React,
    /// Python source file (.py)
    Python,
    /// JSON data file (.json)
    Json,
    /// Markdown document (.md, .markdown)
    Markdown,
    /// HTML file (.html, .htm)
    Html,
    /// CSS stylesheet (.css, .scss, .sass, .less)
    Css,
    /// Go source file (.go)
    Go,
    /// Java source file (.java)
    Java,
    /// Docker-related (Dockerfile, .dockerignore)
    Docker,
    /// YAML config (.yaml, .yml)
    Yaml,
    /// Git-related (.gitignore, .gitattributes)
    Git,
    /// Image files (.png, .jpg, .gif, .svg, etc.)
    Image,
    /// Configuration file (Makefile, .editorconfig, etc.)
    Config,
    /// Document file (.txt, .pdf, .doc, etc.)
    Document,
    /// Hidden file (dotfile)
    Hidden,
    /// Shell script (.sh, .bash, .zsh)
    Shell,
    /// TOML config (.toml)
    Toml,
}

impl FileIcon {
    /// Determine icon type from filename.
    ///
    /// Priority order:
    /// 1. Exact filename match (Dockerfile, Makefile)
    /// 2. Hidden files (starting with `.`)
    /// 3. Extension match (React takes priority for .tsx/.jsx)
    /// 4. Default to `File`
    ///
    /// # Examples
    /// ```
    /// use cortex_iced::widgets::shared::FileIcon;
    /// assert_eq!(FileIcon::from_filename("main.rs"), FileIcon::Rust);
    /// assert_eq!(FileIcon::from_filename("App.tsx"), FileIcon::React);
    /// assert_eq!(FileIcon::from_filename("component.jsx"), FileIcon::React);
    /// assert_eq!(FileIcon::from_filename("package.json"), FileIcon::Json);
    /// assert_eq!(FileIcon::from_filename(".gitignore"), FileIcon::Hidden);
    /// assert_eq!(FileIcon::from_filename("unknown.xyz"), FileIcon::File);
    /// ```
    pub fn from_filename(filename: &str) -> Self {
        let filename_lower = filename.to_lowercase();
        let basename = Path::new(filename)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(filename);

        // 1. Exact filename matches (case-insensitive)
        match filename_lower.as_str() {
            "dockerfile" => return FileIcon::Docker,
            "docker-compose.yml" | "docker-compose.yaml" => return FileIcon::Docker,
            "makefile" => return FileIcon::Config,
            "license" | "license.md" | "license.txt" => return FileIcon::Document,
            "readme" | "readme.md" | "readme.txt" => return FileIcon::Markdown,
            "cargo.toml" => return FileIcon::Toml,
            "cargo.lock" => return FileIcon::Toml,
            _ => {}
        }

        // 2. Hidden files (dotfiles)
        if basename.starts_with('.') {
            let dotfile_lower = basename.to_lowercase();
            // Docker ignore
            if dotfile_lower == ".dockerignore" {
                return FileIcon::Docker;
            }
            // Editor config
            if dotfile_lower == ".editorconfig" {
                return FileIcon::Config;
            }
            // Environment files
            if dotfile_lower.starts_with(".env") {
                return FileIcon::Config;
            }
            // All other dotfiles (including .gitignore, .gitattributes)
            return FileIcon::Hidden;
        }

        // 3. Extension-based matching
        // Extract extension(s)
        let ext = Path::new(filename)
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_lowercase());

        match ext.as_deref() {
            // React components (must be before TypeScript/JavaScript)
            Some("tsx") | Some("jsx") => FileIcon::React,

            // Programming languages
            Some("rs") => FileIcon::Rust,
            Some("ts") => FileIcon::TypeScript,
            Some("js") | Some("mjs") | Some("cjs") => FileIcon::JavaScript,
            Some("py") | Some("pyw") => FileIcon::Python,
            Some("go") => FileIcon::Go,
            Some("java") => FileIcon::Java,

            // Config/data formats
            Some("json") => FileIcon::Json,
            Some("toml") => FileIcon::Toml,
            Some("yaml") | Some("yml") => FileIcon::Yaml,

            // Markup/styles
            Some("md") | Some("markdown") => FileIcon::Markdown,
            Some("html") | Some("htm") => FileIcon::Html,
            Some("css") | Some("scss") | Some("sass") | Some("less") => FileIcon::Css,

            // Shell scripts
            Some("sh") | Some("bash") | Some("zsh") | Some("fish") => FileIcon::Shell,

            // Images
            Some("png") | Some("jpg") | Some("jpeg") | Some("gif") | Some("svg") | Some("webp")
            | Some("ico") | Some("bmp") => FileIcon::Image,

            // Documents
            Some("txt") | Some("pdf") | Some("doc") | Some("docx") | Some("rtf") | Some("odt") => {
                FileIcon::Document
            }

            // Config files
            Some("ini") | Some("cfg") | Some("conf") | Some("config") => FileIcon::Config,

            // Git hooks
            Some("sample") if filename_lower.contains("git") => FileIcon::Git,

            // Default
            _ => FileIcon::File,
        }
    }
}

impl FileIcon {
    /// Returns a display string (emoji/text) for the icon.
    pub fn display(&self) -> &'static str {
        match self {
            FileIcon::Folder => "📁",
            FileIcon::FolderOpen => "📂",
            FileIcon::File => "📄",
            FileIcon::Rust => "🦀",
            FileIcon::TypeScript => "TS",
            FileIcon::JavaScript => "JS",
            FileIcon::React => "⚛",
            FileIcon::Python => "🐍",
            FileIcon::Json => "{ }",
            FileIcon::Markdown => "📝",
            FileIcon::Html => "🌐",
            FileIcon::Css => "🎨",
            FileIcon::Go => "🔵",
            FileIcon::Java => "☕",
            FileIcon::Docker => "🐳",
            FileIcon::Yaml => "⚙",
            FileIcon::Git => "📦",
            FileIcon::Image => "🖼",
            FileIcon::Config => "⚙",
            FileIcon::Document => "📄",
            FileIcon::Hidden => "🔒",
            FileIcon::Shell => "💻",
            FileIcon::Toml => "📄",
        }
    }
}

impl Default for FileIcon {
    fn default() -> Self {
        FileIcon::File
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rust_files() {
        assert_eq!(FileIcon::from_filename("main.rs"), FileIcon::Rust);
        assert_eq!(FileIcon::from_filename("lib.rs"), FileIcon::Rust);
        assert_eq!(FileIcon::from_filename("MOD.RS"), FileIcon::Rust);
    }

    #[test]
    fn test_react_priority() {
        // React takes priority over TypeScript/JavaScript
        assert_eq!(FileIcon::from_filename("component.tsx"), FileIcon::React);
        assert_eq!(FileIcon::from_filename("App.jsx"), FileIcon::React);
        // But .ts and .js are not React
        assert_eq!(FileIcon::from_filename("utils.ts"), FileIcon::TypeScript);
        assert_eq!(FileIcon::from_filename("index.js"), FileIcon::JavaScript);
    }

    #[test]
    fn test_json_files() {
        assert_eq!(FileIcon::from_filename("package.json"), FileIcon::Json);
        assert_eq!(FileIcon::from_filename("tsconfig.json"), FileIcon::Json);
    }

    #[test]
    fn test_hidden_files() {
        assert_eq!(FileIcon::from_filename(".gitignore"), FileIcon::Hidden);
        assert_eq!(FileIcon::from_filename(".gitattributes"), FileIcon::Hidden);
        assert_eq!(FileIcon::from_filename(".dockerignore"), FileIcon::Docker);
        assert_eq!(FileIcon::from_filename(".editorconfig"), FileIcon::Config);
        assert_eq!(FileIcon::from_filename(".env"), FileIcon::Config);
        assert_eq!(FileIcon::from_filename(".env.local"), FileIcon::Config);
        assert_eq!(FileIcon::from_filename(".hidden"), FileIcon::Hidden);
        assert_eq!(FileIcon::from_filename(".bashrc"), FileIcon::Hidden);
    }

    #[test]
    fn test_special_filenames() {
        assert_eq!(FileIcon::from_filename("Dockerfile"), FileIcon::Docker);
        assert_eq!(FileIcon::from_filename("dockerfile"), FileIcon::Docker);
        assert_eq!(FileIcon::from_filename("Makefile"), FileIcon::Config);
        assert_eq!(FileIcon::from_filename("makefile"), FileIcon::Config);
        assert_eq!(
            FileIcon::from_filename("docker-compose.yml"),
            FileIcon::Docker
        );
    }

    #[test]
    fn test_unknown_files() {
        assert_eq!(FileIcon::from_filename("unknown.xyz"), FileIcon::File);
        assert_eq!(FileIcon::from_filename("README"), FileIcon::Markdown);
    }

    #[test]
    fn test_python_files() {
        assert_eq!(FileIcon::from_filename("script.py"), FileIcon::Python);
        assert_eq!(FileIcon::from_filename("gui.pyw"), FileIcon::Python);
    }

    #[test]
    fn test_config_files() {
        assert_eq!(FileIcon::from_filename("Cargo.toml"), FileIcon::Toml);
        assert_eq!(FileIcon::from_filename("Cargo.lock"), FileIcon::Toml);
        assert_eq!(FileIcon::from_filename("config.yaml"), FileIcon::Yaml);
        assert_eq!(FileIcon::from_filename("settings.yml"), FileIcon::Yaml);
    }

    #[test]
    fn test_shell_scripts() {
        assert_eq!(FileIcon::from_filename("script.sh"), FileIcon::Shell);
        assert_eq!(FileIcon::from_filename("run.bash"), FileIcon::Shell);
        assert_eq!(FileIcon::from_filename("setup.zsh"), FileIcon::Shell);
    }

    #[test]
    fn test_image_files() {
        assert_eq!(FileIcon::from_filename("logo.png"), FileIcon::Image);
        assert_eq!(FileIcon::from_filename("photo.jpg"), FileIcon::Image);
        assert_eq!(FileIcon::from_filename("icon.svg"), FileIcon::Image);
    }

    #[test]
    fn test_markup_files() {
        assert_eq!(FileIcon::from_filename("index.html"), FileIcon::Html);
        assert_eq!(FileIcon::from_filename("style.css"), FileIcon::Css);
        assert_eq!(FileIcon::from_filename("styles.scss"), FileIcon::Css);
        assert_eq!(FileIcon::from_filename("README.md"), FileIcon::Markdown);
    }
}
