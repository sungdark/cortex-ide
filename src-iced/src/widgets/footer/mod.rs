//! Footer widget for Cortex IDE main panel.
//!
//! Figma Node: `443:7673` · Type: `COMPONENT_SET`
//!
//! This module implements the footer widget matching Figma design specs.
//! The footer contains three sections:
//! - Left: Icon buttons for navigation/actions (4 buttons)
//! - Center: Breadcrumbs (optional, active variant only)
//! - Right: Code Navigation Help text
//!
//! ## Layout
//! - Row layout with `space-between` justification
//! - Gap between sections: 40px (`tokens::SPACE_40`)
//! - Padding: 8px (`tokens::SPACE_8`)
//! - Height: 32px (hug content)

use crate::theme::tokens::{self, parse_color};
use iced::widget::{button, container, row, text};
use iced::{Alignment, Background, Border, Color, Element, Length, Theme};

/// Footer variant state
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FooterVariant {
    /// Default variant - no breadcrumbs
    #[default]
    Default,
    /// Active variant - shows breadcrumbs
    Active,
}

/// Footer widget state
#[derive(Debug, Default)]
pub struct Footer {
    /// Current variant (Default or Active)
    variant: FooterVariant,
    /// Active button index (0-3)
    active_button: Option<usize>,
}

/// Footer widget messages
#[derive(Debug, Clone)]
pub enum FooterMessage {
    /// Button clicked at index
    ButtonClicked(usize),
    /// Breadcrumb item clicked
    BreadcrumbClicked(usize),
    /// Toggle active variant
    ToggleVariant,
}

impl Footer {
    /// Create a new footer in default variant
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the footer variant
    pub fn variant(mut self, variant: FooterVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Set active button
    pub fn active_button(mut self, index: Option<usize>) -> Self {
        self.active_button = index;
        self
    }

    /// Render the footer widget
    pub fn view<Message: Clone + 'static>(&self) -> Element<'static, Message> {
        let left_section = self.render_left_section();
        let center_section = self.render_center_section();
        let right_section = self.render_right_section();

        let content = match self.variant {
            FooterVariant::Default => row![left_section, right_section]
                .spacing(tokens::SPACE_40)
                .align_y(Alignment::Center),
            FooterVariant::Active => row![left_section, center_section, right_section]
                .spacing(tokens::SPACE_40)
                .align_y(Alignment::Center),
        };

        container(content)
            .padding(tokens::SPACE_8)
            .width(Length::Fill)
            .height(Length::Shrink)
            .style(|_theme: &Theme| container::Style {
                background: None,
                border: Border::default(),
                ..Default::default()
            })
            .into()
    }

    /// Render left section: 4 icon buttons (32×32px, radius 8px)
    fn render_left_section<Message: Clone + 'static>(&self) -> Element<'static, Message> {
        use crate::icons::footer::{CHEVRON_LEFT, CHEVRON_RIGHT, PLUS, SETTINGS};

        let icons: [&str; 4] = [CHEVRON_LEFT, CHEVRON_RIGHT, PLUS, SETTINGS];

        let buttons: Vec<Element<'static, Message>> = icons
            .iter()
            .enumerate()
            .map(|(i, _icon_svg)| self.render_icon_button(i))
            .collect();

        row(buttons)
            .spacing(tokens::SPACE_4)
            .align_y(Alignment::Center)
            .into()
    }

    /// Render a single icon button (32×32px, radius 8px)
    fn render_icon_button<Message: Clone + 'static>(
        &self,
        index: usize,
    ) -> Element<'static, Message> {
        let is_active = self.active_button == Some(index);

        button(
            container(
                // Placeholder for icon - actual SVG rendering would go here
                text("")
                    .width(Length::Fixed(tokens::INNER_ICON_SIZE as f32))
                    .height(Length::Fixed(tokens::INNER_ICON_SIZE as f32)),
            )
            .width(Length::Fixed(tokens::SIDEBAR_ITEM_SIZE as f32))
            .height(Length::Fixed(tokens::SIDEBAR_ITEM_SIZE as f32))
            .align_x(Alignment::Center)
            .align_y(Alignment::Center),
        )
        .padding(tokens::SPACE_8)
        .width(Length::Fixed(tokens::SIDEBAR_ITEM_SIZE as f32))
        .height(Length::Fixed(tokens::SIDEBAR_ITEM_SIZE as f32))
        .style(move |_theme: &Theme, _status: button::Status| {
            if is_active {
                button::Style {
                    background: Some(Background::Color(parse_color(tokens::BG_SURFACE))),
                    border: Border {
                        radius: tokens::RADIUS_8.into(),
                        width: 1.0,
                        color: parse_color(tokens::BORDER_DEFAULT),
                    },
                    text_color: parse_color(tokens::TEXT_PRIMARY),
                    ..Default::default()
                }
            } else {
                button::Style {
                    background: None,
                    border: Border {
                        radius: tokens::RADIUS_8.into(),
                        width: 0.0,
                        color: Color::TRANSPARENT,
                    },
                    text_color: parse_color(tokens::TEXT_SECONDARY),
                    ..Default::default()
                }
            }
        })
        .into()
    }

    /// Render center section: Breadcrumbs (Active variant only)
    fn render_center_section<Message: Clone + 'static>(&self) -> Element<'static, Message> {
        // Placeholder breadcrumbs - full implementation in Wave 2
        let breadcrumb_items = vec!["src", "widgets", "footer"];

        let items: Vec<Element<'static, Message>> = breadcrumb_items
            .iter()
            .enumerate()
            .flat_map(|(i, item)| {
                let text_elem = text(*item)
                    .size(tokens::FONT_SIZE_BODY)
                    .color(parse_color(tokens::TEXT_SECONDARY));

                if i < breadcrumb_items.len() - 1 {
                    // Add chevron after all but last item
                    let chevron = text(">")
                        .size(tokens::FONT_SIZE_BODY)
                        .color(parse_color(tokens::TEXT_PRIMARY));

                    vec![text_elem.into(), chevron.into()]
                } else {
                    vec![text_elem.into()]
                }
            })
            .collect();

        row(items)
            .spacing(tokens::SPACE_2)
            .align_y(Alignment::Center)
            .into()
    }

    /// Render right section: Code Navigation Help
    fn render_right_section<Message: Clone + 'static>(&self) -> Element<'static, Message> {
        container(
            row!(
                // Placeholder for chevron icon
                text("")
                    .width(Length::Fixed(tokens::INNER_ICON_SIZE as f32))
                    .height(Length::Fixed(tokens::INNER_ICON_SIZE as f32)),
                text("Code Navigation Help")
                    .size(tokens::FONT_SIZE_BODY)
                    .color(parse_color(tokens::TEXT_PRIMARY)),
            )
            .spacing(tokens::SPACE_4)
            .align_y(Alignment::Center),
        )
        .padding(tokens::SPACE_8)
        .height(Length::Fixed(tokens::SIDEBAR_ITEM_SIZE as f32))
        .style(|_theme: &Theme| container::Style {
            background: None,
            border: Border {
                radius: tokens::RADIUS_8.into(),
                width: 0.0,
                color: Color::TRANSPARENT,
            },
            ..Default::default()
        })
        .into()
    }
}

/// Footer widget dimensions matching Figma specs
pub mod dimensions {
    use crate::theme::tokens::{self, parse_color};

    /// Gap between footer sections (40px)
    pub const SECTION_GAP: f32 = tokens::SPACE_40;

    /// Icon button size (32×32px)
    pub const BUTTON_SIZE: f32 = tokens::SIDEBAR_ITEM_SIZE;

    /// Icon button border radius (8px)
    pub const BUTTON_RADIUS: f32 = tokens::RADIUS_8;

    /// Padding around footer (8px)
    pub const PADDING: f32 = tokens::SPACE_8;

    /// Gap between icon buttons in left section (4px)
    pub const BUTTON_GAP: f32 = tokens::SPACE_4;

    /// Gap between breadcrumb items (2px)
    pub const BREADCRUMB_GAP: f32 = tokens::SPACE_2;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Test that footer gap matches Figma spec (40px)
    #[test]
    fn footer_gap_matches_figma() {
        assert_eq!(
            dimensions::SECTION_GAP,
            40.0,
            "Footer section gap must be 40px"
        );
    }

    /// Test that button size matches Figma spec (32×32px)
    #[test]
    fn button_size_matches_figma() {
        assert_eq!(dimensions::BUTTON_SIZE, 32.0, "Button size must be 32x32px");
    }

    /// Test that button radius matches Figma spec (8px)
    #[test]
    fn button_radius_matches_figma() {
        assert_eq!(dimensions::BUTTON_RADIUS, 8.0, "Button radius must be 8px");
    }

    /// Test that padding matches Figma spec (8px)
    #[test]
    fn footer_padding_matches_figma() {
        assert_eq!(dimensions::PADDING, 8.0, "Footer padding must be 8px");
    }

    /// Test button gap matches Figma spec (4px)
    #[test]
    fn button_gap_matches_figma() {
        assert_eq!(dimensions::BUTTON_GAP, 4.0, "Button gap must be 4px");
    }

    /// Test breadcrumb gap matches Figma spec (2px)
    #[test]
    fn breadcrumb_gap_matches_figma() {
        assert_eq!(
            dimensions::BREADCRUMB_GAP,
            2.0,
            "Breadcrumb gap must be 2px"
        );
    }

    /// Test footer creation in default variant
    #[test]
    fn footer_new_creates_default_variant() {
        let footer = Footer::new();
        assert_eq!(footer.variant, FooterVariant::Default);
    }

    /// Test footer variant switching
    #[test]
    fn footer_variant_switching() {
        let footer = Footer::new().variant(FooterVariant::Active);
        assert_eq!(footer.variant, FooterVariant::Active);

        let footer = footer.variant(FooterVariant::Default);
        assert_eq!(footer.variant, FooterVariant::Default);
    }

    /// Test active button setting
    #[test]
    fn footer_active_button() {
        let footer = Footer::new().active_button(Some(1));
        assert_eq!(footer.active_button, Some(1));

        let footer = footer.active_button(None);
        assert_eq!(footer.active_button, None);
    }

    /// Test footer view renders without panic
    #[test]
    fn footer_view_renders() {
        let footer = Footer::new();
        let _view: Element<'static, ()> = footer.view();
    }

    /// Test footer view with active variant
    #[test]
    fn footer_active_variant_renders() {
        let footer = Footer::new().variant(FooterVariant::Active);
        let _view: Element<'static, ()> = footer.view();
    }

    /// Test footer dimensions module values
    #[test]
    fn footer_dimensions_use_tokens() {
        // Verify dimensions are derived from tokens
        assert_eq!(dimensions::SECTION_GAP, crate::theme::tokens::SPACE_40);
        assert_eq!(
            dimensions::BUTTON_SIZE,
            crate::theme::tokens::SIDEBAR_ITEM_SIZE
        );
        assert_eq!(dimensions::BUTTON_RADIUS, crate::theme::tokens::RADIUS_8);
        assert_eq!(dimensions::PADDING, crate::theme::tokens::SPACE_8);
        assert_eq!(dimensions::BUTTON_GAP, crate::theme::tokens::SPACE_4);
        assert_eq!(dimensions::BREADCRUMB_GAP, crate::theme::tokens::SPACE_2);
    }
}
