//! Folder icon enumeration and matching logic

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FolderIcon {
    Default,
    DefaultOpen,
    NodeModules,
    Git,
    Src,
    Test,
    Config,
    Public,
    Dist,
    Docs,
    Assets,
    Components,
    Lib,
    App,
    Hidden,
    Rust,
    Python,
    JavaScript,
    TypeScript,
    Docker,
}

impl FolderIcon {
    pub fn from_foldername(name: &str) -> Self {
        let lower = name.to_lowercase();

        if name.starts_with('.') && lower != ".git" {
            return FolderIcon::Hidden;
        }

        match lower.as_str() {
            "node_modules" => FolderIcon::NodeModules,
            ".git" => FolderIcon::Git,
            "src" | "source" | "sources" => FolderIcon::Src,
            "test" | "tests" | "__tests__" | "spec" | "specs" | "__spec__" => FolderIcon::Test,
            "config" | "configs" | "configuration" | ".config" => FolderIcon::Config,
            "public" | "www" | "web" => FolderIcon::Public,
            "dist" | "build" | "out" | "output" | ".output" | ".next" | ".nuxt" => FolderIcon::Dist,
            "docs" | "doc" | "documentation" => FolderIcon::Docs,
            "assets" | "resources" | "static" => FolderIcon::Assets,
            "components" | "views" | "pages" => FolderIcon::Components,
            "lib" | "library" | "libraries" => FolderIcon::Lib,
            "app" | "apps" => FolderIcon::App,
            "rust" => FolderIcon::Rust,
            "python" => FolderIcon::Python,
            "javascript" | "js" => FolderIcon::JavaScript,
            "typescript" | "ts" => FolderIcon::TypeScript,
            "docker" | ".docker" => FolderIcon::Docker,
            _ => FolderIcon::Default,
        }
    }
}

impl Default for FolderIcon {
    fn default() -> Self {
        FolderIcon::Default
    }
}
