//! Find and replace bar widget for the editor

use crate::theme::{CortexTheme, ThemeColors};
use iced::widget::{button, container, row, text, text_input};
use iced::{Color, Element, Length, Theme};

#[derive(Debug, Clone)]
pub struct FindReplaceState {
    pub search_query: String,
    pub replace_text: String,
    pub case_sensitive: bool,
    pub use_regex: bool,
    pub whole_word: bool,
    pub current_match: usize,
    pub total_matches: usize,
    pub visible: bool,
    pub replace_mode: bool,
}

impl Default for FindReplaceState {
    fn default() -> Self {
        Self {
            search_query: String::new(),
            replace_text: String::new(),
            case_sensitive: false,
            use_regex: false,
            whole_word: false,
            current_match: 0,
            total_matches: 0,
            visible: false,
            replace_mode: false,
        }
    }
}

impl FindReplaceState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn show_find(&mut self) {
        self.visible = true;
        self.replace_mode = false;
    }

    pub fn show_replace(&mut self) {
        self.visible = true;
        self.replace_mode = true;
    }

    pub fn hide(&mut self) {
        self.visible = false;
    }

    pub fn toggle_case_sensitive(&mut self) {
        self.case_sensitive = !self.case_sensitive;
    }

    pub fn toggle_regex(&mut self) {
        self.use_regex = !self.use_regex;
    }

    pub fn toggle_whole_word(&mut self) {
        self.whole_word = !self.whole_word;
    }

    pub fn set_matches(&mut self, current: usize, total: usize) {
        self.current_match = current;
        self.total_matches = total;
    }

    pub fn set_search(&mut self, query: String) {
        self.search_query = query;
    }

    pub fn set_replace(&mut self, text: String) {
        self.replace_text = text;
    }
}

#[derive(Debug, Clone)]
pub enum FindReplaceMessage {
    SearchChanged(String),
    ReplaceChanged(String),
    FindNext,
    FindPrevious,
    ReplaceOne,
    ReplaceAll,
    ToggleCaseSensitive,
    ToggleRegex,
    ToggleWholeWord,
    Close,
    SearchEnter,
}

pub struct FindReplace {
    state: FindReplaceState,
    theme: CortexTheme,
}

impl FindReplace {
    pub fn new(state: FindReplaceState) -> Self {
        Self {
            state,
            theme: CortexTheme::default(),
        }
    }

    pub fn with_theme(mut self, theme: CortexTheme) -> Self {
        self.theme = theme;
        self
    }

    pub fn state(&self) -> &FindReplaceState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut FindReplaceState {
        &mut self.state
    }

    pub fn update(&mut self, message: FindReplaceMessage) {
        match message {
            FindReplaceMessage::SearchChanged(query) => {
                self.state.set_search(query);
            }
            FindReplaceMessage::ReplaceChanged(text) => {
                self.state.set_replace(text);
            }
            FindReplaceMessage::FindNext => {}
            FindReplaceMessage::FindPrevious => {}
            FindReplaceMessage::ReplaceOne => {}
            FindReplaceMessage::ReplaceAll => {}
            FindReplaceMessage::ToggleCaseSensitive => {
                self.state.toggle_case_sensitive();
            }
            FindReplaceMessage::ToggleRegex => {
                self.state.toggle_regex();
            }
            FindReplaceMessage::ToggleWholeWord => {
                self.state.toggle_whole_word();
            }
            FindReplaceMessage::Close => {
                self.state.hide();
            }
            FindReplaceMessage::SearchEnter => {}
        }
    }

    pub fn view(&self) -> Element<'_, FindReplaceMessage> {
        if !self.state.visible {
            return container(row![])
                .width(Length::Fill)
                .height(Length::Shrink)
                .into();
        }

        let colors = ThemeColors::from_theme(self.theme);

        let search_input = text_input("Find...", &self.state.search_query)
            .on_input(FindReplaceMessage::SearchChanged)
            .on_submit(FindReplaceMessage::SearchEnter)
            .width(Length::Fill);

        let match_count = text(format!(
            "{} / {}",
            if self.state.total_matches > 0 {
                self.state.current_match + 1
            } else {
                0
            },
            self.state.total_matches
        ))
        .size(12)
        .color(colors.text_muted);

        let prev_button = button(text("<").size(14))
            .on_press(FindReplaceMessage::FindPrevious)
            .padding([4, 8]);

        let next_button = button(text(">").size(14))
            .on_press(FindReplaceMessage::FindNext)
            .padding([4, 8]);

        let close_button = button(text("×").size(16))
            .on_press(FindReplaceMessage::Close)
            .padding([4, 8]);

        let find_row = row![
            search_input,
            match_count,
            prev_button,
            next_button,
            close_button,
        ]
        .spacing(8)
        .align_y(iced::Alignment::Center);

        if self.state.replace_mode {
            let replace_input = text_input("Replace...", &self.state.replace_text)
                .on_input(FindReplaceMessage::ReplaceChanged)
                .width(Length::Fill);

            let replace_button = button(text("Replace").size(12))
                .on_press(FindReplaceMessage::ReplaceOne)
                .padding([4, 12]);

            let replace_all_button = button(text("Replace All").size(12))
                .on_press(FindReplaceMessage::ReplaceAll)
                .padding([4, 12]);

            let replace_row = row![replace_input, replace_button, replace_all_button,]
                .spacing(8)
                .align_y(iced::Alignment::Center);

            let content = iced::widget::column![find_row, replace_row]
                .spacing(4)
                .width(Length::Fill);

            container(content)
                .padding(8)
                .width(Length::Fill)
                .style(move |_theme: &Theme| container::Style {
                    background: Some(iced::Background::Color(colors.elevated)),
                    border: iced::Border {
                        radius: 0.0.into(),
                        width: 0.0,
                        color: Color::TRANSPARENT,
                    },
                    ..Default::default()
                })
                .into()
        } else {
            container(find_row)
                .padding(8)
                .width(Length::Fill)
                .style(move |_theme: &Theme| container::Style {
                    background: Some(iced::Background::Color(colors.elevated)),
                    border: iced::Border {
                        radius: 0.0.into(),
                        width: 0.0,
                        color: Color::TRANSPARENT,
                    },
                    ..Default::default()
                })
                .into()
        }
    }
}

impl Default for FindReplace {
    fn default() -> Self {
        Self::new(FindReplaceState::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_replace_state_default() {
        let state = FindReplaceState::default();
        assert!(state.search_query.is_empty());
        assert!(!state.case_sensitive);
        assert!(!state.use_regex);
        assert!(!state.visible);
    }

    #[test]
    fn test_find_replace_show_find() {
        let mut state = FindReplaceState::new();
        state.show_find();
        assert!(state.visible);
        assert!(!state.replace_mode);
    }

    #[test]
    fn test_find_replace_show_replace() {
        let mut state = FindReplaceState::new();
        state.show_replace();
        assert!(state.visible);
        assert!(state.replace_mode);
    }

    #[test]
    fn test_find_replace_hide() {
        let mut state = FindReplaceState::new();
        state.show_find();
        state.hide();
        assert!(!state.visible);
    }

    #[test]
    fn test_find_replace_toggle_options() {
        let mut state = FindReplaceState::new();
        state.toggle_case_sensitive();
        assert!(state.case_sensitive);

        state.toggle_regex();
        assert!(state.use_regex);

        state.toggle_whole_word();
        assert!(state.whole_word);
    }

    #[test]
    fn test_find_replace_set_matches() {
        let mut state = FindReplaceState::new();
        state.set_matches(2, 5);
        assert_eq!(state.current_match, 2);
        assert_eq!(state.total_matches, 5);
    }

    #[test]
    fn test_find_replace_widget_creation() {
        let widget = FindReplace::new(FindReplaceState::new());
        assert!(!widget.state().visible);
    }

    #[test]
    fn test_find_replace_update_search() {
        let mut widget = FindReplace::new(FindReplaceState::new());
        widget.update(FindReplaceMessage::SearchChanged("test".to_string()));
        assert_eq!(widget.state().search_query, "test");
    }

    #[test]
    fn test_find_replace_update_replace() {
        let mut widget = FindReplace::new(FindReplaceState::new());
        widget.update(FindReplaceMessage::ReplaceChanged("new".to_string()));
        assert_eq!(widget.state().replace_text, "new");
    }

    #[test]
    fn test_find_replace_view_hidden() {
        let widget = FindReplace::new(FindReplaceState::new());
        let _view = widget.view();
    }

    #[test]
    fn test_find_replace_view_visible() {
        let mut state = FindReplaceState::new();
        state.show_find();
        let widget = FindReplace::new(state);
        let _view = widget.view();
    }
}
