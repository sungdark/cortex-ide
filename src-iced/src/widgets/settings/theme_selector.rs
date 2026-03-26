//! Theme picker widget

use crate::theme::{CortexTheme, ThemeColors};
use iced::widget::{button, column, container, row, scrollable, text};
use iced::{Color, Element, Length};

#[derive(Debug, Clone, PartialEq)]
pub struct ThemePreviewColors {
    pub background: Color,
    pub foreground: Color,
    pub accent: Color,
    pub string: Color,
    pub keyword: Color,
    pub comment: Color,
}

impl ThemePreviewColors {
    pub fn new(
        background: Color,
        foreground: Color,
        accent: Color,
        string: Color,
        keyword: Color,
        comment: Color,
    ) -> Self {
        Self {
            background,
            foreground,
            accent,
            string,
            keyword,
            comment,
        }
    }

    pub fn default_colors() -> Self {
        Self {
            background: Color::from_rgb8(0x14, 0x14, 0x15),
            foreground: Color::from_rgb8(0xFC, 0xFC, 0xFC),
            accent: Color::from_rgb8(0xB1, 0xFF, 0x22),
            string: Color::from_rgb8(0xCE, 0x91, 0x78),
            keyword: Color::from_rgb8(0xC5, 0x86, 0xC0),
            comment: Color::from_rgb8(0x6A, 0x99, 0x55),
        }
    }

    pub fn light_default() -> Self {
        Self {
            background: Color::from_rgb8(0xFF, 0xFF, 0xFF),
            foreground: Color::from_rgb8(0x14, 0x14, 0x15),
            accent: Color::from_rgb8(0x00, 0x80, 0x00),
            string: Color::from_rgb8(0xA3, 0x15, 0x15),
            keyword: Color::from_rgb8(0x80, 0x00, 0x80),
            comment: Color::from_rgb8(0x00, 0x80, 0x00),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ThemeDefinition {
    pub id: String,
    pub name: String,
    pub is_dark: bool,
    pub preview_colors: ThemePreviewColors,
}

impl ThemeDefinition {
    pub fn new(id: impl Into<String>, name: impl Into<String>, is_dark: bool) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            is_dark,
            preview_colors: if is_dark {
                ThemePreviewColors::default_colors()
            } else {
                ThemePreviewColors::light_default()
            },
        }
    }

    pub fn with_colors(mut self, colors: ThemePreviewColors) -> Self {
        self.preview_colors = colors;
        self
    }
}

#[derive(Debug, Clone, Default)]
pub struct ThemeSelectorState {
    pub themes: Vec<ThemeDefinition>,
    pub selected_theme: Option<String>,
    pub search_query: String,
}

impl ThemeSelectorState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, theme: ThemeDefinition) {
        self.themes.push(theme);
    }

    pub fn select(&mut self, id: &str) {
        if self.themes.iter().any(|t| t.id == id) {
            self.selected_theme = Some(id.to_string());
        }
    }

    pub fn get_selected(&self) -> Option<&ThemeDefinition> {
        self.selected_theme
            .as_ref()
            .and_then(|id| self.themes.iter().find(|t| &t.id == id))
    }

    pub fn dark_themes(&self) -> Vec<&ThemeDefinition> {
        self.themes.iter().filter(|t| t.is_dark).collect()
    }

    pub fn light_themes(&self) -> Vec<&ThemeDefinition> {
        self.themes.iter().filter(|t| !t.is_dark).collect()
    }

    pub fn theme_count(&self) -> usize {
        self.themes.len()
    }
}

#[derive(Debug, Clone)]
pub enum ThemeSelectorMessage {
    SelectTheme(String),
    Search(String),
    ImportTheme,
    ExportTheme,
    ResetToDefault,
}

pub struct ThemeSelector {
    state: ThemeSelectorState,
    theme: CortexTheme,
}

impl ThemeSelector {
    pub fn new(state: ThemeSelectorState) -> Self {
        Self {
            state,
            theme: CortexTheme::default(),
        }
    }

    pub fn state(&self) -> &ThemeSelectorState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut ThemeSelectorState {
        &mut self.state
    }

    pub fn update(&mut self, message: ThemeSelectorMessage) -> Option<String> {
        match message {
            ThemeSelectorMessage::SelectTheme(id) => {
                self.state.select(&id);
                Some(id)
            }
            ThemeSelectorMessage::Search(_) => None,
            ThemeSelectorMessage::ImportTheme => Some("import".to_string()),
            ThemeSelectorMessage::ExportTheme => Some("export".to_string()),
            ThemeSelectorMessage::ResetToDefault => Some("reset".to_string()),
        }
    }

    pub fn view(&self) -> Element<'_, ThemeSelectorMessage> {
        let colors = ThemeColors::from_theme(self.theme);
        let mut content = column![].spacing(8);

        for theme in &self.state.themes {
            let is_selected = self.state.selected_theme.as_deref() == Some(&theme.id);
            content = content.push(
                container(row![text(&theme.name).size(13)].spacing(8))
                    .padding(8)
                    .width(Length::Fill)
                    .style(move |_theme| container::Style {
                        background: Some(iced::Background::Color(if is_selected {
                            colors.elevated
                        } else {
                            colors.surface
                        })),
                        ..Default::default()
                    }),
            );
        }

        container(scrollable(content))
            .padding(12)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

impl Default for ThemeSelector {
    fn default() -> Self {
        Self::new(ThemeSelectorState::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_theme_definition_creation() {
        let theme = ThemeDefinition::new("dark", "Dark Theme", true);
        assert_eq!(theme.id, "dark");
        assert_eq!(theme.name, "Dark Theme");
        assert!(theme.is_dark);
    }

    #[test]
    fn test_theme_preview_colors_default() {
        let colors = ThemePreviewColors::default_colors();
        assert!(colors.background.r < 0.5);
        assert!(colors.foreground.r > 0.5);
    }

    #[test]
    fn test_theme_preview_colors_light() {
        let colors = ThemePreviewColors::light_default();
        assert!(colors.background.r > 0.9);
        assert!(colors.foreground.r < 0.1);
    }

    #[test]
    fn test_theme_selector_state_new() {
        let state = ThemeSelectorState::new();
        assert!(state.themes.is_empty());
        assert!(state.selected_theme.is_none());
    }

    #[test]
    fn test_theme_selector_add() {
        let mut state = ThemeSelectorState::new();
        state.add(ThemeDefinition::new("dark", "Dark", true));
        assert_eq!(state.theme_count(), 1);
    }

    #[test]
    fn test_theme_selector_select() {
        let mut state = ThemeSelectorState::new();
        state.add(ThemeDefinition::new("dark", "Dark", true));
        state.select("dark");
        assert_eq!(state.selected_theme, Some("dark".to_string()));
    }

    #[test]
    fn test_theme_selector_dark_light_themes() {
        let mut state = ThemeSelectorState::new();
        state.add(ThemeDefinition::new("dark1", "Dark 1", true));
        state.add(ThemeDefinition::new("dark2", "Dark 2", true));
        state.add(ThemeDefinition::new("light1", "Light 1", false));

        assert_eq!(state.dark_themes().len(), 2);
        assert_eq!(state.light_themes().len(), 1);
    }

    #[test]
    fn test_theme_selector_update_select() {
        let mut selector = ThemeSelector::default();
        selector
            .state_mut()
            .add(ThemeDefinition::new("dark", "Dark", true));
        let result = selector.update(ThemeSelectorMessage::SelectTheme("dark".to_string()));
        assert_eq!(result, Some("dark".to_string()));
    }

    #[test]
    fn test_theme_selector_view() {
        let mut selector = ThemeSelector::default();
        selector
            .state_mut()
            .add(ThemeDefinition::new("dark", "Dark", true));
        let _view = selector.view();
    }
}
