use iced::widget::{column, container};
use iced::{Element, Length};

use super::icons_svg::IconName;
use super::item::SidebarItem;
use crate::theme::tokens::{
    BG_SURFACE, BORDER_HOVER, RADIUS_12, SIDEBAR_CONTAINER_HEIGHT, SIDEBAR_CONTAINER_WIDTH,
    SIDEBAR_ITEM_SPACING,
};

pub struct SidebarContainer {
    items: Vec<SidebarItem>,
}

impl SidebarContainer {
    pub fn new() -> Self {
        Self {
            items: vec![
                SidebarItem::new(IconName::Home, "Home").selected(),
                SidebarItem::new(IconName::Folder, "Folder"),
                SidebarItem::new(IconName::Search, "Search"),
                SidebarItem::new(IconName::Git, "Git"),
                SidebarItem::new(IconName::Play, "Play"),
                SidebarItem::new(IconName::Plugins, "Plugins"),
                SidebarItem::new(IconName::Users, "Users"),
                SidebarItem::new(IconName::Grid, "Grid"),
                SidebarItem::new(IconName::Book, "Book"),
                SidebarItem::new(IconName::Map, "Map"),
                SidebarItem::new(IconName::Brush, "Brush"),
                SidebarItem::new(IconName::Account, "Account"),
            ],
        }
    }

    pub fn view<Message: Clone + 'static>(&self) -> Element<'_, Message> {
        let items: Vec<Element<'_, Message>> = self.items.iter().map(|item| item.view()).collect();

        let content = column(items)
            .spacing(SIDEBAR_ITEM_SPACING)
            .align_x(iced::Alignment::Center);

        container(content)
            .width(Length::Fixed(SIDEBAR_CONTAINER_WIDTH as f32))
            .height(Length::Fixed(SIDEBAR_CONTAINER_HEIGHT as f32))
            .padding(4.0)
            .align_x(iced::Alignment::Center)
            .style(|_theme| container::Style {
                background: Some(iced::Background::Color(
                    iced::Color::parse(BG_SURFACE)
                        .unwrap_or_else(|| iced::Color::from_rgb8(0x1C, 0x1C, 0x1D)),
                )),
                border: iced::Border {
                    radius: RADIUS_12.into(),
                    width: 1.0,
                    color: iced::Color::parse(BORDER_HOVER)
                        .unwrap_or_else(|| iced::Color::from_rgb8(0x3C, 0x3D, 0x40)),
                },
                ..Default::default()
            })
            .into()
    }
}

impl Default for SidebarContainer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sidebar_container_new() {
        let container = SidebarContainer::new();
        assert_eq!(container.items.len(), 12);
    }

    #[test]
    fn test_sidebar_container_dimensions() {
        assert_eq!(SIDEBAR_CONTAINER_WIDTH, 40, "Sidebar width must be 40px");
        assert_eq!(
            SIDEBAR_CONTAINER_HEIGHT, 480,
            "Sidebar height must be 480px"
        );
    }

    #[test]
    fn test_sidebar_container_view() {
        let container = SidebarContainer::new();
        let _view: Element<'_, ()> = container.view();
    }
}
