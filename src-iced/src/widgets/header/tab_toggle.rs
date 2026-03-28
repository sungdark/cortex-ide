//! TabToggle widget - Vibe/IDE mode switcher for header.

use crate::fonts::FONT_FIGTREE;
use crate::theme::tokens::{
    BG_SEGMENT, FONT_SIZE_BODY_COMPACT, HEADER_TOGGLE_GAP, RADIUS_6, TEXT_PRIMARY, TEXT_SECONDARY,
    parse_color,
};
use iced::widget::{container, row, text};
use iced::{Background, Border, Color, Element, Length, Theme};

const TAB_HEIGHT: f32 = 32.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TabMode {
    #[default]
    Vibe,
    IDE,
}

pub struct TabToggle {
    mode: TabMode,
}

impl Default for TabToggle {
    fn default() -> Self {
        Self::new()
    }
}

impl TabToggle {
    pub fn new() -> Self {
        Self {
            mode: TabMode::default(),
        }
    }

    pub fn with_mode(mode: TabMode) -> Self {
        Self { mode }
    }

    pub fn view<Message: Clone + 'static>(&self) -> Element<'_, Message> {
        let vibe_btn = self.tab_button("Vibe", TabMode::Vibe);
        let ide_btn = self.tab_button("IDE", TabMode::IDE);

        row![vibe_btn, ide_btn]
            .spacing(HEADER_TOGGLE_GAP)
            .align_y(iced::Alignment::Center)
            .into()
    }

    fn tab_button<'a, Message: Clone + 'static>(
        &self,
        label: &'a str,
        mode: TabMode,
    ) -> Element<'a, Message> {
        let is_active = self.mode == mode;

        let btn_text = text(label)
            .font(FONT_FIGTREE)
            .size(FONT_SIZE_BODY_COMPACT)
            .style(move |_theme: &Theme| text::Style {
                color: Some(if is_active {
                    parse_color(TEXT_PRIMARY)
                } else {
                    parse_color(TEXT_SECONDARY)
                }),
            });

        container(btn_text)
            .padding([4.0, 8.0])
            .height(Length::Fixed(TAB_HEIGHT))
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Center)
            .style(move |_theme: &Theme| container::Style {
                background: if is_active {
                    Some(Background::Color(parse_color(BG_SEGMENT)))
                } else {
                    None
                },
                border: Border {
                    radius: RADIUS_6.into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..Default::default()
            })
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggle_gap_is_6px() {
        assert_eq!(HEADER_TOGGLE_GAP, 6.0);
    }

    #[test]
    fn default_is_vibe_mode() {
        let toggle = TabToggle::new();
        assert_eq!(toggle.mode, TabMode::Vibe);
    }

    #[test]
    fn view_produces_element() {
        let toggle = TabToggle::new();
        let _view: Element<'_, ()> = toggle.view();
    }
}
