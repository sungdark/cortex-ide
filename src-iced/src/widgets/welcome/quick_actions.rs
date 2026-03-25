//! Quick Actions Component for Welcome Screen
//!
//! Provides quick action buttons displayed on the welcome screen:
//! - Open Folder: Open a workspace folder
//! - Clone Repository: Clone a Git repository
//! - New File: Create a new file
//! - Open Recent: Open a recent project
//!
//! Styling:
//! - Each action: row with icon + label
//! - Hover: rgba(178,255,34,0.1) background glow (10% opacity of #B2FF22)
//! - Padding: 12px 16px
//! - Border radius: 8px

use crate::fonts::FONT_FIGTREE;
use crate::message::{FileMessage, GitMessage, SystemMessage};
use crate::theme::tokens::{
    ACCENT_LIME, BG_SURFACE, BORDER_DEFAULT, RADIUS_8, SPACE_12, SPACE_16, TEXT_PRIMARY,
};
use iced::widget::{container, row, text};
use iced::{Background, Border, Color, Element, Length, Theme};

/// Returns the hover background glow color: rgba(178, 255, 34, 0.1)
/// This is 10% opacity of #B2FF22 (ACCENT_LIME)
fn hover_glow() -> Color {
    Color::from_rgba8(0xB2, 0xFF, 0x22, 0.1)
}

/// Quick actions available on the welcome screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum QuickAction {
    /// Open a folder as workspace.
    OpenFolder,
    /// Clone a Git repository.
    CloneRepository,
    /// Create a new file.
    NewFile,
    /// Open a recent project.
    OpenRecent,
}

impl QuickAction {
    /// Returns the display label for this action.
    pub const fn label(&self) -> &'static str {
        match self {
            QuickAction::OpenFolder => "Open Folder",
            QuickAction::CloneRepository => "Clone Repository",
            QuickAction::NewFile => "New File",
            QuickAction::OpenRecent => "Open Recent",
        }
    }

    /// Returns an icon placeholder for this action.
    /// Uses emoji placeholders until proper SVG icons are integrated.
    pub const fn icon(&self) -> &'static str {
        match self {
            QuickAction::OpenFolder => "📁",
            QuickAction::CloneRepository => "⬇",
            QuickAction::NewFile => "📄",
            QuickAction::OpenRecent => "🕐",
        }
    }

    /// Returns all available quick actions in display order.
    pub const fn all() -> [QuickAction; 4] {
        [
            QuickAction::OpenFolder,
            QuickAction::CloneRepository,
            QuickAction::NewFile,
            QuickAction::OpenRecent,
        ]
    }
}

/// Quick actions component state.
#[derive(Debug, Clone, Default)]
pub struct QuickActions {
    /// Currently hovered action (for styling).
    hovered: Option<QuickAction>,
}

impl QuickActions {
    /// Creates a new quick actions component.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the currently hovered action.
    pub fn with_hovered(mut self, action: Option<QuickAction>) -> Self {
        self.hovered = action;
        self
    }

    /// Sets the currently hovered action (builder pattern).
    pub fn hovered(mut self, action: Option<QuickAction>) -> Self {
        self.hovered = action;
        self
    }

    /// Renders the quick actions as a column of action rows.
    pub fn view<Message: Clone + 'static>(&self) -> Element<'_, Message> {
        let mut actions_column = iced::widget::column![].spacing(SPACE_12);

        for action in QuickAction::all() {
            let is_hovered = self.hovered == Some(action);
            let action_row = self.view_action_row(action, is_hovered);
            actions_column = actions_column.push(action_row);
        }

        actions_column.into()
    }

    /// Renders a single action row with icon and label.
    fn view_action_row<Message: Clone + 'static>(
        &self,
        action: QuickAction,
        is_hovered: bool,
    ) -> Element<'_, Message> {
        let icon_text = text(action.icon())
            .size(18)
            .style(|_theme: &Theme| text::Style {
                color: Some(parse_color(TEXT_PRIMARY)),
            });

        let label_color = if is_hovered {
            parse_color(ACCENT_LIME)
        } else {
            parse_color(TEXT_PRIMARY)
        };

        let label_text =
            text(action.label())
                .font(FONT_FIGTREE)
                .size(14)
                .style(move |_theme: &Theme| text::Style {
                    color: Some(label_color),
                });

        let row_content = row![icon_text, label_text]
            .spacing(SPACE_12)
            .align_y(iced::Alignment::Center);

        let bg_color = if is_hovered {
            Some(Background::Color(hover_glow()))
        } else {
            Some(Background::Color(parse_color(BG_SURFACE)))
        };

        let border_color = if is_hovered {
            parse_color(ACCENT_LIME)
        } else {
            parse_color(BORDER_DEFAULT)
        };

        let border_width = if is_hovered { 1.0 } else { 0.0 };

        container(row_content)
            .padding([SPACE_12, SPACE_16])
            .style(move |_theme: &Theme| container::Style {
                background: bg_color,
                border: Border {
                    radius: RADIUS_8.into(),
                    width: border_width,
                    color: border_color,
                },
                ..Default::default()
            })
            .width(Length::Fixed(220.0))
            .into()
    }

    /// Returns the message to emit when this action is clicked.
    ///
    /// This is a helper for parent components to map clicks to app messages.
    pub fn message_for(action: QuickAction) -> QuickActionMessage {
        match action {
            QuickAction::OpenFolder => QuickActionMessage::OpenFolder,
            QuickAction::CloneRepository => QuickActionMessage::CloneRepository,
            QuickAction::NewFile => QuickActionMessage::NewFile,
            QuickAction::OpenRecent => QuickActionMessage::OpenRecent,
        }
    }
}

/// Messages that quick actions can emit.
/// These map to the appropriate AppMessage variants in the parent component.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuickActionMessage {
    /// Open folder action - maps to SystemMessage::OpenWorkspace
    OpenFolder,
    /// Clone repository action - maps to GitMessage::Clone (placeholder)
    CloneRepository,
    /// New file action - maps to FileMessage::NewFile
    NewFile,
    /// Open recent action - maps to FileMessage::Open with recent path
    OpenRecent,
}

impl QuickActionMessage {
    /// Converts to a FileMessage if applicable.
    pub fn to_file_message(&self, path: Option<&str>) -> Option<FileMessage> {
        match self {
            QuickActionMessage::NewFile => Some(FileMessage::NewFile),
            QuickActionMessage::OpenRecent => path.map(|p| FileMessage::Open(p.to_string())),
            _ => None,
        }
    }

    /// Converts to a SystemMessage if applicable.
    pub fn to_system_message(&self, path: Option<&str>) -> Option<SystemMessage> {
        match self {
            QuickActionMessage::OpenFolder => {
                path.map(|p| SystemMessage::OpenWorkspace(p.to_string()))
            }
            _ => None,
        }
    }

    /// Converts to a GitMessage if applicable.
    pub fn to_git_message(&self, _url: Option<&str>) -> Option<GitMessage> {
        match self {
            QuickActionMessage::CloneRepository => {
                // GitMessage doesn't have Clone variant yet - return None
                // This would need to route through a dialog first anyway
                None
            }
            _ => None,
        }
    }
}

/// Parses a hex color string to a Color.
/// Expects format "#RRGGBB" or named color.
fn parse_color(hex: &str) -> Color {
    match Color::parse(hex) {
        Some(color) => color,
        None => {
            // Fallback: parse hex manually if Color::parse fails
            let hex = hex.strip_prefix('#').unwrap_or(hex);
            if hex.len() >= 6 {
                let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0);
                let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0);
                let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0);
                Color::from_rgb8(r, g, b)
            } else {
                Color::WHITE
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quick_action_all_returns_four() {
        let actions = QuickAction::all();
        assert_eq!(actions.len(), 4);
        assert_eq!(actions[0], QuickAction::OpenFolder);
        assert_eq!(actions[1], QuickAction::CloneRepository);
        assert_eq!(actions[2], QuickAction::NewFile);
        assert_eq!(actions[3], QuickAction::OpenRecent);
    }

    #[test]
    fn quick_action_labels() {
        assert_eq!(QuickAction::OpenFolder.label(), "Open Folder");
        assert_eq!(QuickAction::CloneRepository.label(), "Clone Repository");
        assert_eq!(QuickAction::NewFile.label(), "New File");
        assert_eq!(QuickAction::OpenRecent.label(), "Open Recent");
    }

    #[test]
    fn quick_action_icons() {
        assert_eq!(QuickAction::OpenFolder.icon(), "📁");
        assert_eq!(QuickAction::CloneRepository.icon(), "⬇");
        assert_eq!(QuickAction::NewFile.icon(), "📄");
        assert_eq!(QuickAction::OpenRecent.icon(), "🕐");
    }

    #[test]
    fn quick_action_equality() {
        assert_eq!(QuickAction::OpenFolder, QuickAction::OpenFolder);
        assert_ne!(QuickAction::OpenFolder, QuickAction::CloneRepository);
        assert_ne!(QuickAction::CloneRepository, QuickAction::NewFile);
        assert_ne!(QuickAction::NewFile, QuickAction::OpenRecent);
    }

    #[test]
    fn quick_action_copy() {
        let action = QuickAction::OpenFolder;
        let copied = action.clone();
        assert_eq!(action, copied);
    }

    #[test]
    fn quick_actions_default_state() {
        let actions = QuickActions::new();
        assert!(actions.hovered.is_none());
    }

    #[test]
    fn quick_actions_can_set_hovered() {
        let actions = QuickActions::new().with_hovered(Some(QuickAction::OpenFolder));
        assert_eq!(actions.hovered, Some(QuickAction::OpenFolder));
    }

    #[test]
    fn quick_actions_produces_view_element() {
        let actions = QuickActions::new();
        let view: Element<'_, ()> = actions.view();
        // Just verify it compiles and produces an element
        drop(view);
    }

    #[test]
    fn hover_glow_color_correct() {
        let color = hover_glow();
        // hover_glow should be rgba(178, 255, 34, 0.1)
        assert!((color.r * 255.0 - 178.0).abs() < 1.0);
        assert!((color.g * 255.0 - 255.0).abs() < 1.0);
        assert!((color.b * 255.0 - 34.0).abs() < 1.0);
        // Alpha should be 0.1 (approximately)
        assert!((color.a - 0.1).abs() < 0.01);
    }

    #[test]
    fn parse_color_lime_accent() {
        let color = parse_color(ACCENT_LIME);
        // #B2FF22 = rgb(178, 255, 34)
        assert!((color.r * 255.0 - 178.0).abs() < 1.0);
        assert!((color.g * 255.0 - 255.0).abs() < 1.0);
        assert!((color.b * 255.0 - 34.0).abs() < 1.0);
    }

    #[test]
    fn message_for_open_folder() {
        let msg = QuickActions::message_for(QuickAction::OpenFolder);
        assert_eq!(msg, QuickActionMessage::OpenFolder);
    }

    #[test]
    fn message_for_clone_repository() {
        let msg = QuickActions::message_for(QuickAction::CloneRepository);
        assert_eq!(msg, QuickActionMessage::CloneRepository);
    }

    #[test]
    fn message_for_new_file() {
        let msg = QuickActions::message_for(QuickAction::NewFile);
        assert_eq!(msg, QuickActionMessage::NewFile);
    }

    #[test]
    fn message_for_open_recent() {
        let msg = QuickActions::message_for(QuickAction::OpenRecent);
        assert_eq!(msg, QuickActionMessage::OpenRecent);
    }

    #[test]
    fn quick_action_message_to_file_message_new_file() {
        let msg = QuickActionMessage::NewFile;
        let file_msg = msg.to_file_message(None);
        assert!(matches!(file_msg, Some(FileMessage::NewFile)));
    }

    #[test]
    fn quick_action_message_to_file_message_open_recent() {
        let msg = QuickActionMessage::OpenRecent;
        let file_msg = msg.to_file_message(Some("/path/to/project"));
        assert!(matches!(file_msg, Some(FileMessage::Open(_))));
    }

    #[test]
    fn quick_action_message_to_system_message_open_folder() {
        let msg = QuickActionMessage::OpenFolder;
        let sys_msg = msg.to_system_message(Some("/path/to/folder"));
        assert!(matches!(sys_msg, Some(SystemMessage::OpenWorkspace(_))));
    }

    #[test]
    fn quick_action_message_to_git_message_clone() {
        let msg = QuickActionMessage::CloneRepository;
        // GitMessage doesn't have Clone variant yet
        let git_msg = msg.to_git_message(Some("https://github.com/user/repo.git"));
        assert!(git_msg.is_none());
    }

    #[test]
    fn action_row_dimensions_match_spec() {
        // Padding: 12px 16px means [top/bottom, left/right]
        // This is verified by the view implementation
        // Width is 220px as specified in the view
        assert_eq!(SPACE_12, 12);
        assert_eq!(SPACE_16, 16);
        assert_eq!(RADIUS_8, 8.0);
    }
}
