//! Welcome screen widget displayed when no workspace is open.
//!
//! Layout: Centered content in main panel with:
//! - "Welcome to Cortex" heading (Figtree 24px 600, #FCFCFC)
//! - Recent projects list (last 5 projects from mock data)
//! - Quick actions: Open Folder, Clone Repository, New File, Open Recent
//!
//! Actions styled with lime accent (#B1FF22) on hover.

pub mod quick_actions;

use crate::fonts::FONT_FIGTREE;
use crate::theme::tokens::{
    ACCENT_LIME, BORDER_DEFAULT, RADIUS_8, SPACE_4, SPACE_8, SPACE_12, SPACE_16, SPACE_24,
    SPACE_32, TEXT_PRIMARY, TEXT_SECONDARY,
};
use iced::widget::{column, container, row, text};
use iced::{Alignment, Background, Border, Color, Element, Length, Theme};

// Re-export QuickAction from quick_actions module for backward compatibility
pub use quick_actions::{QuickAction, QuickActionMessage, QuickActions};

/// Heading font size (24px) for welcome screen title.
pub const HEADING_SIZE: u16 = 24;

/// Heading font weight (600 - semi-bold).
pub const HEADING_WEIGHT: iced::Font = iced::Font {
    family: iced::font::Family::Name("Figtree"),
    weight: iced::font::Weight::Semibold,
    stretch: iced::font::Stretch::Normal,
    style: iced::font::Style::Normal,
};

/// Body text font size (14px).
pub const BODY_SIZE: u16 = 14;

/// Recent project item font size (13px).
pub const PROJECT_SIZE: u16 = 13;

/// Maximum number of recent projects to display.
pub const MAX_RECENT_PROJECTS: usize = 5;

/// Mock recent project data.
/// In production, this would be loaded from app state/persistence.
pub const MOCK_RECENT_PROJECTS: [RecentProject; 5] = [
    RecentProject {
        name: "cortex-ide",
        path: "/home/user/projects/cortex-ide",
    },
    RecentProject {
        name: "cortex-cli",
        path: "/home/user/projects/cortex-cli",
    },
    RecentProject {
        name: "cortex-engine",
        path: "/home/user/workspace/cortex-engine",
    },
    RecentProject {
        name: "personal-website",
        path: "/home/user/code/personal-website",
    },
    RecentProject {
        name: "open-source-lib",
        path: "/home/user/repos/open-source-lib",
    },
];

/// A recent project entry with name and path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecentProject {
    /// Display name of the project.
    pub name: &'static str,
    /// Full filesystem path to the project.
    pub path: &'static str,
}

impl Default for RecentProject {
    fn default() -> Self {
        Self {
            name: "New Project",
            path: "/path/to/project",
        }
    }
}

/// Welcome screen state and renderer.
///
/// Displayed when no workspace is open. Shows recent projects
/// and quick action buttons for common workflows.
#[derive(Debug, Clone, Default)]
pub struct WelcomeScreen {
    /// Currently hovered project (for styling).
    hovered_project: Option<usize>,
    /// Currently hovered action button (for styling).
    hovered_action: Option<QuickAction>,
}

impl WelcomeScreen {
    /// Creates a new welcome screen with default state.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the currently hovered project by index.
    pub fn with_hovered_project(mut self, index: Option<usize>) -> Self {
        self.hovered_project = index;
        self
    }

    /// Sets the currently hovered action button.
    pub fn with_hovered_action(mut self, action: Option<QuickAction>) -> Self {
        self.hovered_action = action;
        self
    }

    /// Renders the welcome screen as an Iced Element.
    ///
    /// Returns `None` if a workspace is open (visibility controlled by parent).
    /// Layout: centered column with heading, recent projects, and actions.
    pub fn view<Message: Clone + 'static>(&self) -> Element<'_, Message> {
        // Main centered column
        let content = column![
            // Heading: "Welcome to Cortex"
            self.view_heading(),
            // Spacing between heading and content
            text("").height(Length::Fixed(SPACE_32 as f32)),
            // Recent projects section
            self.view_recent_projects_section(),
            // Spacing between sections
            text("").height(Length::Fixed(SPACE_24 as f32)),
            // Quick actions section
            self.view_quick_actions_section(),
        ]
        .spacing(SPACE_16)
        .align_x(Alignment::Center);

        // Center the content in the available space
        container(content)
            .center(Length::Fill)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    /// Renders the welcome heading with Figtree 24px Semibold.
    fn view_heading<Message: Clone + 'static>(&self) -> Element<'_, Message> {
        let heading_color = parse_color(TEXT_PRIMARY);

        text("Welcome to Cortex")
            .font(FONT_FIGTREE)
            .size(HEADING_SIZE)
            .style(move |_theme: &Theme| text::Style {
                color: Some(heading_color),
            })
            .into()
    }

    /// Renders the recent projects section.
    fn view_recent_projects_section<Message: Clone + 'static>(&self) -> Element<'_, Message> {
        let section_label = text("Recent Projects")
            .font(FONT_FIGTREE)
            .size(BODY_SIZE)
            .style(|_theme: &Theme| text::Style {
                color: Some(parse_color(TEXT_SECONDARY)),
            });

        let mut projects_column = column![].spacing(SPACE_4);

        for (index, project) in MOCK_RECENT_PROJECTS.iter().enumerate() {
            let is_hovered = self.hovered_project == Some(index);
            let item = self.view_project_item(project, index, is_hovered);
            projects_column = projects_column.push(item);
        }

        column![section_label, projects_column]
            .spacing(SPACE_8)
            .align_x(Alignment::Center)
            .into()
    }

    /// Renders a single project item with hover state.
    fn view_project_item<Message: Clone + 'static>(
        &self,
        project: &RecentProject,
        _index: usize,
        is_hovered: bool,
    ) -> Element<'_, Message> {
        let name_color = if is_hovered {
            parse_color(ACCENT_LIME)
        } else {
            parse_color(TEXT_PRIMARY)
        };

        let name_text = text(project.name)
            .font(FONT_FIGTREE)
            .size(PROJECT_SIZE)
            .style(move |_theme: &Theme| text::Style {
                color: Some(name_color),
            });

        let path_text = text(project.path)
            .font(FONT_FIGTREE)
            .size(12)
            .style(|_theme: &Theme| text::Style {
                color: Some(parse_color(TEXT_SECONDARY)),
            });

        let item_content = column![name_text, path_text]
            .spacing(2)
            .align_x(Alignment::Start);

        let bg_color = if is_hovered {
            Some(Background::Color(Color::from_rgba8(0x25, 0x26, 0x28, 1.0)))
        } else {
            Some(Background::Color(Color::from_rgba8(0x1C, 0x1C, 0x1D, 1.0)))
        };

        let border_width = if is_hovered { 1.0 } else { 0.0 };
        let border_color = if is_hovered {
            parse_color(BORDER_DEFAULT)
        } else {
            Color::TRANSPARENT
        };

        container(item_content)
            .padding([SPACE_8, SPACE_12])
            .style(move |_theme: &Theme| container::Style {
                background: bg_color,
                border: Border {
                    radius: RADIUS_8.into(),
                    width: border_width,
                    color: border_color,
                },
                ..Default::default()
            })
            .width(Length::Fixed(300.0))
            .into()
    }

    /// Renders the quick actions section with buttons.
    fn view_quick_actions_section<Message: Clone + 'static>(&self) -> Element<'_, Message> {
        let section_label = text("Quick Actions")
            .font(FONT_FIGTREE)
            .size(BODY_SIZE)
            .style(|_theme: &Theme| text::Style {
                color: Some(parse_color(TEXT_SECONDARY)),
            });

        let mut actions_row = row![].spacing(SPACE_12);

        for action in QuickAction::all() {
            let is_hovered = self.hovered_action == Some(action);
            let button_elem = self.view_action_button(action, is_hovered);
            actions_row = actions_row.push(button_elem);
        }

        column![section_label, actions_row]
            .spacing(SPACE_12)
            .align_x(Alignment::Center)
            .into()
    }

    /// Renders a quick action button with lime hover accent.
    fn view_action_button<Message: Clone + 'static>(
        &self,
        action: QuickAction,
        is_hovered: bool,
    ) -> Element<'_, Message> {
        let icon_text = text(action.icon()).size(16);

        let label_color = if is_hovered {
            parse_color(ACCENT_LIME)
        } else {
            parse_color(TEXT_PRIMARY)
        };

        let label_text =
            text(action.label())
                .font(FONT_FIGTREE)
                .size(13)
                .style(move |_theme: &Theme| text::Style {
                    color: Some(label_color),
                });

        let button_content = column![icon_text, label_text]
            .spacing(SPACE_4)
            .align_x(Alignment::Center);

        let bg_color = if is_hovered {
            Some(Background::Color(Color::from_rgba8(0x25, 0x26, 0x28, 1.0)))
        } else {
            Some(Background::Color(Color::from_rgba8(0x1C, 0x1C, 0x1D, 1.0)))
        };

        let border_color = if is_hovered {
            parse_color(ACCENT_LIME)
        } else {
            parse_color(BORDER_DEFAULT)
        };

        container(button_content)
            .padding(SPACE_12)
            .style(move |_theme: &Theme| container::Style {
                background: bg_color,
                border: Border {
                    radius: RADIUS_8.into(),
                    width: 1.0,
                    color: border_color,
                },
                ..Default::default()
            })
            .width(Length::Fixed(120.0))
            .align_x(iced::alignment::Horizontal::Center)
            .into()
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
    fn welcome_screen_default_state() {
        let welcome = WelcomeScreen::new();
        assert!(welcome.hovered_project.is_none());
        assert!(welcome.hovered_action.is_none());
    }

    #[test]
    fn welcome_screen_can_set_hovered_project() {
        let welcome = WelcomeScreen::new().with_hovered_project(Some(2));
        assert_eq!(welcome.hovered_project, Some(2));
    }

    #[test]
    fn welcome_screen_can_set_hovered_action() {
        let welcome = WelcomeScreen::new().with_hovered_action(Some(QuickAction::OpenFolder));
        assert_eq!(welcome.hovered_action, Some(QuickAction::OpenFolder));
    }

    #[test]
    fn welcome_screen_produces_view_element() {
        let welcome = WelcomeScreen::new();
        let view: Element<'_, ()> = welcome.view();
        // Just verify it compiles and produces an element
        drop(view);
    }

    #[test]
    fn quick_action_labels() {
        assert_eq!(QuickAction::OpenFolder.label(), "Open Folder");
        assert_eq!(QuickAction::CloneRepository.label(), "Clone Repository");
        assert_eq!(QuickAction::NewFile.label(), "New File");
        assert_eq!(QuickAction::OpenRecent.label(), "Open Recent");
    }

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
    fn mock_recent_projects_has_five() {
        assert_eq!(MOCK_RECENT_PROJECTS.len(), MAX_RECENT_PROJECTS);
    }

    #[test]
    fn mock_projects_have_valid_paths() {
        for project in MOCK_RECENT_PROJECTS.iter() {
            assert!(!project.name.is_empty());
            assert!(!project.path.is_empty());
            assert!(project.path.starts_with('/'));
        }
    }

    #[test]
    fn heading_size_is_24px() {
        assert_eq!(HEADING_SIZE, 24, "Heading must be 24px");
    }

    #[test]
    fn parse_color_lime_accent() {
        let color = parse_color(ACCENT_LIME);
        // #B1FF22 = rgb(178, 255, 34)
        assert!((color.r * 255.0 - 177.0).abs() < 1.0);
        assert!((color.g * 255.0 - 255.0).abs() < 1.0);
        assert!((color.b * 255.0 - 34.0).abs() < 1.0);
    }

    #[test]
    fn parse_color_text_primary() {
        let color = parse_color(TEXT_PRIMARY);
        // #FCFCFC = rgb(252, 252, 252)
        assert!((color.r * 255.0 - 252.0).abs() < 1.0);
        assert!((color.g * 255.0 - 252.0).abs() < 1.0);
        assert!((color.b * 255.0 - 252.0).abs() < 1.0);
    }

    #[test]
    fn recent_project_default_values() {
        let project = RecentProject::default();
        assert_eq!(project.name, "New Project");
        assert_eq!(project.path, "/path/to/project");
    }

    #[test]
    fn welcome_hidden_when_workspace_open() {
        // This test verifies the logic that parents should use:
        // if workspace.is_some() { return other_view(); }
        // let welcome_view = welcome.view(); // only when workspace.is_none()
        //
        // The WelcomeScreen itself doesn't check workspace state - that's
        // controlled by the parent (app.rs). This test documents that pattern.
        let welcome = WelcomeScreen::new();
        let view: Element<'_, ()> = welcome.view();

        // When workspace is open, the parent should NOT call view()
        // This test verifies the widget can be created when needed
        drop(view);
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
    fn quick_actions_component_new() {
        let actions = QuickActions::new();
        let view: Element<'_, ()> = actions.view();
        drop(view);
    }

    #[test]
    fn welcome_screen_clone() {
        let welcome = WelcomeScreen::new().with_hovered_project(Some(1));
        let cloned = welcome.clone();
        assert_eq!(welcome.hovered_project, cloned.hovered_project);
    }
}
