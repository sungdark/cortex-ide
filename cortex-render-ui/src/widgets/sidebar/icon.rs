use iced::widget::{container, svg};
use iced::{Element, Length};

use super::icons_svg::IconName;
use crate::theme::tokens::{ICON_DEFAULT, ICON_SELECTED, SIDEBAR_ICON_SIZE, SIDEBAR_ITEM_SIZE};

#[derive(Debug, Clone)]
pub struct SidebarIcon {
    icon: IconName,
    selected: bool,
}

impl SidebarIcon {
    pub fn new(icon: IconName) -> Self {
        Self {
            icon,
            selected: false,
        }
    }

    pub fn selected(mut self) -> Self {
        self.selected = true;
        self
    }

    pub fn is_selected(&self) -> bool {
        self.selected
    }

    pub fn view<Message: Clone + 'static>(&self) -> Element<'_, Message> {
        let color = if self.selected {
            ICON_SELECTED
        } else {
            ICON_DEFAULT
        };

        let svg_handle = svg::Handle::from_memory(
            self.icon
                .svg()
                .replace("currentColor", color)
                .as_bytes()
                .to_vec(),
        );

        container(
            svg(svg_handle)
                .width(Length::Fixed(SIDEBAR_ICON_SIZE as f32))
                .height(Length::Fixed(SIDEBAR_ICON_SIZE as f32)),
        )
        .width(Length::Fixed(SIDEBAR_ITEM_SIZE as f32))
        .height(Length::Fixed(SIDEBAR_ITEM_SIZE as f32))
        .align_x(iced::Alignment::Center)
        .align_y(iced::Alignment::Center)
        .style(|_theme| container::Style {
            ..Default::default()
        })
        .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sidebar_icon_new() {
        let icon = SidebarIcon::new(IconName::Folder);
        assert!(!icon.selected);
    }

    #[test]
    fn test_sidebar_icon_selected() {
        let icon = SidebarIcon::new(IconName::Folder).selected();
        assert!(icon.selected);
    }

    #[test]
    fn test_sidebar_icon_view() {
        let icon = SidebarIcon::new(IconName::Folder);
        let _view: Element<'_, ()> = icon.view();
    }
}
