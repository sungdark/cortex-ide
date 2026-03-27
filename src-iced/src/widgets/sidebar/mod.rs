pub mod container;
pub mod item;

pub use container::SidebarContainer;
pub use item::{SidebarItem, SidebarItemKind, SidebarItemState};

use crate::theme::tokens::BG_SURFACE;
use iced::widget::{button, column, container as iced_container, text};
use iced::{Element, Length, Theme};

pub struct Sidebar;

impl Sidebar {
    pub fn view<Message: Clone + 'static>() -> Element<'static, Message> {
        let items = column![
            Sidebar::item("Files"),
            Sidebar::item("Search"),
            Sidebar::item("Source Control"),
            Sidebar::item("Extensions"),
        ]
        .spacing(2);

        iced_container(items)
            .padding(4)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_theme: &Theme| iced_container::Style {
                background: Some(iced::Background::Color(crate::theme::tokens::parse_color(
                    BG_SURFACE,
                ))),
                border: iced::Border {
                    radius: iced::border::Radius::default(),
                    width: 0.0,
                    color: iced::Color::TRANSPARENT,
                },
                ..Default::default()
            })
            .into()
    }

    fn item<Message: Clone + 'static>(label: &'static str) -> Element<'static, Message> {
        iced_container(button(text(label).size(12)))
            .padding([8, 12])
            .width(Length::Fill)
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sidebar_view() {
        let _view: Element<'static, ()> = Sidebar::view();
    }
}
