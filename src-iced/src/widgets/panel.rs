use iced::widget::container;
use iced::{Element, Length, Theme};

pub struct Panel<'a, Message> {
    title: &'a str,
    content: Element<'a, Message>,
}

impl<'a, Message: 'a> Panel<'a, Message> {
    pub fn new(title: &'a str, content: Element<'a, Message>) -> Self {
        Self { title, content }
    }

    pub fn view(self) -> Element<'a, Message> {
        container(self.content)
            .padding(8)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_theme: &Theme| container::Style {
                background: None,
                border: iced::Border {
                    radius: 4.0.into(),
                    width: 1.0,
                    color: iced::Color::from_rgb8(0x2E, 0x2F, 0x31),
                },
                ..Default::default()
            })
            .into()
    }
}

#[cfg(test)]
mod tests {
    use iced::widget::text;

    use super::*;

    #[test]
    fn test_panel_creation() {
        let content: Element<'_, ()> = text("Hello").into();
        let _panel = Panel::new("Test Panel", content);
    }
}
