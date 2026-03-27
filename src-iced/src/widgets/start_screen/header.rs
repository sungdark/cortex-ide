//! Header bar for Start Screen (48px height, Figma Node 1958:31518).

use std::sync::LazyLock;

use super::dimensions::*;
use crate::fonts::FONT_FIGTREE;
use crate::icons::CORTEX_LOGO;
use crate::icons::header::{
    CHEVRON_DOWN, CLOSE_16, COPY_16, LAYOUT_FULLSCREEN, LAYOUT_PANEL, LAYOUT_SPLIT, MINIMIZE_16,
};
use crate::theme::tokens::{
    BG_ELEVATED, BG_SURFACE, BORDER_DEFAULT, HOVER_BG, ICON_DEFAULT, RADIUS_4, RADIUS_8, RADIUS_12,
    SPACE_4, SPACE_12, TEXT_PRIMARY, TEXT_SECONDARY, parse_color,
};

use iced::widget::{Space, button, column, container, image, mouse_area, row, svg, text};
use iced::{Alignment, Background, Border, Color, Element, Length, Theme};

static CHEVRON_DOWN_HANDLE: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(CHEVRON_DOWN.as_bytes().to_vec()));

static MINIMIZE_HANDLE: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(MINIMIZE_16.as_bytes().to_vec()));

static COPY_HANDLE: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(COPY_16.as_bytes().to_vec()));

static CLOSE_HANDLE: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(CLOSE_16.as_bytes().to_vec()));

static LAYOUT_PANEL_HANDLE: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(LAYOUT_PANEL.as_bytes().to_vec()));

static LAYOUT_SPLIT_HANDLE: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(LAYOUT_SPLIT.as_bytes().to_vec()));

static LAYOUT_FULLSCREEN_HANDLE: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(LAYOUT_FULLSCREEN.as_bytes().to_vec()));

static CORTEX_LOGO_HANDLE: LazyLock<image::Handle> =
    LazyLock::new(|| image::Handle::from_bytes(CORTEX_LOGO.to_vec()));

/// Menu items for the header navigation
pub const MENU_ITEMS: [&str; 10] = [
    "File",
    "Edit",
    "Selection",
    "View",
    "Go",
    "Terminal",
    "Run",
    "Git",
    "Developer",
    "Help",
];

/// Layout toggle icons in order
const LAYOUT_ICONS: [&str; 3] = [LAYOUT_PANEL, LAYOUT_SPLIT, LAYOUT_FULLSCREEN];

/// Dropdown menu content for each menu item (parallel to MENU_ITEMS)
const MENU_DROPDOWNS: [&[&str]; 10] = [
    &[
        "New File",
        "New Window",
        "Open...",
        "Open Recent",
        "Save",
        "Save As...",
        "Exit",
    ],
    &["Undo", "Redo", "Cut", "Copy", "Paste", "Select All"],
    &[
        "Expand Selection",
        "Shrink Selection",
        "Add Cursor Above",
        "Add Cursor Below",
    ],
    &[
        "Command Palette",
        "Toggle Sidebar",
        "Toggle Terminal",
        "Toggle Status Bar",
    ],
    &[
        "Go to File...",
        "Go to Line...",
        "Go to Symbol...",
        "Go to Definition",
    ],
    &[
        "New Terminal",
        "Split Terminal",
        "Run Task...",
        "Run Build Task",
    ],
    &["Run", "Stop", "Restart", "Configure"],
    &["Commit", "Push", "Pull", "Clone", "Branch", "View History"],
    &["Developer Tools", "Reload Window", "Toggle DevTools"],
    &[
        "Documentation",
        "Keyboard Shortcuts",
        "About",
        "Report Issue",
    ],
];

#[derive(Debug, Clone, Default)]
pub struct StartHeader {
    hovered_menu: Option<usize>,
    hovered_layout: Option<usize>,
    active_dropdown: Option<usize>,
    hovering_dropdown: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartHeaderMessage {
    VibeClicked,
    IdeClicked,
    OpenFileClicked,
    MenuClicked(usize),
    MenuItemClicked {
        menu_index: usize,
        item_index: usize,
    },
    DropdownClosed,
    MinimizeClicked,
    MaximizeClicked,
    CloseClicked,
    DragWindow,
    MenuHovered(usize),
    MenuUnhovered,
    LayoutToggled(usize),
    LayoutHovered(usize),
    LayoutUnhovered,
    DropdownEntered,
    DropdownExited,
}

impl StartHeader {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn update(&mut self, message: StartHeaderMessage) {
        match message {
            StartHeaderMessage::MenuHovered(index) => {
                self.hovered_menu = Some(index);
                self.active_dropdown = Some(index); // Open dropdown on hover
            }
            StartHeaderMessage::MenuUnhovered => {
                self.hovered_menu = None;
                if !self.hovering_dropdown {
                    self.active_dropdown = None;
                }
            }
            StartHeaderMessage::LayoutHovered(index) => {
                self.hovered_layout = Some(index);
            }
            StartHeaderMessage::LayoutUnhovered => {
                self.hovered_layout = None;
            }
            StartHeaderMessage::DropdownEntered => {
                self.hovering_dropdown = true;
            }
            StartHeaderMessage::DropdownExited => {
                self.hovering_dropdown = false;
                if self.hovered_menu.is_none() {
                    self.active_dropdown = None;
                }
            }
            StartHeaderMessage::MenuClicked(index) => {
                self.active_dropdown = if self.active_dropdown == Some(index) {
                    None
                } else {
                    Some(index)
                };
            }
            StartHeaderMessage::DropdownClosed => {
                self.active_dropdown = None;
            }
            StartHeaderMessage::MenuItemClicked { .. } => {
                self.active_dropdown = None;
            }
            _ => {}
        }
    }

    pub fn active_dropdown(&self) -> Option<usize> {
        self.active_dropdown
    }

    pub fn hovering_dropdown(&self) -> bool {
        self.hovering_dropdown
    }

    /// Calculate the x-offset (from left edge) for a menu item at the given index.
    /// This accounts for: logo + breadcrumb + open file button + menu items before index.
    pub fn menu_item_offset(menu_index: usize) -> f32 {
        use crate::theme::tokens::SPACE_12;

        let base_offset: f32 = SPACE_12
            + LOGO_SIZE
            + SPACE_12
            + TAB_CONTAINER_WIDTH
            + SPACE_12
            + OPEN_FILE_BUTTON_WIDTH
            + SPACE_12;

        let mut menu_offset = 0.0;
        for (i, item) in MENU_ITEMS.iter().enumerate() {
            if i >= menu_index {
                break;
            }
            let text_width = item.len() as f32 * 7.5;
            let item_width = text_width + MENU_ITEM_PADDING_H * 2.0;
            menu_offset += item_width + MENU_ITEM_GAP;
        }

        base_offset + menu_offset
    }

    pub fn view_dropdown(menu_index: usize) -> Element<'static, StartHeaderMessage> {
        let items = MENU_DROPDOWNS.get(menu_index).unwrap_or(&(&[] as &[&str]));

        let mut menu_column = column![].spacing(2);

        for (item_index, item) in items.iter().enumerate() {
            let item_text = text(*item)
                .font(FONT_FIGTREE)
                .size(13)
                .style(|_theme: &Theme| text::Style {
                    color: Some(parse_color(TEXT_PRIMARY)),
                });

            let item_btn = button(item_text)
                .on_press(StartHeaderMessage::MenuItemClicked {
                    menu_index,
                    item_index,
                })
                .style(|_theme: &Theme, status: button::Status| {
                    let bg = match status {
                        button::Status::Hovered => parse_color(BG_ELEVATED),
                        _ => Color::TRANSPARENT,
                    };
                    button::Style {
                        background: Some(Background::Color(bg)),
                        border: Border {
                            radius: 4.0.into(),
                            width: 0.0,
                            color: Color::TRANSPARENT,
                        },
                        ..Default::default()
                    }
                })
                .padding([6, 12])
                .width(Length::Fill);

            menu_column = menu_column.push(item_btn);
        }

        container(menu_column)
            .width(Length::Fixed(180.0))
            .padding(4)
            .style(|_theme: &Theme| container::Style {
                background: Some(Background::Color(parse_color(BG_SURFACE))),
                border: Border {
                    radius: 8.0.into(),
                    width: 1.0,
                    color: parse_color(BORDER_DEFAULT),
                },
                ..Default::default()
            })
            .into()
    }

    pub fn view(&self) -> Element<'_, StartHeaderMessage> {
        let left_section = self.view_left_section();
        let right_section = self.view_right_section();

        let drag_region = mouse_area(Space::new().width(Length::Fill).height(Length::Fill))
            .on_press(StartHeaderMessage::DragWindow)
            .on_double_click(StartHeaderMessage::MaximizeClicked);

        row![left_section, drag_region, right_section,]
            .spacing(0.0)
            .align_y(Alignment::Center)
            .width(Length::Fill)
            .height(Length::Fixed(HEADER_HEIGHT as f32))
            .padding(
                iced::Padding::new(0.0)
                    .left(SPACE_12 as f32)
                    .right(SPACE_12 as f32),
            )
            .into()
    }

    fn view_left_section(&self) -> Element<'_, StartHeaderMessage> {
        let logo = self.view_logo();
        let breadcrumb = self.view_breadcrumb();
        let open_file_btn = self.view_open_file_button();
        let menu_bar = self.view_menu_bar();

        row![logo, breadcrumb, open_file_btn, menu_bar]
            .spacing(SPACE_12)
            .align_y(Alignment::Center)
            .into()
    }

    fn view_menu_bar(&self) -> Element<'_, StartHeaderMessage> {
        let mut menu_row = row![].spacing(SPACE_4).align_y(Alignment::Center);

        for (index, menu_item) in MENU_ITEMS.iter().enumerate() {
            let is_hovered = self.hovered_menu == Some(index);
            let is_active = self.active_dropdown == Some(index);

            let item_text = text(*menu_item)
                .font(FONT_FIGTREE)
                .size(13)
                .style(|_theme: &Theme| text::Style {
                    color: Some(parse_color(TEXT_SECONDARY)),
                });

            let item_container = container(item_text)
                .padding([MENU_ITEM_PADDING_V as f32, MENU_ITEM_PADDING_H as f32])
                .style(move |_theme: &Theme| container::Style {
                    background: if is_hovered || is_active {
                        Some(Background::Color(parse_color(BG_ELEVATED)))
                    } else {
                        None
                    },
                    border: Border {
                        radius: 4.0.into(),
                        width: 0.0,
                        color: Color::TRANSPARENT,
                    },
                    ..Default::default()
                })
                .align_x(iced::alignment::Horizontal::Center)
                .align_y(iced::alignment::Vertical::Center);

            let menu_element = mouse_area(item_container)
                .on_enter(StartHeaderMessage::MenuHovered(index))
                .on_exit(StartHeaderMessage::MenuUnhovered)
                .on_press(StartHeaderMessage::MenuClicked(index));

            menu_row = menu_row.push(menu_element);
        }

        menu_row.into()
    }

    fn view_logo(&self) -> Element<'_, StartHeaderMessage> {
        let logo_img = image(CORTEX_LOGO_HANDLE.clone())
            .width(Length::Fixed(20.0))
            .height(Length::Fixed(20.0));

        container(logo_img)
            .width(Length::Fixed(LOGO_SIZE as f32))
            .height(Length::Fixed(LOGO_SIZE as f32))
            .style(|_theme: &Theme| container::Style {
                background: Some(Background::Color(parse_color(BG_SURFACE))),
                border: Border {
                    radius: RADIUS_12.into(),
                    width: 1.0,
                    color: parse_color(BORDER_DEFAULT),
                },
                ..Default::default()
            })
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Center)
            .into()
    }

    fn view_breadcrumb(&self) -> Element<'_, StartHeaderMessage> {
        let vibe_text = text("Vibe ")
            .font(FONT_FIGTREE)
            .size(13)
            .style(|_theme: &Theme| text::Style {
                color: Some(parse_color(TEXT_SECONDARY)),
            });

        let ide_text = text("IDE")
            .font(FONT_FIGTREE)
            .size(13)
            .style(|_theme: &Theme| text::Style {
                color: Some(parse_color(TEXT_PRIMARY)),
            });

        let content = row![vibe_text, ide_text]
            .spacing(SPACE_4)
            .align_y(Alignment::Center);

        container(content)
            .width(Length::Fixed(TAB_CONTAINER_WIDTH as f32))
            .height(Length::Fixed(32.0))
            .style(|_theme: &Theme| container::Style {
                background: Some(Background::Color(parse_color(BG_SURFACE))),
                border: Border {
                    radius: RADIUS_8.into(),
                    width: 1.0,
                    color: parse_color(BORDER_DEFAULT),
                },
                ..Default::default()
            })
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Center)
            .into()
    }

    fn view_open_file_button(&self) -> Element<'_, StartHeaderMessage> {
        let btn_text = text("Open File")
            .font(FONT_FIGTREE)
            .size(13.0)
            .style(|_theme: &Theme| text::Style {
                color: Some(parse_color(TEXT_PRIMARY)),
            });
        let chevron_svg = svg::Svg::new(CHEVRON_DOWN_HANDLE.clone())
            .width(Length::Fixed(12.0))
            .height(Length::Fixed(12.0))
            .style(|_theme: &Theme, _status: svg::Status| svg::Style {
                color: Some(parse_color(TEXT_SECONDARY)),
            });
        let content = row![btn_text, chevron_svg]
            .spacing(4)
            .align_y(Alignment::Center);

        button(content)
            .on_press(StartHeaderMessage::OpenFileClicked)
            .style(|_theme: &Theme, _status: button::Status| button::Style {
                background: Some(Background::Color(parse_color(BG_SURFACE))),
                border: Border {
                    radius: RADIUS_8.into(),
                    width: 1.0,
                    color: parse_color(BORDER_DEFAULT),
                },
                ..Default::default()
            })
            .padding([8, 12])
            .width(Length::Fixed(OPEN_FILE_BUTTON_WIDTH as f32))
            .height(Length::Fixed(32.0))
            .into()
    }

    fn view_right_section(&self) -> Element<'_, StartHeaderMessage> {
        let layout_toggles = self.view_layout_toggles();
        let window_controls = self.view_window_controls();

        row![layout_toggles, window_controls]
            .spacing(SPACE_12)
            .align_y(Alignment::Center)
            .into()
    }

    fn view_layout_toggles(&self) -> Element<'_, StartHeaderMessage> {
        let mut toggle_row = row![].spacing(SPACE_4).align_y(Alignment::Center);

        for (index, _icon) in LAYOUT_ICONS.iter().enumerate() {
            let toggle_btn = self.view_layout_button(index);
            toggle_row = toggle_row.push(toggle_btn);
        }

        toggle_row.into()
    }

    fn view_layout_button(&self, index: usize) -> Element<'_, StartHeaderMessage> {
        let is_hovered = self.hovered_layout == Some(index);

        let handle = match index {
            0 => LAYOUT_PANEL_HANDLE.clone(),
            1 => LAYOUT_SPLIT_HANDLE.clone(),
            _ => LAYOUT_FULLSCREEN_HANDLE.clone(),
        };

        let icon = svg::Svg::new(handle)
            .width(Length::Fixed(16.0))
            .height(Length::Fixed(16.0))
            .style(|_theme: &Theme, _status: svg::Status| svg::Style {
                color: Some(parse_color(ICON_DEFAULT)),
            });

        let icon_container = container(icon)
            .width(Length::Fixed(20.0))
            .height(Length::Fixed(20.0))
            .style(move |_theme: &Theme| container::Style {
                background: if is_hovered {
                    Some(Background::Color(parse_color(BG_ELEVATED)))
                } else {
                    None
                },
                border: Border {
                    radius: RADIUS_4.into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..Default::default()
            })
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Center);

        mouse_area(icon_container)
            .on_enter(StartHeaderMessage::LayoutHovered(index))
            .on_exit(StartHeaderMessage::LayoutUnhovered)
            .on_press(StartHeaderMessage::LayoutToggled(index))
            .into()
    }

    fn view_window_controls(&self) -> Element<'_, StartHeaderMessage> {
        let minimize_icon = svg::Svg::new(MINIMIZE_HANDLE.clone())
            .width(Length::Fixed(16.0))
            .height(Length::Fixed(16.0))
            .style(|_theme: &Theme, _status: svg::Status| svg::Style {
                color: Some(parse_color(ICON_DEFAULT)),
            });

        let maximize_icon = svg::Svg::new(COPY_HANDLE.clone())
            .width(Length::Fixed(16.0))
            .height(Length::Fixed(16.0))
            .style(|_theme: &Theme, _status: svg::Status| svg::Style {
                color: Some(parse_color(ICON_DEFAULT)),
            });

        let close_icon = svg::Svg::new(CLOSE_HANDLE.clone())
            .width(Length::Fixed(16.0))
            .height(Length::Fixed(16.0))
            .style(|_theme: &Theme, _status: svg::Status| svg::Style {
                color: Some(parse_color(ICON_DEFAULT)),
            });

        row![
            button(
                container(minimize_icon)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .align_x(iced::alignment::Horizontal::Center)
                    .align_y(iced::alignment::Vertical::Center)
            )
            .on_press(StartHeaderMessage::MinimizeClicked)
            .style(|_theme: &Theme, status: button::Status| {
                let bg = match status {
                    button::Status::Hovered => parse_color(HOVER_BG),
                    _ => Color::TRANSPARENT,
                };
                button::Style {
                    background: Some(Background::Color(bg)),
                    ..Default::default()
                }
            })
            .padding(0)
            .width(Length::Fixed(WINDOW_CONTROL_WIDTH as f32))
            .height(Length::Fixed(HEADER_HEIGHT as f32)),
            button(
                container(maximize_icon)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .align_x(iced::alignment::Horizontal::Center)
                    .align_y(iced::alignment::Vertical::Center)
            )
            .on_press(StartHeaderMessage::MaximizeClicked)
            .style(|_theme: &Theme, status: button::Status| {
                let bg = match status {
                    button::Status::Hovered => parse_color(HOVER_BG),
                    _ => Color::TRANSPARENT,
                };
                button::Style {
                    background: Some(Background::Color(bg)),
                    ..Default::default()
                }
            })
            .padding(0)
            .width(Length::Fixed(WINDOW_CONTROL_WIDTH as f32))
            .height(Length::Fixed(HEADER_HEIGHT as f32)),
            button(
                container(close_icon)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .align_x(iced::alignment::Horizontal::Center)
                    .align_y(iced::alignment::Vertical::Center)
            )
            .on_press(StartHeaderMessage::CloseClicked)
            .style(|_theme: &Theme, status: button::Status| {
                let bg = match status {
                    button::Status::Hovered => parse_color(HOVER_BG),
                    _ => Color::TRANSPARENT,
                };
                button::Style {
                    background: Some(Background::Color(bg)),
                    ..Default::default()
                }
            })
            .padding(0)
            .width(Length::Fixed(WINDOW_CONTROL_WIDTH as f32))
            .height(Length::Fixed(HEADER_HEIGHT as f32)),
        ]
        .spacing(0)
        .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_height_matches_figma() {
        assert_eq!(HEADER_HEIGHT, 48.0);
    }

    #[test]
    fn header_gap_matches_figma() {
        assert_eq!(HEADER_GAP, 609.0);
    }

    #[test]
    fn start_header_view_produces_element() {
        let header = StartHeader::new();
        let _view: Element<'_, StartHeaderMessage> = header.view();
    }

    #[test]
    fn header_menu_item_count_is_10() {
        assert_eq!(MENU_ITEMS.len(), 10);
    }

    #[test]
    fn layout_icons_count_is_3() {
        assert_eq!(LAYOUT_ICONS.len(), 3);
    }

    #[test]
    fn start_header_default_has_no_hover() {
        let header = StartHeader::default();
        assert_eq!(header.hovered_menu, None);
        assert_eq!(header.hovered_layout, None);
    }

    #[test]
    fn update_sets_hovered_menu() {
        let mut header = StartHeader::new();
        header.update(StartHeaderMessage::MenuHovered(2));
        assert_eq!(header.hovered_menu, Some(2));
    }

    #[test]
    fn update_clears_hovered_menu() {
        let mut header = StartHeader::new();
        header.update(StartHeaderMessage::MenuHovered(2));
        header.update(StartHeaderMessage::MenuUnhovered);
        assert_eq!(header.hovered_menu, None);
    }

    #[test]
    fn update_sets_hovered_layout() {
        let mut header = StartHeader::new();
        header.update(StartHeaderMessage::LayoutHovered(1));
        assert_eq!(header.hovered_layout, Some(1));
    }

    #[test]
    fn update_clears_hovered_layout() {
        let mut header = StartHeader::new();
        header.update(StartHeaderMessage::LayoutHovered(1));
        header.update(StartHeaderMessage::LayoutUnhovered);
        assert_eq!(header.hovered_layout, None);
    }

    #[test]
    fn menu_hovered_opens_dropdown() {
        let mut header = StartHeader::new();
        header.update(StartHeaderMessage::MenuHovered(3));
        assert_eq!(
            header.active_dropdown,
            Some(3),
            "hovering menu should open dropdown"
        );
        assert_eq!(header.hovered_menu, Some(3));
    }

    #[test]
    fn menu_hovered_switches_dropdown() {
        let mut header = StartHeader::new();
        header.update(StartHeaderMessage::MenuHovered(2));
        assert_eq!(header.active_dropdown, Some(2));

        header.update(StartHeaderMessage::MenuHovered(5));
        assert_eq!(
            header.active_dropdown,
            Some(5),
            "hovering different menu should switch dropdown"
        );
    }

    #[test]
    fn menu_unhovered_closes_dropdown_when_not_hovering_dropdown() {
        let mut header = StartHeader::new();
        header.update(StartHeaderMessage::MenuHovered(1));
        assert_eq!(header.active_dropdown, Some(1));

        header.update(StartHeaderMessage::MenuUnhovered);
        assert_eq!(
            header.active_dropdown, None,
            "unhover should close dropdown when not hovering dropdown content"
        );
    }

    #[test]
    fn menu_unhovered_keeps_dropdown_when_hovering_dropdown() {
        let mut header = StartHeader::new();
        header.update(StartHeaderMessage::MenuHovered(1));
        header.update(StartHeaderMessage::DropdownEntered);

        header.update(StartHeaderMessage::MenuUnhovered);
        assert_eq!(
            header.active_dropdown,
            Some(1),
            "dropdown should stay open when mouse is over dropdown content"
        );
    }

    #[test]
    fn dropdown_entered_sets_flag() {
        let mut header = StartHeader::new();
        header.update(StartHeaderMessage::DropdownEntered);
        assert!(
            header.hovering_dropdown,
            "DropdownEntered should set hovering_dropdown to true"
        );
    }

    #[test]
    fn dropdown_exited_clears_flag() {
        let mut header = StartHeader::new();
        header.update(StartHeaderMessage::DropdownEntered);
        header.update(StartHeaderMessage::DropdownExited);
        assert!(
            !header.hovering_dropdown,
            "DropdownExited should set hovering_dropdown to false"
        );
    }

    #[test]
    fn dropdown_exited_closes_dropdown_when_no_menu_hover() {
        let mut header = StartHeader::new();
        header.update(StartHeaderMessage::MenuHovered(2));
        header.update(StartHeaderMessage::DropdownEntered);
        header.update(StartHeaderMessage::MenuUnhovered);

        assert_eq!(header.active_dropdown, Some(2));

        header.update(StartHeaderMessage::DropdownExited);
        assert_eq!(
            header.active_dropdown, None,
            "DropdownExited should close dropdown when not hovering menu"
        );
    }

    #[test]
    fn menu_clicked_toggles_dropdown() {
        let mut header = StartHeader::new();

        header.update(StartHeaderMessage::MenuClicked(3));
        assert_eq!(
            header.active_dropdown,
            Some(3),
            "click should open dropdown"
        );

        header.update(StartHeaderMessage::MenuClicked(3));
        assert_eq!(
            header.active_dropdown, None,
            "click again should close dropdown"
        );
    }

    #[test]
    fn dropdown_closed_clears_state() {
        let mut header = StartHeader::new();
        header.update(StartHeaderMessage::MenuHovered(4));
        assert_eq!(header.active_dropdown, Some(4));

        header.update(StartHeaderMessage::DropdownClosed);
        assert_eq!(
            header.active_dropdown, None,
            "DropdownClosed should clear active_dropdown"
        );
    }

    #[test]
    fn menu_item_clicked_closes_dropdown() {
        let mut header = StartHeader::new();
        header.update(StartHeaderMessage::MenuHovered(0));
        assert_eq!(header.active_dropdown, Some(0));

        header.update(StartHeaderMessage::MenuItemClicked {
            menu_index: 0,
            item_index: 2,
        });
        assert_eq!(
            header.active_dropdown, None,
            "clicking menu item should close dropdown"
        );
    }

    #[test]
    fn active_dropdown_accessor() {
        let mut header = StartHeader::new();
        assert_eq!(header.active_dropdown(), None);

        header.update(StartHeaderMessage::MenuHovered(5));
        assert_eq!(header.active_dropdown(), Some(5));
    }

    #[test]
    fn hovering_dropdown_accessor() {
        let header = StartHeader::new();
        assert!(!header.hovering_dropdown());

        let mut header = StartHeader::new();
        header.update(StartHeaderMessage::DropdownEntered);
        assert!(header.hovering_dropdown());
    }
}
