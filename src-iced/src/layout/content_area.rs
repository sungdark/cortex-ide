//! Content area layout for the IDE main panel.
//!
//! Provides the main content section between header and footer.
//! Contains file explorer (left) and editor area (right).
//!
//! Source: Figma node `445:12719` (Frame 2147230991)

use crate::message::AppMessage;
use crate::theme::tokens::{CONTENT_HEIGHT, SPACE_12};
use iced::widget::{container, row, Container};
use iced::{Element, Length};

/// Content area layout matching Figma spec (445:12719).
///
/// Layout properties:
/// - Layout Mode: row
/// - Height: 831px (fixed)
/// - Gap: 12px
/// - Padding: 0px 12px (horizontal)
///
/// Sections:
/// - Left: File explorer (auto-width)
/// - Right: Editor area (fill remaining)
pub struct ContentArea {
    height: f32,
    gap: f32,
    horizontal_padding: f32,
}

impl Default for ContentArea {
    fn default() -> Self {
        Self::new()
    }
}

impl ContentArea {
    /// Creates a new ContentArea with Figma-specified dimensions.
    pub fn new() -> Self {
        Self {
            height: CONTENT_HEIGHT as f32,
            gap: SPACE_12,
            horizontal_padding: SPACE_12,
        }
    }

    /// Returns the exact height from Figma (831px).
    pub const fn height() -> f32 {
        CONTENT_HEIGHT
    }

    /// Returns the gap from Figma (12px).
    pub const fn gap() -> f32 {
        SPACE_12
    }

    /// Returns the horizontal padding from Figma (12px).
    pub const fn horizontal_padding() -> f32 {
        SPACE_12
    }

    /// Renders the ContentArea with file explorer and editor sections.
    pub fn view(&self) -> Element<'_, AppMessage> {
        let file_explorer = self.view_file_explorer();
        let editor_area = self.view_editor_area();

        let content_row = row![file_explorer, editor_area]
            .spacing(self.gap as f32)
            .width(Length::Fill)
            .height(Length::Fill);

        container(content_row)
            .width(Length::Fill)
            .height(Length::Fixed(self.height))
            .padding(
                iced::Padding::new(0.0)
                    .right(self.horizontal_padding as f32)
                    .left(self.horizontal_padding as f32),
            )
            .into()
    }

    /// Left section: File explorer placeholder.
    ///
    /// Per Figma spec (5:10610):
    /// - Layout Mode: column
    /// - Align Items: center
    /// - Gap: 10px
    /// - Padding: 0px 0px 0px 12px (left padding handled by parent)
    /// - Height: 831px (fixed)
    /// - Width: hug (auto-width)
    fn view_file_explorer(&self) -> Container<'_, AppMessage> {
        // Placeholder for file explorer (Task 3.1)
        // Currently returns empty container with correct dimensions
        container(iced::widget::text(""))
            .width(Length::Shrink)
            .height(Length::Fill)
    }

    /// Right section: Editor area placeholder.
    ///
    /// Per Figma spec (5:12349):
    /// - Layout Mode: column
    /// - Gap: 12px
    /// - Padding: 0px 12px (horizontal)
    /// - Width: 1491px (fixed in Figma, but we use Fill)
    /// - Height: hug (fills parent)
    fn view_editor_area(&self) -> Container<'_, AppMessage> {
        // Placeholder for editor area (Task 3.2)
        // Currently returns empty container that fills remaining space
        container(iced::widget::text(""))
            .width(Length::Fill)
            .height(Length::Fill)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Test that ContentArea height matches Figma spec (831px)
    #[test]
    fn content_area_height_matches_figma() {
        assert_eq!(
            ContentArea::height(),
            831.0,
            "ContentArea height must be 831px per Figma spec"
        );
    }

    /// Test that ContentArea gap matches Figma spec (12px)
    #[test]
    fn content_area_gap_matches_figma() {
        assert_eq!(
            ContentArea::gap(),
            12.0,
            "ContentArea gap must be 12px per Figma spec"
        );
    }

    /// Test that horizontal padding matches Figma spec (12px)
    #[test]
    fn content_area_horizontal_padding_matches_figma() {
        assert_eq!(
            ContentArea::horizontal_padding(),
            12.0,
            "ContentArea horizontal padding must be 12px per Figma spec"
        );
    }

    /// Test default ContentArea instance uses correct values
    #[test]
    fn content_area_default_dimensions() {
        let area = ContentArea::new();
        assert_eq!(area.height, 831.0, "Default height must be 831px");
        assert_eq!(area.gap, 12.0, "Default gap must be 12px");
        assert_eq!(
            area.horizontal_padding, 12.0,
            "Default horizontal padding must be 12px"
        );
    }

    /// Test that ContentArea height equals CONTENT_HEIGHT token
    #[test]
    fn content_area_uses_content_height_token() {
        assert_eq!(
            ContentArea::height(),
            CONTENT_HEIGHT,
            "ContentArea height must use CONTENT_HEIGHT token"
        );
    }

    /// Test that ContentArea gap equals SPACE_12 token
    #[test]
    fn content_area_uses_space_12_token() {
        assert_eq!(
            ContentArea::gap(),
            SPACE_12,
            "ContentArea gap must use SPACE_12 token"
        );
    }
}
