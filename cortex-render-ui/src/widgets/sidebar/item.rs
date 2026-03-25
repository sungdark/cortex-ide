use iced::widget::{button, container};
use iced::{Element, Length};

use super::icon::SidebarIcon;
use crate::theme::tokens::SIDEBAR_ITEM_SIZE;

#[derive(Debug, Clone)]
pub struct SidebarItem {
    icon: SidebarIcon,
    tooltip: String,
}

impl SidebarItem {
    pub fn new(icon: char, tooltip: impl Into<String>) -> Self {
        Self {
            icon: SidebarIcon::new(icon),
            tooltip: tooltip.into(),
        }
    }

    pub fn selected(mut self) -> Self {
        self.icon = self.icon.selected();
        self
    }

    pub fn view<Message: Clone + 'static>(&self) -> Element<'_, Message> {
        container(
            button(self.icon.view())
                .padding(0)
                .style(|_theme, _status| button::Style {
                    background: None,
                    ..Default::default()
                }),
        )
        .width(Length::Fixed(SIDEBAR_ITEM_SIZE as f32))
        .height(Length::Fixed(SIDEBAR_ITEM_SIZE as f32))
        .align_x(iced::alignment::Horizontal::Center)
        .align_y(iced::alignment::Vertical::Center)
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
    fn test_sidebar_item_new() {
        let item = SidebarItem::new('📁', "Files");
        assert_eq!(item.tooltip, "Files");
    }

    #[test]
    fn test_sidebar_item_view() {
        let item = SidebarItem::new('📁', "Files");
        let _view: Element<'_, ()> = item.view();
    }
}
