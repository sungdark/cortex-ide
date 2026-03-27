//! Workspace UI Components
//!
//! This module provides the workspace-related UI components for the Cortex IDE,
//! including file tree, workspace management, tabs, panes, breadcrumbs, and quick open.

pub mod breadcrumbs;
pub mod filetree;
pub mod panes;
pub mod quickopen;
pub mod tabs;
#[allow(clippy::module_inception)]
pub mod workspace;

pub use breadcrumbs::{BreadcrumbSegment, BreadcrumbState};
pub use filetree::{FileTreeNode, FileTreeState};
pub use panes::{PaneLayout, PaneSplit};
pub use quickopen::{QuickOpenItem, QuickOpenState};
pub use tabs::{Tab, TabState};
pub use workspace::{WorkspaceRoot, WorkspaceState};
