use iced::widget::{container, text};
use iced::{Element, Length};

use crate::theme::tokens::{ICON_DEFAULT, ICON_SELECTED, SIDEBAR_ITEM_SIZE};

#[derive(Debug, Clone)]
pub struct SidebarIcon {
    icon: char,
    selected: bool,
}

impl SidebarIcon {
    pub fn new(icon: char) -> Self {
        Self {
            icon,
            selected: false,
        }
    }

    pub fn selected(mut self) -> Self {
        self.selected = true;
        self
    }

    pub fn view<Message: Clone + 'static>(&self) -> Element<'_, Message> {
        let color = if self.selected {
            ICON_SELECTED
        } else {
            ICON_DEFAULT
        };

        container(text(self.icon).size(18 as f32).style(move |_theme| {
            text::Style {
                color: Some(
                    iced::Color::parse(color)
                        .unwrap_or_else(|| iced::Color::from_rgb8(0x8C, 0x8D, 0x8F)),
                ),
            }
        }))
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
        let icon = SidebarIcon::new('📁');
        assert!(!icon.selected);
    }

    #[test]
    fn test_sidebar_icon_selected() {
        let icon = SidebarIcon::new('📁').selected();
        assert!(icon.selected);
    }

    #[test]
    fn test_sidebar_icon_view() {
        let icon = SidebarIcon::new('📁');
        let _view: Element<'_, ()> = icon.view();
    }
}
