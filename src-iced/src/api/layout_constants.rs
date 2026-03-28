//! Layout constants for component screenshot cropping

/// Activity bar width (left sidebar toggle icons)
pub const ACTIVITY_BAR_WIDTH: u32 = 40;

/// Gap between activity bar and sidebar
pub const SIDEBAR_GAP: u32 = 8;

/// Sidebar X position (activity_bar + gap = 48)
pub const SIDEBAR_X: u32 = ACTIVITY_BAR_WIDTH + SIDEBAR_GAP;

/// FileTree header section height
pub const FILETREE_HEADER_HEIGHT: u32 = 48;

/// Padding inside FileTree before items
pub const FILETREE_PADDING: u32 = 4;

/// Single item height (from Figma)
pub const ITEM_HEIGHT: u32 = 20;

/// Single item width (from Figma: 288px)
pub const ITEM_WIDTH: u32 = 288;

/// Calculate bounds (x, y, width, height) for a filetree item at given index
pub fn filetree_item_bounds(index: usize) -> (u32, u32, u32, u32) {
    let x = SIDEBAR_X;
    let y = FILETREE_HEADER_HEIGHT + FILETREE_PADDING + (index as u32 * ITEM_HEIGHT);
    (x, y, ITEM_WIDTH, ITEM_HEIGHT)
}
