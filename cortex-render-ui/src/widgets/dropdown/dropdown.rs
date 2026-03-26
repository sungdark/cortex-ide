use iced::widget::{button, column, container, scrollable, text, text_input};
use iced::{Element, Length};

use crate::theme::tokens::{
    BG_ELEVATED, BG_SURFACE, BORDER_DEFAULT, FONT_SIZE_CAPTION, ICON_DEFAULT, ICON_SELECTED,
    RADIUS_8, SPACE_12, SPACE_8, TEXT_PRIMARY, TEXT_SECONDARY,
};

pub const DROPDOWN_ITEM_HEIGHT: f32 = 36.0;

#[derive(Debug, Clone)]
pub struct DropdownItem {
    pub label: String,
    pub value: String,
    pub icon: Option<String>,
    pub disabled: bool,
}

impl DropdownItem {
    pub fn new(label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            icon: None,
            disabled: false,
        }
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }
}

#[derive(Debug, Clone)]
pub enum DropdownMessage {
    Toggle,
    Select(usize),
    Search(String),
    Close,
    NavigateUp,
    NavigateDown,
    ConfirmSelection,
}

pub struct Dropdown {
    pub options: Vec<DropdownItem>,
    pub selected: Option<usize>,
    pub placeholder: String,
    pub is_open: bool,
    pub searchable: bool,
    pub search_query: String,
    pub focused_index: usize,
}

impl Dropdown {
    pub fn new(options: Vec<DropdownItem>) -> Self {
        Self {
            options,
            selected: None,
            placeholder: "Select...".to_string(),
            is_open: false,
            searchable: false,
            search_query: String::new(),
            focused_index: 0,
        }
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn searchable(mut self) -> Self {
        self.searchable = true;
        self
    }

    pub fn set_selected(&mut self, index: Option<usize>) {
        self.selected = index;
    }

    pub fn selected_item(&self) -> Option<&DropdownItem> {
        self.selected.and_then(|i| self.options.get(i))
    }

    fn filtered_options(&self) -> Vec<(usize, &DropdownItem)> {
        if self.search_query.is_empty() {
            self.options.iter().enumerate().collect()
        } else {
            self.options
                .iter()
                .enumerate()
                .filter(|(_, item)| {
                    item.label
                        .to_lowercase()
                        .contains(&self.search_query.to_lowercase())
                })
                .collect()
        }
    }

    pub fn update(&mut self, message: DropdownMessage) -> Option<usize> {
        match message {
            DropdownMessage::Toggle => {
                self.is_open = !self.is_open;
                if self.is_open {
                    self.focused_index = 0;
                    self.search_query.clear();
                }
                None
            }
            DropdownMessage::Select(index) => {
                if let Some(item) = self.options.get(index) {
                    if !item.disabled {
                        self.selected = Some(index);
                        self.is_open = false;
                        self.search_query.clear();
                        return Some(index);
                    }
                }
                None
            }
            DropdownMessage::Search(query) => {
                self.search_query = query;
                self.focused_index = 0;
                None
            }
            DropdownMessage::Close => {
                self.is_open = false;
                self.search_query.clear();
                None
            }
            DropdownMessage::NavigateUp => {
                let filtered = self.filtered_options();
                if !filtered.is_empty() && self.focused_index > 0 {
                    self.focused_index -= 1;
                }
                None
            }
            DropdownMessage::NavigateDown => {
                let filtered = self.filtered_options();
                if self.focused_index < filtered.len().saturating_sub(1) {
                    self.focused_index += 1;
                }
                None
            }
            DropdownMessage::ConfirmSelection => {
                let filtered = self.filtered_options();
                if let Some((original_index, item)) = filtered.get(self.focused_index) {
                    if !item.disabled {
                        let idx = *original_index;
                        self.selected = Some(idx);
                        self.is_open = false;
                        self.search_query.clear();
                        return Some(idx);
                    }
                }
                None
            }
        }
    }

    pub fn view(&self) -> Element<'_, DropdownMessage> {
        let selected_text = self
            .selected_item()
            .map(|item| item.label.as_str())
            .unwrap_or(&self.placeholder);

        let label_color = if self.selected.is_some() {
            TEXT_PRIMARY
        } else {
            TEXT_SECONDARY
        };

        let chevron_color = if self.is_open || self.selected.is_some() {
            ICON_SELECTED
        } else {
            ICON_DEFAULT
        };

        let header = text(selected_text)
            .size(FONT_SIZE_CAPTION)
            .style(|_theme| text::Style {
                color: Some(
                    iced::Color::parse(label_color)
                        .unwrap_or_else(|| iced::Color::from_rgb8(0xFC, 0xFC, 0xFC)),
                ),
            });

        let chevron = text("▼").size(10).style(|_theme| text::Style {
            color: Some(
                iced::Color::parse(chevron_color)
                    .unwrap_or_else(|| iced::Color::from_rgb8(0x8C, 0x8D, 0x8F)),
            ),
        });

        let header_content = iced::widget::row![header, chevron]
            .spacing(SPACE_8)
            .align_y(iced::Alignment::Center);

        let header_btn = button(header_content)
            .on_press(DropdownMessage::Toggle)
            .padding(SPACE_12)
            .width(Length::Fill)
            .style(|_theme, _status| button::Style {
                background: Some(iced::Background::Color(
                    iced::Color::parse(BG_SURFACE)
                        .unwrap_or_else(|| iced::Color::from_rgb8(0x1C, 0x1C, 0x1D)),
                )),
                border: iced::Border {
                    radius: RADIUS_8.into(),
                    width: 1.0,
                    color: iced::Color::parse(BORDER_DEFAULT)
                        .unwrap_or_else(|| iced::Color::from_rgb8(0x2E, 0x2F, 0x31)),
                },
                ..Default::default()
            });

        if self.is_open {
            let mut items: Vec<Element<'_, DropdownMessage>> = Vec::new();

            if self.searchable {
                let search_input = text_input("Search...", &self.search_query)
                    .on_input(DropdownMessage::Search)
                    .padding(SPACE_8)
                    .size(FONT_SIZE_CAPTION)
                    .width(Length::Fill);

                items.push(container(search_input).padding(SPACE_8).into());
            }

            let filtered = self.filtered_options();
            for (idx, (original_index, item)) in filtered.iter().enumerate() {
                let is_focused = idx == self.focused_index;
                let is_selected = self.selected == Some(*original_index);

                let label_color = if item.disabled {
                    TEXT_SECONDARY
                } else {
                    TEXT_PRIMARY
                };

                let bg = if is_selected || is_focused {
                    iced::Color::parse(BG_ELEVATED)
                        .unwrap_or_else(|| iced::Color::from_rgb8(0x25, 0x26, 0x28))
                } else {
                    iced::Color::TRANSPARENT
                };

                let display_label = if item.disabled {
                    format!("{} (disabled)", &item.label)
                } else {
                    item.label.clone()
                };

                let item_text = text(display_label)
                    .size(FONT_SIZE_CAPTION)
                    .style(move |_theme| text::Style {
                        color: Some(
                            iced::Color::parse(label_color)
                                .unwrap_or_else(|| iced::Color::from_rgb8(0xFC, 0xFC, 0xFC)),
                        ),
                    });

                let original_idx = *original_index;

                let item_btn = if item.disabled {
                    button(item_text)
                        .padding(SPACE_12)
                        .style(move |_theme, _status| button::Style {
                            background: Some(iced::Background::Color(bg)),
                            border: iced::Border {
                                radius: RADIUS_8.into(),
                                width: 0.0,
                                color: iced::Color::TRANSPARENT,
                            },
                            ..Default::default()
                        })
                } else {
                    button(item_text)
                        .on_press(DropdownMessage::Select(original_idx))
                        .padding(SPACE_12)
                        .style(move |_theme, _status| button::Style {
                            background: Some(iced::Background::Color(bg)),
                            border: iced::Border {
                                radius: RADIUS_8.into(),
                                width: 0.0,
                                color: iced::Color::TRANSPARENT,
                            },
                            ..Default::default()
                        })
                };

                items.push(
                    container(item_btn)
                        .height(Length::Fixed(DROPDOWN_ITEM_HEIGHT))
                        .width(Length::Fill)
                        .into(),
                );
            }

            let list = container(scrollable(column(items).spacing(2)))
                .height(Length::Fixed(300.0))
                .width(Length::Fill);

            container(column![header_btn, list].spacing(2))
                .padding(SPACE_8)
                .style(|_theme| container::Style {
                    background: Some(iced::Background::Color(
                        iced::Color::parse(BG_SURFACE)
                            .unwrap_or_else(|| iced::Color::from_rgb8(0x1C, 0x1C, 0x1D)),
                    )),
                    border: iced::Border {
                        radius: RADIUS_8.into(),
                        width: 1.0,
                        color: iced::Color::parse(BORDER_DEFAULT)
                            .unwrap_or_else(|| iced::Color::from_rgb8(0x2E, 0x2F, 0x31)),
                    },
                    ..Default::default()
                })
                .into()
        } else {
            container(header_btn)
                .padding(SPACE_8)
                .style(|_theme| container::Style {
                    background: Some(iced::Background::Color(
                        iced::Color::parse(BG_SURFACE)
                            .unwrap_or_else(|| iced::Color::from_rgb8(0x1C, 0x1C, 0x1D)),
                    )),
                    border: iced::Border {
                        radius: RADIUS_8.into(),
                        width: 1.0,
                        color: iced::Color::parse(BORDER_DEFAULT)
                            .unwrap_or_else(|| iced::Color::from_rgb8(0x2E, 0x2F, 0x31)),
                    },
                    ..Default::default()
                })
                .into()
        }
    }
}

impl Default for Dropdown {
    fn default() -> Self {
        Self::new(Vec::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dropdown_item_new() {
        let item = DropdownItem::new("Build", "build");
        assert_eq!(item.label, "Build");
        assert_eq!(item.value, "build");
        assert!(!item.disabled);
    }

    #[test]
    fn test_dropdown_item_disabled() {
        let item = DropdownItem::new("Build", "build").disabled();
        assert!(item.disabled);
    }

    #[test]
    fn test_dropdown_item_icon() {
        let item = DropdownItem::new("Build", "build").icon("folder");
        assert_eq!(item.icon, Some("folder".to_string()));
    }

    #[test]
    fn test_dropdown_new() {
        let dropdown = Dropdown::new(vec![
            DropdownItem::new("Option 1", "opt1"),
            DropdownItem::new("Option 2", "opt2"),
        ]);
        assert_eq!(dropdown.options.len(), 2);
        assert!(dropdown.selected.is_none());
        assert!(!dropdown.is_open);
        assert!(!dropdown.searchable);
    }

    #[test]
    fn test_dropdown_searchable() {
        let dropdown = Dropdown::new(vec![]).searchable();
        assert!(dropdown.searchable);
    }

    #[test]
    fn test_dropdown_toggle() {
        let mut dropdown = Dropdown::default();
        assert!(!dropdown.is_open);
        dropdown.update(DropdownMessage::Toggle);
        assert!(dropdown.is_open);
        dropdown.update(DropdownMessage::Toggle);
        assert!(!dropdown.is_open);
    }

    #[test]
    fn test_dropdown_select() {
        let mut dropdown = Dropdown::new(vec![
            DropdownItem::new("Option 1", "opt1"),
            DropdownItem::new("Option 2", "opt2"),
        ]);
        dropdown.update(DropdownMessage::Select(0));
        assert_eq!(dropdown.selected, Some(0));
        assert!(!dropdown.is_open);
        assert!(dropdown.selected_item().is_some());
        assert_eq!(dropdown.selected_item().unwrap().label, "Option 1");
    }

    #[test]
    fn test_dropdown_disabled_item_not_selectable() {
        let mut dropdown = Dropdown::new(vec![
            DropdownItem::new("Option 1", "opt1").disabled(),
            DropdownItem::new("Option 2", "opt2"),
        ]);
        dropdown.is_open = true;
        dropdown.update(DropdownMessage::Select(0));
        assert!(dropdown.selected.is_none());
        assert!(dropdown.is_open);
    }

    #[test]
    fn test_dropdown_close() {
        let mut dropdown = Dropdown::new(vec![]);
        dropdown.is_open = true;
        dropdown.update(DropdownMessage::Close);
        assert!(!dropdown.is_open);
    }

    #[test]
    fn test_dropdown_search() {
        let mut dropdown = Dropdown::new(vec![
            DropdownItem::new("Build", "build"),
            DropdownItem::new("Plan", "plan"),
            DropdownItem::new("Review", "review"),
        ])
        .searchable();

        dropdown.update(DropdownMessage::Search("bu".to_string()));
        assert_eq!(dropdown.search_query, "bu");

        let filtered = dropdown.filtered_options();
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].1.label, "Build");
    }

    #[test]
    fn test_dropdown_search_case_insensitive() {
        let mut dropdown = Dropdown::new(vec![
            DropdownItem::new("Build", "build"),
            DropdownItem::new("Plan", "plan"),
        ])
        .searchable();

        dropdown.update(DropdownMessage::Search("BUILD".to_string()));
        let filtered = dropdown.filtered_options();
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].1.label, "Build");
    }

    #[test]
    fn test_dropdown_navigate_up() {
        let mut dropdown = Dropdown::new(vec![
            DropdownItem::new("Option 1", "opt1"),
            DropdownItem::new("Option 2", "opt2"),
        ]);
        dropdown.is_open = true;
        dropdown.focused_index = 1;

        dropdown.update(DropdownMessage::NavigateUp);
        assert_eq!(dropdown.focused_index, 0);
    }

    #[test]
    fn test_dropdown_navigate_up_at_top() {
        let mut dropdown = Dropdown::new(vec![]);
        dropdown.is_open = true;
        dropdown.focused_index = 0;

        dropdown.update(DropdownMessage::NavigateUp);
        assert_eq!(dropdown.focused_index, 0);
    }

    #[test]
    fn test_dropdown_navigate_down() {
        let mut dropdown = Dropdown::new(vec![
            DropdownItem::new("Option 1", "opt1"),
            DropdownItem::new("Option 2", "opt2"),
        ]);
        dropdown.is_open = true;
        dropdown.focused_index = 0;

        dropdown.update(DropdownMessage::NavigateDown);
        assert_eq!(dropdown.focused_index, 1);
    }

    #[test]
    fn test_dropdown_navigate_down_at_bottom() {
        let mut dropdown = Dropdown::new(vec![
            DropdownItem::new("Option 1", "opt1"),
            DropdownItem::new("Option 2", "opt2"),
        ]);
        dropdown.is_open = true;
        dropdown.focused_index = 1;

        dropdown.update(DropdownMessage::NavigateDown);
        assert_eq!(dropdown.focused_index, 1);
    }

    #[test]
    fn test_dropdown_confirm_selection() {
        let mut dropdown = Dropdown::new(vec![
            DropdownItem::new("Option 1", "opt1"),
            DropdownItem::new("Option 2", "opt2"),
        ]);
        dropdown.is_open = true;
        dropdown.focused_index = 1;

        let result = dropdown.update(DropdownMessage::ConfirmSelection);
        assert_eq!(result, Some(1));
        assert_eq!(dropdown.selected, Some(1));
        assert!(!dropdown.is_open);
    }

    #[test]
    fn test_dropdown_confirm_disabled_item() {
        let mut dropdown = Dropdown::new(vec![
            DropdownItem::new("Option 1", "opt1").disabled(),
            DropdownItem::new("Option 2", "opt2"),
        ]);
        dropdown.is_open = true;
        dropdown.focused_index = 0;

        let result = dropdown.update(DropdownMessage::ConfirmSelection);
        assert_eq!(result, None);
        assert!(dropdown.selected.is_none());
    }

    #[test]
    fn test_dropdown_set_selected() {
        let mut dropdown = Dropdown::new(vec![
            DropdownItem::new("Option 1", "opt1"),
            DropdownItem::new("Option 2", "opt2"),
        ]);
        dropdown.set_selected(Some(1));
        assert_eq!(dropdown.selected, Some(1));
    }

    #[test]
    fn test_dropdown_item_height_matches_figma() {
        assert_eq!(
            DROPDOWN_ITEM_HEIGHT, 36.0,
            "Dropdown item height must be 36px from Figma"
        );
    }

    #[test]
    fn test_dropdown_view() {
        let dropdown = Dropdown::new(vec![DropdownItem::new("Option 1", "opt1")]);
        let _view = dropdown.view();
    }

    #[test]
    fn test_dropdown_view_open() {
        let mut dropdown = Dropdown::new(vec![DropdownItem::new("Option 1", "opt1")]);
        dropdown.is_open = true;
        let _view = dropdown.view();
    }

    #[test]
    fn test_dropdown_view_with_search() {
        let dropdown = Dropdown::new(vec![DropdownItem::new("Option 1", "opt1")]).searchable();
        let _view = dropdown.view();
    }

    #[test]
    fn test_dropdown_default() {
        let dropdown = Dropdown::default();
        assert!(dropdown.options.is_empty());
        assert!(dropdown.selected.is_none());
    }
}
