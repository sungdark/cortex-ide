use iced::widget::{button, container};
use iced::{Background, Color, Element, Length};

use super::icon::SidebarIcon;
use super::icons_svg::IconName;
use crate::theme::tokens::{BG_ELEVATED, RADIUS_6, SIDEBAR_ITEM_SIZE};

#[derive(Debug, Clone)]
pub struct SidebarItem {
    icon: SidebarIcon,
    tooltip: String,
}

impl SidebarItem {
    pub fn new(icon: IconName, tooltip: impl Into<String>) -> Self {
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
        let is_selected = self.icon.is_selected();

        container(
            button(self.icon.view())
                .padding(0)
                .style(move |_theme, status| {
                    let bg = match status {
                        button::Status::Hovered | button::Status::Pressed => {
                            crate::theme::tokens::parse_color_or(
                                BG_ELEVATED,
                                Color::from_rgba8(0x25, 0x26, 0x28, 1.0),
                            )
                        }
                        _ if is_selected => crate::theme::tokens::parse_color_or(
                            BG_ELEVATED,
                            Color::from_rgba8(0x25, 0x26, 0x28, 1.0),
                        ),
                        _ => Color::TRANSPARENT,
                    };

                    button::Style {
                        background: Some(Background::Color(bg)),
                        border: iced::Border {
                            radius: RADIUS_6.into(),
                            width: 0.0,
                            color: Color::TRANSPARENT,
                        },
                        ..Default::default()
                    }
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
        let item = SidebarItem::new(IconName::Folder, "Files");
        assert_eq!(item.tooltip, "Files");
    }

    #[test]
    fn test_sidebar_item_view() {
        let item = SidebarItem::new(IconName::Folder, "Files");
        let _view: Element<'_, ()> = item.view();
    }
}
