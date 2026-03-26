//! Git Full Panel - Complete Git interface with all views
//!
//! Design specifications from Figma (node 166:2186):
//! - Panel variants: Git (main), Difference, Dropdown, History, Dots menu
//! - Dimensions: 1543x944px (Git), 1543x920px (Difference), 1543x925px (History)
//! - Background: #141415 (BG_PRIMARY)
//! - Border: 1px #2E2F31 (BORDER_DEFAULT)
//! - Corner radius: 24px (RADIUS_24)
//!
//! Components:
//! - GitPanel: Main panel with staged/unstaged files, commit area
//! - DiffViewer: Side-by-side diff viewer with syntax highlighting
//! - HistoryTimeline: Git commit history visualization

mod diff_viewer;
mod history;
mod panel;

pub use diff_viewer::{
    DiffFile, DiffHunk, DiffLine, DiffLineType, DiffMessage, DiffState, DiffViewer,
};
pub use history::{
    CommitAuthor, CommitInfo, HistoryMessage, HistoryState, HistoryTimeline, HistoryViewMode,
};
pub use panel::{
    BranchSelector, GitFullPanel, GitPanelMessage, GitPanelView, GitStatusState, GitToolbar,
};

// Re-export status types from parent git module for compatibility
pub use crate::widgets::git::{CommitState, GitFile, GitFileStatus};
