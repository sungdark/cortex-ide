//! Right-click context menu widget

use crate::theme::{CortexTheme, ThemeColors};
use iced::widget::{button, column, container, scrollable, text};
use iced::{Element, Length, Point};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ContextMenuAction {
    Open,
    OpenWith,
    RevealInExplorer,
    Copy,
    Cut,
    Paste,
    Rename,
    Delete,
    NewFile,
    NewFolder,
    CopyPath,
    CopyRelativePath,
    GitAdd,
    GitRestore,
    GitIgnore,
}

impl ContextMenuAction {
    pub fn label(&self) -> &'static str {
        match self {
            ContextMenuAction::Open => "Open",
            ContextMenuAction::OpenWith => "Open With...",
            ContextMenuAction::RevealInExplorer => "Reveal in Explorer",
            ContextMenuAction::Copy => "Copy",
            ContextMenuAction::Cut => "Cut",
            ContextMenuAction::Paste => "Paste",
            ContextMenuAction::Rename => "Rename",
            ContextMenuAction::Delete => "Delete",
            ContextMenuAction::NewFile => "New File",
            ContextMenuAction::NewFolder => "New Folder",
            ContextMenuAction::CopyPath => "Copy Path",
            ContextMenuAction::CopyRelativePath => "Copy Relative Path",
            ContextMenuAction::GitAdd => "Git: Add",
            ContextMenuAction::GitRestore => "Git: Restore",
            ContextMenuAction::GitIgnore => "Git: Add to .gitignore",
        }
    }

    pub fn is_destructive(&self) -> bool {
        matches!(
            self,
            ContextMenuAction::Delete | ContextMenuAction::GitRestore
        )
    }
}

#[derive(Debug, Clone)]
pub struct ContextMenuItem {
    pub action: ContextMenuAction,
    pub enabled: bool,
}

impl ContextMenuItem {
    pub fn new(action: ContextMenuAction) -> Self {
        Self {
            action,
            enabled: true,
        }
    }

    pub fn disabled(mut self) -> Self {
        self.enabled = false;
        self
    }
}

#[derive(Debug, Clone, Default)]
pub struct ContextMenuState {
    pub visible: bool,
    pub position: Point,
    pub target_path: Option<String>,
    pub is_directory: bool,
    pub items: Vec<ContextMenuItem>,
}

impl ContextMenuState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn show(&mut self, position: Point, target_path: String, is_directory: bool) {
        self.visible = true;
        self.position = position;
        self.target_path = Some(target_path);
        self.is_directory = is_directory;
        self.build_items();
    }

    fn build_items(&mut self) {
        self.items = vec![
            ContextMenuItem::new(ContextMenuAction::Open),
            ContextMenuItem::new(ContextMenuAction::Copy),
            ContextMenuItem::new(ContextMenuAction::Rename),
            ContextMenuItem::new(ContextMenuAction::Delete),
        ];
    }

    pub fn hide(&mut self) {
        self.visible = false;
        self.target_path = None;
    }

    pub fn select(&mut self, action: ContextMenuAction) -> Option<String> {
        if let Some(path) = self.target_path.clone() {
            self.hide();
            return Some(format!("{:?}:{}", action, path));
        }
        None
    }
}

#[derive(Debug, Clone)]
pub enum ContextMenuMessage {
    Show(Point, String, bool),
    Hide,
    Select(ContextMenuAction),
}

pub struct ContextMenu {
    state: ContextMenuState,
    theme: CortexTheme,
}

impl ContextMenu {
    pub fn new(state: ContextMenuState) -> Self {
        Self {
            state,
            theme: CortexTheme::default(),
        }
    }

    pub fn state(&self) -> &ContextMenuState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut ContextMenuState {
        &mut self.state
    }

    pub fn update(&mut self, message: ContextMenuMessage) -> Option<String> {
        match message {
            ContextMenuMessage::Show(position, path, is_dir) => {
                self.state.show(position, path, is_dir);
                None
            }
            ContextMenuMessage::Hide => {
                self.state.hide();
                None
            }
            ContextMenuMessage::Select(action) => self.state.select(action),
        }
    }

    pub fn view(&self) -> Element<'_, ContextMenuMessage> {
        if !self.state.visible {
            return container(text(""))
                .width(Length::Fixed(0.0))
                .height(Length::Fixed(0.0))
                .into();
        }

        let colors = ThemeColors::from_theme(self.theme);
        let mut menu_content = column![].spacing(0);

        for item in &self.state.items {
            menu_content = menu_content.push(
                button(text(item.action.label()).size(12))
                    .on_press(ContextMenuMessage::Select(item.action))
                    .padding([6, 12]),
            );
        }

        container(scrollable(menu_content))
            .padding(4)
            .width(Length::Fixed(200.0))
            .style(move |_theme| container::Style {
                background: Some(iced::Background::Color(colors.surface)),
                border: iced::Border {
                    radius: 4.0.into(),
                    width: 1.0,
                    color: colors.border,
                },
                ..Default::default()
            })
            .into()
    }
}

impl Default for ContextMenu {
    fn default() -> Self {
        Self::new(ContextMenuState::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_context_menu_action_labels() {
        assert_eq!(ContextMenuAction::Open.label(), "Open");
        assert_eq!(ContextMenuAction::Delete.label(), "Delete");
        assert_eq!(ContextMenuAction::NewFile.label(), "New File");
    }

    #[test]
    fn test_destructive_actions() {
        assert!(ContextMenuAction::Delete.is_destructive());
        assert!(ContextMenuAction::GitRestore.is_destructive());
        assert!(!ContextMenuAction::Copy.is_destructive());
    }

    #[test]
    fn test_context_menu_item_creation() {
        let item = ContextMenuItem::new(ContextMenuAction::Open);
        assert!(item.enabled);
    }

    #[test]
    fn test_context_menu_state_show() {
        let mut state = ContextMenuState::new();
        state.show(Point::new(100.0, 100.0), "/test/file.rs".to_string(), false);
        assert!(state.visible);
        assert_eq!(state.target_path, Some("/test/file.rs".to_string()));
    }

    #[test]
    fn test_context_menu_state_hide() {
        let mut state = ContextMenuState::new();
        state.show(Point::default(), "/test".to_string(), true);
        state.hide();
        assert!(!state.visible);
    }

    #[test]
    fn test_context_menu_update_show() {
        let mut menu = ContextMenu::default();
        menu.update(ContextMenuMessage::Show(
            Point::new(50.0, 50.0),
            "/test.rs".to_string(),
            false,
        ));
        assert!(menu.state.visible);
    }

    #[test]
    fn test_context_menu_view_hidden() {
        let menu = ContextMenu::default();
        let _view = menu.view();
    }
}
