use iced::widget::{column, container};
use iced::{Element, Length};

use super::item::SidebarItem;
use crate::theme::tokens::{
    BG_PRIMARY, BORDER_DEFAULT, RADIUS_8, SIDEBAR_CONTAINER_HEIGHT, SIDEBAR_CONTAINER_WIDTH,
    SIDEBAR_ITEM_SPACING,
};

pub struct SidebarContainer {
    items: Vec<SidebarItem>,
}

impl SidebarContainer {
    pub fn new() -> Self {
        Self {
            items: vec![
                SidebarItem::new('🏠', "Home").selected(),
                SidebarItem::new('📁', "Folder"),
                SidebarItem::new('🔍', "Search"),
                SidebarItem::new('🔀', "Git"),
                SidebarItem::new('▶', "Play"),
                SidebarItem::new('🔌', "Plugins"),
                SidebarItem::new('👥', "Users"),
                SidebarItem::new('⊞', "Grid"),
                SidebarItem::new('📖', "Book"),
                SidebarItem::new('🗺', "Map"),
                SidebarItem::new('🖌', "Brush"),
                SidebarItem::new('👤', "Account"),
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
            .align_x(iced::Alignment::Center)
            .style(|_theme| container::Style {
                background: Some(iced::Background::Color(
                    iced::Color::parse(BG_PRIMARY)
                        .unwrap_or_else(|| iced::Color::from_rgb8(0x14, 0x14, 0x15)),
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
        assert_eq!(SIDEBAR_CONTAINER_WIDTH, 32, "Sidebar width must be 32px");
        assert_eq!(
            SIDEBAR_CONTAINER_HEIGHT, 472,
            "Sidebar height must be 472px"
        );
    }

    #[test]
    fn test_sidebar_container_view() {
        let container = SidebarContainer::new();
        let _view: Element<'_, ()> = container.view();
    }
}
