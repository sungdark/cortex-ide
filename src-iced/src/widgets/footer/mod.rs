//! Footer widget for Cortex IDE main panel.
//!
//! Figma Node: `1125:18294` · Type: `COMPONENT_SET`
//!
//! This module implements the footer widget matching Figma design specs.
//! The footer contains two sections:
//! - Left: 3 icon buttons (terminal/git/info) + breadcrumbs
//! - Right: "Code Navigation Help" button + status badges
//!
//! ## Layout
//! - Row layout with `space-between` justification
//! - Gap between sections: 40px (`tokens::SPACE_40`)
//! - Padding: 8px (`tokens::SPACE_8`)
//! - Height: 48px (`tokens::FOOTER_HEIGHT`)
//! - Background: #141415 (`tokens::BG_PRIMARY`)

use crate::theme::tokens::{self, parse_color};
use iced::widget::{button, container, row, text};
use iced::{Alignment, Background, Border, Color, Element, Length, Theme};

/// Status item for the right section of the footer
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusItem {
    /// Label text (e.g., "UTF-8", "Ln 1, Col 1")
    pub label: String,
    /// Whether this item is active/selected
    pub is_active: bool,
}

impl Default for StatusItem {
    fn default() -> Self {
        Self {
            label: String::new(),
            is_active: false,
        }
    }
}

impl StatusItem {
    /// Create a new status item
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            is_active: false,
        }
    }

    /// Set the active state
    pub fn active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }
}

/// Footer variant state (matches Figma component variants)
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FooterVariant {
    /// Default variant - full breadcrumbs
    #[default]
    Default,
    /// Compact variant - truncated breadcrumbs with "..."
    Compact,
    /// Code Help variant - shows status items instead of breadcrumbs
    CodeHelp,
}

/// Footer widget state
#[derive(Debug, Default)]
pub struct Footer {
    /// Current variant (Default, Compact, or CodeHelp)
    variant: FooterVariant,
    /// Active button index (0-2 for terminal/git/info)
    active_button: Option<usize>,
    /// Project name for breadcrumb
    project_name: String,
    /// Path segments for breadcrumbs
    path_segments: Vec<String>,
    /// Current file name (last breadcrumb)
    current_file: String,
    /// Status items for the right section
    status_items: Vec<StatusItem>,
}

/// Footer widget messages
#[derive(Debug, Clone)]
pub enum FooterMessage {
    /// Button clicked at index
    ButtonClicked(usize),
    /// Breadcrumb item clicked
    BreadcrumbClicked(usize),
    /// Status item clicked
    StatusItemClicked(usize),
    /// Toggle variant
    ToggleVariant,
}

impl Footer {
    /// Create a new footer in default variant
    pub fn new() -> Self {
        let default_status = vec![
            StatusItem::new("UTF-8"),
            StatusItem::new("Ln 1, Col 1"),
            StatusItem::new("Spaces: 2"),
            StatusItem::new("CRLF"),
            StatusItem::new("Rust").active(true),
        ];

        Self {
            variant: FooterVariant::Default,
            active_button: None,
            project_name: String::new(),
            path_segments: Vec::new(),
            current_file: String::new(),
            status_items: default_status,
        }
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

    /// Set the project name
    pub fn project_name(mut self, name: impl Into<String>) -> Self {
        self.project_name = name.into();
        self
    }

    /// Set path segments for breadcrumbs
    pub fn path_segments(mut self, segments: Vec<String>) -> Self {
        self.path_segments = segments;
        self
    }

    /// Set the current file name
    pub fn current_file(mut self, file: impl Into<String>) -> Self {
        self.current_file = file.into();
        self
    }

    /// Set status items
    pub fn status_items(mut self, items: Vec<StatusItem>) -> Self {
        self.status_items = items;
        self
    }

    /// Render the footer widget
    pub fn view<Message: Clone + 'static>(&self) -> Element<'static, Message> {
        let left_section = self.render_left_section();
        let right_section = self.render_right_section();

        let content = row![left_section, right_section]
            .spacing(tokens::SPACE_40)
            .align_y(Alignment::Center);

        container(content)
            .padding(tokens::SPACE_8)
            .width(Length::Fill)
            .height(Length::Fixed(tokens::FOOTER_HEIGHT))
            .style(|_theme: &Theme| container::Style {
                background: Some(Background::Color(parse_color(tokens::BG_PRIMARY))),
                border: Border::default(),
                ..Default::default()
            })
            .into()
    }

    /// Render left section: 3 icon buttons + breadcrumbs
    fn render_left_section<Message: Clone + 'static>(&self) -> Element<'static, Message> {
        let buttons = self.render_icon_buttons();
        let breadcrumbs = self.render_breadcrumbs();

        row![buttons, breadcrumbs]
            .spacing(tokens::SPACE_16)
            .align_y(Alignment::Center)
            .into()
    }

    /// Render icon buttons container
    fn render_icon_buttons<Message: Clone + 'static>(&self) -> Element<'static, Message> {
        let buttons: Vec<Element<'static, Message>> =
            (0..3).map(|i| self.render_icon_button(i)).collect();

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

    /// Render breadcrumbs section
    fn render_breadcrumbs<Message: Clone + 'static>(&self) -> Element<'static, Message> {
        match self.variant {
            FooterVariant::Default => self.render_full_breadcrumbs(),
            FooterVariant::Compact => self.render_compact_breadcrumbs(),
            FooterVariant::CodeHelp => self.render_hidden_breadcrumbs(),
        }
    }

    /// Render full breadcrumbs (Default variant)
    fn render_full_breadcrumbs<Message: Clone + 'static>(&self) -> Element<'static, Message> {
        let mut items: Vec<Element<'static, Message>> = Vec::new();

        // Project name button
        if !self.project_name.is_empty() {
            items.push(self.render_breadcrumb_item(&self.project_name, false));
            items.push(self.render_chevron());
        }

        // Path segments
        for segment in &self.path_segments {
            items.push(self.render_breadcrumb_item(segment, false));
            items.push(self.render_chevron());
        }

        // Current file (active, uses TEXT_PRIMARY)
        if !self.current_file.is_empty() {
            items.push(self.render_breadcrumb_item(&self.current_file, true));
        }

        if items.is_empty() {
            // Default placeholder breadcrumbs from Figma
            let default_items = vec![
                "Docker Project",
                "App",
                "Components",
                "Survey",
                "SurveyQuestion.tsx",
            ];
            let mut elements: Vec<Element<'static, Message>> = Vec::new();

            for (i, item) in default_items.iter().enumerate() {
                let is_last = i == default_items.len() - 1;
                elements.push(self.render_breadcrumb_item(item, is_last));
                if !is_last {
                    elements.push(self.render_chevron());
                }
            }

            return row(elements)
                .spacing(tokens::SPACE_2)
                .align_y(Alignment::Center)
                .into();
        }

        row(items)
            .spacing(tokens::SPACE_2)
            .align_y(Alignment::Center)
            .into()
    }

    /// Render compact breadcrumbs with "..." truncation
    fn render_compact_breadcrumbs<Message: Clone + 'static>(&self) -> Element<'static, Message> {
        let mut items: Vec<Element<'static, Message>> = Vec::new();

        // Project name
        if !self.project_name.is_empty() {
            items.push(self.render_breadcrumb_item(&self.project_name, false));
            items.push(self.render_chevron());
        }

        // Ellipsis for truncated path
        items.push(self.render_breadcrumb_item("...", false));
        items.push(self.render_chevron());

        // Current file
        if !self.current_file.is_empty() {
            items.push(self.render_breadcrumb_item(&self.current_file, true));
        } else {
            items.push(self.render_breadcrumb_item("SurveyQuestion.tsx", true));
        }

        row(items)
            .spacing(tokens::SPACE_2)
            .align_y(Alignment::Center)
            .into()
    }

    /// Render hidden breadcrumbs (CodeHelp variant)
    fn render_hidden_breadcrumbs<Message: Clone + 'static>(&self) -> Element<'static, Message> {
        // In CodeHelp variant, breadcrumbs are hidden
        row![].into()
    }

    /// Render a single breadcrumb item as a button
    fn render_breadcrumb_item<Message: Clone + 'static>(
        &self,
        label: &str,
        is_active: bool,
    ) -> Element<'static, Message> {
        container(
            text(label.to_string())
                .size(tokens::FONT_SIZE_BODY)
                .color(if is_active {
                    parse_color(tokens::TEXT_PRIMARY)
                } else {
                    parse_color(tokens::TEXT_SECONDARY)
                }),
        )
        .padding(tokens::SPACE_8)
        .style(move |_theme: &Theme| container::Style {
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

    /// Render a chevron separator
    fn render_chevron<Message: Clone + 'static>(&self) -> Element<'static, Message> {
        container(
            text(">")
                .size(tokens::FONT_SIZE_BODY)
                .color(parse_color(tokens::TEXT_SECONDARY)),
        )
        .into()
    }

    /// Render right section: Code Navigation Help + status badges
    fn render_right_section<Message: Clone + 'static>(&self) -> Element<'static, Message> {
        let help_button = self.render_help_button();
        let status = self.render_status_items();

        row![help_button, status]
            .spacing(tokens::SPACE_12)
            .align_y(Alignment::Center)
            .into()
    }

    /// Render "Code Navigation Help" button
    fn render_help_button<Message: Clone + 'static>(&self) -> Element<'static, Message> {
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

    /// Render status items (UTF-8, Ln 1 Col 1, Spaces: 2, CRLF, Rust)
    fn render_status_items<Message: Clone + 'static>(&self) -> Element<'static, Message> {
        if self.status_items.is_empty() {
            // Default status items from Figma specs
            let default_items = vec![
                StatusItem::new("UTF-8"),
                StatusItem::new("Ln 1, Col 1"),
                StatusItem::new("Spaces: 2"),
            ];

            return row(default_items
                .iter()
                .map(|item| self.render_status_item(item)))
            .spacing(tokens::SPACE_12)
            .align_y(Alignment::Center)
            .into();
        }

        row(self
            .status_items
            .iter()
            .map(|item| self.render_status_item(item)))
        .spacing(tokens::SPACE_12)
        .align_y(Alignment::Center)
        .into()
    }

    /// Render a single status item
    fn render_status_item<Message: Clone + 'static>(
        &self,
        item: &StatusItem,
    ) -> Element<'static, Message> {
        container(
            text(item.label.clone())
                .size(tokens::FONT_SIZE_BODY)
                .color(if item.is_active {
                    parse_color(tokens::TEXT_PRIMARY)
                } else {
                    parse_color(tokens::TEXT_PRIMARY)
                }),
        )
        .padding([tokens::SPACE_8, 0.0])
        .into()
    }
}

/// Footer widget dimensions matching Figma specs
pub mod dimensions {
    use crate::theme::tokens;

    /// Footer height (48px from Figma)
    pub const HEIGHT: f32 = tokens::FOOTER_HEIGHT;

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

    /// Gap between buttons and breadcrumbs (16px)
    pub const BUTTONS_BREADCRUMBS_GAP: f32 = tokens::SPACE_16;

    /// Gap between status items (12px)
    pub const STATUS_ITEM_GAP: f32 = tokens::SPACE_12;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Test footer height matches Figma spec (48px)
    #[test]
    fn footer_height_matches_figma() {
        assert_eq!(dimensions::HEIGHT, 48.0, "Footer height must be 48px");
    }

    /// Test that section gap matches Figma spec (40px)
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

    /// Test status item gap matches Figma spec (12px)
    #[test]
    fn status_item_gap_matches_figma() {
        assert_eq!(
            dimensions::STATUS_ITEM_GAP,
            12.0,
            "Status item gap must be 12px"
        );
    }

    /// Test buttons-breadcrumbs gap matches Figma spec (16px)
    #[test]
    fn buttons_breadcrumbs_gap_matches_figma() {
        assert_eq!(
            dimensions::BUTTONS_BREADCRUMBS_GAP,
            16.0,
            "Buttons-breadcrumbs gap must be 16px"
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
        let footer = Footer::new().variant(FooterVariant::Compact);
        assert_eq!(footer.variant, FooterVariant::Compact);

        let footer = footer.variant(FooterVariant::CodeHelp);
        assert_eq!(footer.variant, FooterVariant::CodeHelp);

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

    /// Test project_name setting
    #[test]
    fn footer_project_name() {
        let footer = Footer::new().project_name("Docker Project");
        assert_eq!(footer.project_name, "Docker Project");
    }

    /// Test path_segments setting
    #[test]
    fn footer_path_segments() {
        let footer = Footer::new().path_segments(vec![
            "App".to_string(),
            "Components".to_string(),
            "Survey".to_string(),
        ]);
        assert_eq!(footer.path_segments.len(), 3);
        assert_eq!(footer.path_segments[0], "App");
        assert_eq!(footer.path_segments[1], "Components");
        assert_eq!(footer.path_segments[2], "Survey");
    }

    /// Test current_file setting
    #[test]
    fn footer_current_file() {
        let footer = Footer::new().current_file("SurveyQuestion.tsx");
        assert_eq!(footer.current_file, "SurveyQuestion.tsx");
    }

    /// Test status_items setting
    #[test]
    fn footer_status_items() {
        let status = vec![
            StatusItem::new("UTF-8"),
            StatusItem::new("Rust").active(true),
        ];
        let footer = Footer::new().status_items(status);
        assert_eq!(footer.status_items.len(), 2);
        assert_eq!(footer.status_items[0].label, "UTF-8");
        assert!(!footer.status_items[0].is_active);
        assert_eq!(footer.status_items[1].label, "Rust");
        assert!(footer.status_items[1].is_active);
    }

    /// Test StatusItem creation and active state
    #[test]
    fn status_item_creation() {
        let item = StatusItem::new("UTF-8");
        assert_eq!(item.label, "UTF-8");
        assert!(!item.is_active);

        let item = StatusItem::new("Rust").active(true);
        assert_eq!(item.label, "Rust");
        assert!(item.is_active);
    }

    /// Test footer view renders without panic
    #[test]
    fn footer_view_renders() {
        let footer = Footer::new();
        let _view: Element<'static, ()> = footer.view();
    }

    /// Test footer view with compact variant
    #[test]
    fn footer_compact_variant_renders() {
        let footer = Footer::new().variant(FooterVariant::Compact);
        let _view: Element<'static, ()> = footer.view();
    }

    /// Test footer view with code help variant
    #[test]
    fn footer_code_help_variant_renders() {
        let footer = Footer::new().variant(FooterVariant::CodeHelp);
        let _view: Element<'static, ()> = footer.view();
    }

    /// Test footer with full configuration
    #[test]
    fn footer_full_configuration() {
        let footer = Footer::new()
            .variant(FooterVariant::Default)
            .active_button(Some(0))
            .project_name("Docker Project")
            .path_segments(vec![
                "App".to_string(),
                "Components".to_string(),
                "Survey".to_string(),
            ])
            .current_file("SurveyQuestion.tsx")
            .status_items(vec![
                StatusItem::new("UTF-8"),
                StatusItem::new("Ln 1, Col 1"),
                StatusItem::new("Spaces: 2"),
                StatusItem::new("CRLF"),
                StatusItem::new("Rust").active(true),
            ]);

        assert_eq!(footer.variant, FooterVariant::Default);
        assert_eq!(footer.active_button, Some(0));
        assert_eq!(footer.project_name, "Docker Project");
        assert_eq!(footer.path_segments.len(), 3);
        assert_eq!(footer.current_file, "SurveyQuestion.tsx");
        assert_eq!(footer.status_items.len(), 5);

        let _view: Element<'static, ()> = footer.view();
    }

    /// Test footer dimensions module values
    #[test]
    fn footer_dimensions_use_tokens() {
        // Verify dimensions are derived from tokens
        assert_eq!(dimensions::HEIGHT, crate::theme::tokens::FOOTER_HEIGHT);
        assert_eq!(dimensions::SECTION_GAP, crate::theme::tokens::SPACE_40);
        assert_eq!(
            dimensions::BUTTON_SIZE,
            crate::theme::tokens::SIDEBAR_ITEM_SIZE
        );
        assert_eq!(dimensions::BUTTON_RADIUS, crate::theme::tokens::RADIUS_8);
        assert_eq!(dimensions::PADDING, crate::theme::tokens::SPACE_8);
        assert_eq!(dimensions::BUTTON_GAP, crate::theme::tokens::SPACE_4);
        assert_eq!(dimensions::BREADCRUMB_GAP, crate::theme::tokens::SPACE_2);
        assert_eq!(
            dimensions::BUTTONS_BREADCRUMBS_GAP,
            crate::theme::tokens::SPACE_16
        );
        assert_eq!(dimensions::STATUS_ITEM_GAP, crate::theme::tokens::SPACE_12);
    }

    /// Test default status items are populated
    #[test]
    fn footer_has_default_status_items() {
        let footer = Footer::new();
        assert!(
            !footer.status_items.is_empty(),
            "Footer should have default status items"
        );
        assert!(footer.status_items.iter().any(|s| s.label == "UTF-8"));
        assert!(footer.status_items.iter().any(|s| s.label == "Rust"));
    }
}
