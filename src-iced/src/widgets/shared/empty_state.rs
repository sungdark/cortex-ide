//! Reusable empty state component for panels with no content.
//!
//! Provides a centered layout with an icon placeholder, message text,
//! and an optional action button for user interaction.

use crate::theme::tokens::{ACCENT_LIME, FONT_SIZE_BODY, TEXT_SECONDARY};
use iced::widget::{button, column, container, text};
use iced::{Alignment, Length, Padding};

/// Optional action configuration for empty state.
#[derive(Debug, Clone, PartialEq)]
pub struct EmptyStateAction {
    /// Button label text
    pub label: String,
    /// Optional tooltip or description
    pub description: Option<String>,
}

impl EmptyStateAction {
    /// Create a new action with just a label.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            description: None,
        }
    }

    /// Add an optional description.
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
}

/// Reusable empty state component for panels with no content.
///
/// Layout: Centered column with icon placeholder + text + optional action button.
/// Text color: #8C8D8F (TEXT_SECONDARY), Size: 14px (FONT_SIZE_BODY).
/// Action button styled with #B2FF22 (ACCENT_LIME) accent.
///
/// # Type Parameters
///
/// * `M` - Message type for button press events. Must implement `Clone`.
///
/// # Example
///
/// ```
/// use cortex_iced::widgets::shared::EmptyState;
///
/// #[derive(Clone)]
/// enum Message {
///     AddBreakpoint,
/// }
///
/// let empty: EmptyState<'_, ()> = EmptyState::new(
///     "breakpoint",
///     "No breakpoints yet",
/// );
///
/// let with_action = EmptyState::new(
///     "watch",
///     "No watch expressions",
/// ).with_action("Add expression", Message::AddBreakpoint);
/// ```
#[derive(Debug, Clone)]
pub struct EmptyState<'a, M: Clone> {
    /// Icon name placeholder (used for future icon rendering)
    icon_name: &'a str,
    /// Main message text
    message: &'a str,
    /// Optional action button configuration
    action: Option<(String, M)>,
    /// Optional description text below the main message
    description: Option<&'a str>,
}

impl<'a, M: Clone + 'static> EmptyState<'a, M> {
    /// Create a new empty state with icon name and message.
    ///
    /// # Arguments
    ///
    /// * `icon_name` - Icon identifier for future rendering
    /// * `message` - Main empty state message (e.g., "No breakpoints yet")
    pub fn new(icon_name: &'a str, message: &'a str) -> Self {
        Self {
            icon_name,
            message,
            action: None,
            description: None,
        }
    }

    /// Add an action button with a label and message.
    ///
    /// # Arguments
    ///
    /// * `label` - Button label text
    /// * `message` - Message to emit when button is pressed
    pub fn with_action(mut self, label: impl Into<String>, message: M) -> Self {
        self.action = Some((label.into(), message));
        self
    }

    /// Add an optional description below the main message.
    pub fn with_description(mut self, description: &'a str) -> Self {
        self.description = Some(description);
        self
    }

    /// Set the icon name (builder pattern).
    pub fn icon(mut self, icon_name: &'a str) -> Self {
        self.icon_name = icon_name;
        self
    }

    /// Render the empty state as an Element.
    ///
    /// Returns a centered column layout with:
    /// - Icon placeholder (text-based for now)
    /// - Message text (14px, TEXT_SECONDARY color)
    /// - Optional description
    /// - Optional action button (ACCENT_LIME background)
    pub fn view(self) -> iced::Element<'a, M> {
        let mut content = column![].spacing(8).align_x(Alignment::Center);

        content = content.push(
            text(self.icon_name)
                .size(24.0)
                .color(parse_color(TEXT_SECONDARY)),
        );

        content = content.push(
            text(self.message)
                .size(FONT_SIZE_BODY)
                .color(parse_color(TEXT_SECONDARY)),
        );

        if let Some(desc) = self.description {
            content = content.push(text(desc).size(12.0).color(parse_color(TEXT_SECONDARY)));
        }

        if let Some((label, msg)) = &self.action {
            let btn = button(
                text(label.clone())
                    .size(FONT_SIZE_BODY)
                    .color(parse_color("#141415")),
            )
            .on_press(msg.clone())
            .padding(Padding::from([8, 16]))
            .style(|_theme, _status| button::Style {
                background: Some(parse_color(ACCENT_LIME).into()),
                border: iced::Border {
                    radius: iced::border::Radius {
                        top_left: 8.0,
                        top_right: 8.0,
                        bottom_right: 8.0,
                        bottom_left: 8.0,
                    },
                    width: 0.0,
                    color: iced::Color::TRANSPARENT,
                },
                text_color: parse_color("#141415"),
                ..Default::default()
            });
            content = content.push(btn);
        }

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .into()
    }
}

/// Parse a hex color string into an iced Color.
fn parse_color(hex: &str) -> iced::Color {
    let hex = hex.trim_start_matches('#');
    let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0);
    let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0);
    let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0);
    iced::Color::from_rgb8(r, g, b)
}

/// Builder for creating empty states with a fluent API.
///
/// Provides a more convenient way to construct empty states
/// when you need to set all parameters programmatically.
#[derive(Debug, Clone)]
pub struct EmptyStateBuilder<'a, M: Clone> {
    icon_name: &'a str,
    message: &'a str,
    action: Option<(String, M)>,
    description: Option<&'a str>,
}

impl<'a, M: Clone + 'static> EmptyStateBuilder<'a, M> {
    /// Create a new builder.
    pub fn new(icon_name: &'a str, message: &'a str) -> Self {
        Self {
            icon_name,
            message,
            action: None,
            description: None,
        }
    }

    /// Add an action button.
    pub fn action(mut self, label: impl Into<String>, message: M) -> Self {
        self.action = Some((label.into(), message));
        self
    }

    /// Add a description.
    pub fn description(mut self, desc: &'a str) -> Self {
        self.description = Some(desc);
        self
    }

    /// Build the final EmptyState.
    pub fn build(self) -> EmptyState<'a, M> {
        EmptyState {
            icon_name: self.icon_name,
            message: self.message,
            action: self.action,
            description: self.description,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone, PartialEq)]
    enum TestMessage {
        Action1,
        Action2,
    }

    #[test]
    fn test_empty_state_creation() {
        let empty = EmptyState::<TestMessage>::new("icon", "No items");
        assert_eq!(empty.icon_name, "icon");
        assert_eq!(empty.message, "No items");
        assert!(empty.action.is_none());
        assert!(empty.description.is_none());
    }

    #[test]
    fn test_empty_state_with_action() {
        let empty = EmptyState::new("icon", "No items").with_action("Add", TestMessage::Action1);
        assert!(empty.action.is_some());
        let (label, msg) = empty.action.unwrap();
        assert_eq!(label, "Add");
        assert_eq!(msg, TestMessage::Action1);
    }

    #[test]
    fn test_empty_state_with_description() {
        let empty = EmptyState::<TestMessage>::new("icon", "No items")
            .with_description("Click to add an item");
        assert_eq!(empty.description, Some("Click to add an item"));
    }

    #[test]
    fn test_empty_state_builder() {
        let empty = EmptyStateBuilder::new("breakpoint", "No breakpoints yet")
            .description("Add a breakpoint to pause execution")
            .action("Add Breakpoint", TestMessage::Action1)
            .build();

        assert_eq!(empty.icon_name, "breakpoint");
        assert_eq!(empty.message, "No breakpoints yet");
        assert!(empty.action.is_some());
        assert!(empty.description.is_some());
    }

    #[test]
    fn test_empty_state_action_creation() {
        let action = EmptyStateAction::new("Add Item");
        assert_eq!(action.label, "Add Item");
        assert!(action.description.is_none());
    }

    #[test]
    fn test_empty_state_action_with_description() {
        let action = EmptyStateAction::new("Add Item").with_description("Click to add a new item");
        assert_eq!(action.label, "Add Item");
        assert_eq!(
            action.description,
            Some("Click to add a new item".to_string())
        );
    }

    #[test]
    fn test_parse_color() {
        let color = parse_color("#FFFFFF");
        assert_eq!(color, iced::Color::from_rgb8(255, 255, 255));

        let color = parse_color("#8C8D8F");
        assert_eq!(color, iced::Color::from_rgb8(0x8C, 0x8D, 0x8F));

        let color = parse_color("#B1FF22");
        assert_eq!(color, iced::Color::from_rgb8(0xB1, 0xFF, 0x22));
    }

    #[test]
    fn test_empty_state_view_no_action() {
        let empty = EmptyState::<TestMessage>::new("icon", "No items");
        let _view = empty.view();
    }

    #[test]
    fn test_empty_state_view_with_action() {
        let empty = EmptyState::new("icon", "No items").with_action("Add", TestMessage::Action1);
        let _view = empty.view();
    }

    #[test]
    fn test_empty_state_view_full() {
        let empty = EmptyState::new("breakpoint", "No breakpoints yet")
            .with_description("Add a breakpoint to pause execution")
            .with_action("Add Breakpoint", TestMessage::Action1);
        let _view = empty.view();
    }

    #[test]
    fn test_generic_message_types() {
        #[derive(Debug, Clone)]
        enum MessageA {
            Action,
        }

        #[derive(Debug, Clone)]
        enum MessageB {
            Action,
        }

        let empty_a: EmptyState<MessageA> = EmptyState::new("icon", "Test A");
        let empty_b: EmptyState<MessageB> = EmptyState::new("icon", "Test B");

        assert_eq!(empty_a.message, "Test A");
        assert_eq!(empty_b.message, "Test B");
    }

    #[test]
    fn test_empty_state_clone() {
        let empty = EmptyState::new("icon", "No items").with_action("Add", TestMessage::Action1);
        let cloned = empty.clone();

        assert_eq!(empty.icon_name, cloned.icon_name);
        assert_eq!(empty.message, cloned.message);
        assert_eq!(
            empty.action.map(|(l, m)| (l, m)),
            cloned.action.map(|(l, m)| (l, m))
        );
    }

    #[test]
    fn test_empty_state_builder_chain() {
        let empty = EmptyStateBuilder::<TestMessage>::new("icon", "msg")
            .action("btn", TestMessage::Action1)
            .description("desc")
            .build();

        assert_eq!(empty.icon_name, "icon");
        assert_eq!(empty.message, "msg");
        assert!(empty.action.is_some());
        assert!(empty.description.is_some());
    }
}
