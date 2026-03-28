//! SVG icon handle registry with lazy caching.
//!
//! Provides cached SVG handles for file and folder icons using `LazyLock`
//! for efficient static initialization. Also supports theme-aware icon
//! coloring via `currentColor` replacement.

use std::sync::LazyLock;

use iced::Color;
use iced::widget::svg::Handle;

use super::{FileIcon, FolderIcon};

// ============================================================================
// COLOR CONVERSION UTILITIES
// ============================================================================

/// Convert an `iced::Color` to CSS hex format (#RRGGBB or #RRGGBBAA).
///
/// - RGB only if alpha is 1.0
/// - RGBA format if alpha is not fully opaque
fn color_to_hex(color: Color) -> String {
    let r = (color.r.clamp(0.0, 1.0) * 255.0) as u8;
    let g = (color.g.clamp(0.0, 1.0) * 255.0) as u8;
    let b = (color.b.clamp(0.0, 1.0) * 255.0) as u8;

    if color.a >= 1.0 {
        format!("#{:02X}{:02X}{:02X}", r, g, b)
    } else {
        let a = (color.a.clamp(0.0, 1.0) * 255.0) as u8;
        format!("#{:02X}{:02X}{:02X}{:02X}", r, g, b, a)
    }
}

// ============================================================================
// FILE ICON HANDLES
// ============================================================================

// File icon SVG handles - loaded lazily via LazyLock
static RUST_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/file/rust.svg")
            .as_bytes()
            .to_vec(),
    )
});

static TYPESCRIPT_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/file/typescript.svg")
            .as_bytes()
            .to_vec(),
    )
});

static JAVASCRIPT_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/file/javascript.svg")
            .as_bytes()
            .to_vec(),
    )
});

static REACT_TS_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/file/react_ts.svg")
            .as_bytes()
            .to_vec(),
    )
});

static REACT_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/file/react.svg")
            .as_bytes()
            .to_vec(),
    )
});

static PYTHON_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/file/python.svg")
            .as_bytes()
            .to_vec(),
    )
});

static JSON_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/file/json.svg")
            .as_bytes()
            .to_vec(),
    )
});

static MARKDOWN_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/file/markdown.svg")
            .as_bytes()
            .to_vec(),
    )
});

static HTML_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/file/html.svg")
            .as_bytes()
            .to_vec(),
    )
});

static CSS_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/file/css.svg")
            .as_bytes()
            .to_vec(),
    )
});

static GO_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/file/go.svg")
            .as_bytes()
            .to_vec(),
    )
});

static JAVA_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/file/java.svg")
            .as_bytes()
            .to_vec(),
    )
});

static DOCKER_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/file/docker.svg")
            .as_bytes()
            .to_vec(),
    )
});

static GIT_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/file/git.svg")
            .as_bytes()
            .to_vec(),
    )
});

static IMAGE_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/file/image.svg")
            .as_bytes()
            .to_vec(),
    )
});

static CONFIG_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/file/config.svg")
            .as_bytes()
            .to_vec(),
    )
});

static SETTINGS_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/file/settings.svg")
            .as_bytes()
            .to_vec(),
    )
});

static DOCUMENT_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/file/document.svg")
            .as_bytes()
            .to_vec(),
    )
});

static LOCK_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/file/lock.svg")
            .as_bytes()
            .to_vec(),
    )
});

static TEXT_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/file/text.svg")
            .as_bytes()
            .to_vec(),
    )
});

static SHELL_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/file/shell.svg")
            .as_bytes()
            .to_vec(),
    )
});

// ============================================================================
// FOLDER ICON HANDLES
// ============================================================================

static FOLDER_BASE_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/folder/folder-base.svg")
            .as_bytes()
            .to_vec(),
    )
});

static FOLDER_NODE_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/folder/folder-node.svg")
            .as_bytes()
            .to_vec(),
    )
});

static FOLDER_GIT_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/folder/folder-git.svg")
            .as_bytes()
            .to_vec(),
    )
});

static FOLDER_SRC_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/folder/folder-src.svg")
            .as_bytes()
            .to_vec(),
    )
});

static FOLDER_TEST_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/folder/folder-test.svg")
            .as_bytes()
            .to_vec(),
    )
});

static FOLDER_CONFIG_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/folder/folder-config.svg")
            .as_bytes()
            .to_vec(),
    )
});

static FOLDER_PUBLIC_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/folder/folder-public.svg")
            .as_bytes()
            .to_vec(),
    )
});

static FOLDER_DIST_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/folder/folder-dist.svg")
            .as_bytes()
            .to_vec(),
    )
});

static FOLDER_DOCS_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/folder/folder-docs.svg")
            .as_bytes()
            .to_vec(),
    )
});

static FOLDER_RESOURCE_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/folder/folder-resource.svg")
            .as_bytes()
            .to_vec(),
    )
});

static FOLDER_VIEWS_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/folder/folder-views.svg")
            .as_bytes()
            .to_vec(),
    )
});

static FOLDER_LIB_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/folder/folder-lib.svg")
            .as_bytes()
            .to_vec(),
    )
});

static FOLDER_PRIVATE_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/folder/folder-private.svg")
            .as_bytes()
            .to_vec(),
    )
});

static FOLDER_RUST_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/folder/folder-rust.svg")
            .as_bytes()
            .to_vec(),
    )
});

static FOLDER_PYTHON_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/folder/folder-python.svg")
            .as_bytes()
            .to_vec(),
    )
});

static FOLDER_JAVASCRIPT_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/folder/folder-javascript.svg")
            .as_bytes()
            .to_vec(),
    )
});

static FOLDER_TYPESCRIPT_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/folder/folder-typescript.svg")
            .as_bytes()
            .to_vec(),
    )
});

static FOLDER_DOCKER_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/folder/folder-docker.svg")
            .as_bytes()
            .to_vec(),
    )
});
// UI ICON HANDLES
// ============================================================================

static CHEVRON_RIGHT_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/ui/chevron-right.svg")
            .as_bytes()
            .to_vec(),
    )
});

static CHEVRON_DOWN_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/ui/chevron-down.svg")
            .as_bytes()
            .to_vec(),
    )
});

static CIRCLE_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/ui/circle.svg")
            .as_bytes()
            .to_vec(),
    )
});

static PLUS_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/footer/plus.svg")
            .as_bytes()
            .to_vec(),
    )
});

static REFRESH_HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(
        include_str!("../../../assets/icons/ui/refresh.svg")
            .as_bytes()
            .to_vec(),
    )
});

static CHEVRON_RIGHT_CONTENT: &str = include_str!("../../../assets/icons/ui/chevron-right.svg");
static CHEVRON_DOWN_CONTENT: &str = include_str!("../../../assets/icons/ui/chevron-down.svg");
static CIRCLE_CONTENT: &str = include_str!("../../../assets/icons/ui/circle.svg");
static FOLDER_OUTLINE_CONTENT: &str = include_str!("../../../assets/icons/folder/folder-outline.svg");


// ============================================================================
// ICON REGISTRY
// ============================================================================

/// Registry for cached SVG icon handles.
///
/// Uses `LazyLock` for efficient static initialization. Each icon handle
/// is created once on first access and cached for subsequent use.
///
/// # Example
///
/// ```ignore
/// use cortex_iced::widgets::shared::{IconRegistry, FolderIcon};
///
/// let handle = IconRegistry::get_folder_icon_handle(FolderIcon::Src);
/// let svg = iced::widget::svg(handle.clone());
/// ```
pub struct IconRegistry;

impl IconRegistry {
    /// Get a cached SVG handle for a file icon.
    ///
    /// Returns the default document icon for unknown file types.
    pub fn get_file_icon_handle(icon: FileIcon) -> &'static Handle {
        match icon {
            FileIcon::Folder | FileIcon::FolderOpen => &FOLDER_BASE_HANDLE,
            FileIcon::File => &DOCUMENT_HANDLE,
            FileIcon::Rust => &RUST_HANDLE,
            FileIcon::TypeScript => &TYPESCRIPT_HANDLE,
            FileIcon::JavaScript => &JAVASCRIPT_HANDLE,
            FileIcon::React => &REACT_HANDLE,
            FileIcon::Python => &PYTHON_HANDLE,
            FileIcon::Json => &JSON_HANDLE,
            FileIcon::Markdown => &MARKDOWN_HANDLE,
            FileIcon::Html => &HTML_HANDLE,
            FileIcon::Css => &CSS_HANDLE,
            FileIcon::Go => &GO_HANDLE,
            FileIcon::Java => &JAVA_HANDLE,
            FileIcon::Docker => &DOCKER_HANDLE,
            FileIcon::Yaml => &CONFIG_HANDLE,
            FileIcon::Git => &GIT_HANDLE,
            FileIcon::Image => &IMAGE_HANDLE,
            FileIcon::Config => &CONFIG_HANDLE,
            FileIcon::Document => &DOCUMENT_HANDLE,
            FileIcon::Hidden => &LOCK_HANDLE,
            FileIcon::Shell => &SHELL_HANDLE,
            FileIcon::Toml => &CONFIG_HANDLE,
        }
    }

    /// Get a cached SVG handle for a folder icon.
    ///
    /// Maps each `FolderIcon` variant to its corresponding SVG file.
    pub fn get_folder_icon_handle(icon: FolderIcon) -> &'static Handle {
        match icon {
            FolderIcon::Default | FolderIcon::DefaultOpen | FolderIcon::App => &FOLDER_BASE_HANDLE,
            FolderIcon::NodeModules => &FOLDER_NODE_HANDLE,
            FolderIcon::Git => &FOLDER_GIT_HANDLE,
            FolderIcon::Src => &FOLDER_SRC_HANDLE,
            FolderIcon::Test => &FOLDER_TEST_HANDLE,
            FolderIcon::Config => &FOLDER_CONFIG_HANDLE,
            FolderIcon::Public => &FOLDER_PUBLIC_HANDLE,
            FolderIcon::Dist => &FOLDER_DIST_HANDLE,
            FolderIcon::Docs => &FOLDER_DOCS_HANDLE,
            FolderIcon::Assets => &FOLDER_RESOURCE_HANDLE,
            FolderIcon::Components => &FOLDER_VIEWS_HANDLE,
            FolderIcon::Lib => &FOLDER_LIB_HANDLE,
            FolderIcon::Hidden => &FOLDER_PRIVATE_HANDLE,
            FolderIcon::Rust => &FOLDER_RUST_HANDLE,
            FolderIcon::Python => &FOLDER_PYTHON_HANDLE,
            FolderIcon::JavaScript => &FOLDER_JAVASCRIPT_HANDLE,
            FolderIcon::TypeScript => &FOLDER_TYPESCRIPT_HANDLE,
            FolderIcon::Docker => &FOLDER_DOCKER_HANDLE,
        }
    }

    /// Get a cached SVG handle for a UI icon by name.
    ///
    /// # Supported Names
    ///
    /// - `"chevron-right"` - Right-pointing chevron (collapsed folder)
    /// - `"chevron-down"` - Down-pointing chevron (expanded folder)
    /// - `"circle"` - Empty circle (bullet)
    ///
    /// Returns `None` for unknown icon names.
    pub fn get_ui_icon_handle(name: &str) -> Option<&'static Handle> {
        match name {
            "chevron-right" => Some(&CHEVRON_RIGHT_HANDLE),
            "chevron-down" => Some(&CHEVRON_DOWN_HANDLE),
            "circle" => Some(&CIRCLE_HANDLE),
            _ => None,
        }
    }

    /// Get all available UI icon names.
    pub const fn ui_icon_names() -> &'static [&'static str] {
        &["chevron-right", "chevron-down", "circle"]
    }

    /// Get a cached SVG handle for header action icons.
    ///
    /// # Supported Names
    ///
    /// - `"plus"` - Plus icon for new file/folder actions
    /// - `"refresh"` - Refresh icon for reload actions
    ///
    /// Returns `None` for unknown icon names.
    pub fn get_header_icon_handle(name: &str) -> Option<&'static Handle> {
        match name {
            "plus" => Some(&PLUS_HANDLE),
            "refresh" => Some(&REFRESH_HANDLE),
            _ => None,
        }
    }

    /// Create a theme-aware SVG handle for a UI icon.
    ///
    /// Replaces `currentColor` in the SVG with the provided color,
    /// creating a new handle on each call (not cached).
    ///
    /// Returns `None` for unknown icon names.
    pub fn themed_ui_icon(name: &str, color: Color) -> Option<Handle> {
        let content = match name {
            "chevron-right" => CHEVRON_RIGHT_CONTENT,
            "chevron-down" => CHEVRON_DOWN_CONTENT,
            "circle" => CIRCLE_CONTENT,
            _ => return None,
        };

        let hex = color_to_hex(color);
        let themed = content.replace("currentColor", &hex);
        Some(Handle::from_memory(themed.into_bytes()))
    }
    /// Create a theme-aware, optionally rotated chevron SVG handle.
    ///
    /// Uses the chevron-right icon and rotates it 90° when expanded.
    /// Replaces `currentColor` with the provided color.
    ///
    /// # Arguments
    /// * `color` - The color to apply to the chevron
    /// * `is_expanded` - If true, rotates 90° (pointing down); if false, no rotation (pointing right)
    ///
    /// # Returns
    /// A new SVG handle with color and optional rotation applied.
    pub fn themed_chevron_with_rotation(color: Color, is_expanded: bool) -> Handle {
        let hex = color_to_hex(color);
        let themed = CHEVRON_RIGHT_CONTENT.replace("currentColor", &hex);

        // Apply rotation if expanded (90° around center point 12,12)
        let final_svg = if is_expanded {
            // Add rotation transform to the polyline element
            themed.replace(
                "<polyline points=",
                "<polyline transform=\"rotate(90 12 12)\" points=",
            )
        } else {
            themed
        };

        Handle::from_memory(final_svg.into_bytes())
    }

    /// Create a theme-aware SVG handle for the folder outline icon.
    ///
    /// Replaces `currentColor` in the SVG with the provided color,
    /// creating a new handle on each call (not cached).
    pub fn themed_folder_outline(color: Color) -> Handle {
        let hex = color_to_hex(color);
        let themed = FOLDER_OUTLINE_CONTENT.replace("currentColor", &hex);
        Handle::from_memory(themed.into_bytes())
    }
}

// ============================================================================
// TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folder_icon_handles_exist() {
        // Test that all folder icon handles can be accessed
        for variant in [
            FolderIcon::Default,
            FolderIcon::DefaultOpen,
            FolderIcon::NodeModules,
            FolderIcon::Git,
            FolderIcon::Src,
            FolderIcon::Test,
            FolderIcon::Config,
            FolderIcon::Public,
            FolderIcon::Dist,
            FolderIcon::Docs,
            FolderIcon::Assets,
            FolderIcon::Components,
            FolderIcon::Lib,
            FolderIcon::App,
            FolderIcon::Hidden,
            FolderIcon::Rust,
            FolderIcon::Python,
            FolderIcon::JavaScript,
            FolderIcon::TypeScript,
            FolderIcon::Docker,
        ] {
            let handle = IconRegistry::get_folder_icon_handle(variant);
            // Handle should be valid (LazyLock ensures initialization)
            let _ = handle;
        }
    }

    #[test]
    fn ui_icon_handles_exist() {
        for name in IconRegistry::ui_icon_names() {
            let handle = IconRegistry::get_ui_icon_handle(name);
            assert!(handle.is_some(), "UI icon '{}' should exist", name);
        }
    }

    #[test]
    fn unknown_ui_icon_returns_none() {
        let handle = IconRegistry::get_ui_icon_handle("nonexistent");
        assert!(handle.is_none());
    }

    #[test]
    fn default_folder_icon() {
        let handle = IconRegistry::get_folder_icon_handle(FolderIcon::default());
        let _ = handle;
    }

    #[test]
    fn themed_ui_icon_creates_colored_handle() {
        let red = Color::from_rgb(1.0, 0.0, 0.0);
        let handle = IconRegistry::themed_ui_icon("chevron-right", red);
        assert!(handle.is_some());
    }

    #[test]
    fn themed_ui_icon_unknown_returns_none() {
        let color = Color::BLACK;
        let handle = IconRegistry::themed_ui_icon("nonexistent", color);
        assert!(handle.is_none());
    }

    #[test]
    fn color_to_hex_rgb() {
        let color = Color::from_rgb(128.0 / 255.0, 64.0 / 255.0, 191.0 / 255.0);
        let hex = color_to_hex(color);
        assert_eq!(hex, "#8040BF");
    }

    #[test]
    fn color_to_hex_rgba() {
        let color = Color::from_rgba(1.0, 0.0, 0.0, 128.0 / 255.0);
        let hex = color_to_hex(color);
        assert_eq!(hex, "#FF000080");
    }

    #[test]
    fn color_to_hex_clamps_values() {
        let color = Color::from_rgb(1.0, 0.0, 0.5);
        let hex = color_to_hex(color);
        assert_eq!(hex, "#FF007F");
    }
}
