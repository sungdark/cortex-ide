//! Widget Accessibility Module
//!
//! This module provides accessibility extensions for UI widgets. It defines
//! the accessibility metadata that widgets can expose to assistive technologies.
//!
//! # Purpose
//!
//! Each widget in the UI should expose accessibility metadata including:
//! - Role (what kind of element it is)
//! - Label (human-readable name)
//! - Description (extended help text)
//! - Keyboard shortcuts
//! - State (enabled/disabled, expanded/collapsed, etc.)
//!
//! # Implementation Pattern
//!
//! Widgets implement the `A11yExtensions` trait to provide fluent API for
//! setting accessibility properties:
//!
//! ```ignore
//! let button = Button::new()
//!     .with_a11y_label("Submit")
//!     .with_a11y_role(AccessibilityRole::Button);
//! ```

use super::accesskit::{
    AccessibilityRole, AccessibilityStateFlags, AccessKitNode, Bounds, NodeId,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Accessibility metadata for a widget.
///
/// Contains all accessibility information relevant to a single UI widget.
/// This struct is designed to be embedded in widget types to provide
/// accessibility support.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WidgetAccessibility {
    /// Semantic role of this widget
    pub role: AccessibilityRole,
    /// Accessible label for screen readers
    pub label: String,
    /// Extended description of the widget's purpose
    pub description: Option<String>,
    /// Keyboard shortcuts for activating or focusing this widget
    pub keyboard_shortcuts: Vec<KeyboardShortcut>,
    /// Accessibility state flags
    pub state: AccessibilityStateFlags,
    /// Hint text for screen readers (e.g., "Press Enter to submit")
    pub hint: Option<String>,
    /// Live region mode for announcements
    pub live_region: LiveRegionMode,
    /// Custom aria-* attributes
    pub aria_attributes: HashMap<String, String>,
    /// associated labeled-by element
    pub labeled_by: Option<NodeId>,
    /// Controls what other elements
    pub controls: Vec<NodeId>,
    /// Describes what other elements
    pub describes: Vec<NodeId>,
    /// Owns what other elements (for accessibility tree structure)
    pub owns: Vec<NodeId>,
}

impl Default for WidgetAccessibility {
    fn default() -> Self {
        Self {
            role: AccessibilityRole::Unknown,
            label: String::new(),
            description: None,
            keyboard_shortcuts: Vec::new(),
            state: AccessibilityStateFlags::default(),
            hint: None,
            live_region: LiveRegionMode::Off,
            aria_attributes: HashMap::new(),
            labeled_by: None,
            controls: Vec::new(),
            describes: Vec::new(),
            owns: Vec::new(),
        }
    }
}

impl WidgetAccessibility {
    /// Create a new widget accessibility configuration
    pub fn new(role: AccessibilityRole) -> Self {
        Self {
            role,
            ..Self::default()
        }
    }

    /// Create accessibility for a button
    pub fn button(label: impl Into<String>) -> Self {
        Self {
            role: AccessibilityRole::Button,
            label: label.into(),
            state: AccessibilityStateFlags::FOCUSABLE,
            ..Self::default()
        }
    }

    /// Create accessibility for a text field
    pub fn text_field(label: impl Into<String>) -> Self {
        Self {
            role: AccessibilityRole::TextField,
            label: label.into(),
            state: AccessibilityStateFlags::FOCUSABLE | AccessibilityStateFlags::EDITABLE,
            ..Self::default()
        }
    }

    /// Create accessibility for a checkbox
    pub fn checkbox(label: impl Into<String>, checked: bool) -> Self {
        let state = if checked {
            AccessibilityStateFlags::FOCUSABLE | AccessibilityStateFlags::CHECKED
        } else {
            AccessibilityStateFlags::FOCUSABLE
        };
        Self {
            role: AccessibilityRole::Checkbox,
            label: label.into(),
            state,
            ..Self::default()
        }
    }

    /// Create accessibility for a menu item
    pub fn menu_item(label: impl Into<String>) -> Self {
        Self {
            role: AccessibilityRole::MenuItem,
            label: label.into(),
            state: AccessibilityStateFlags::FOCUSABLE,
            ..Self::default()
        }
    }

    /// Create accessibility for a tab
    pub fn tab(label: impl Into<String>) -> Self {
        Self {
            role: AccessibilityRole::Tab,
            label: label.into(),
            state: AccessibilityStateFlags::FOCUSABLE,
            ..Self::default()
        }
    }

    /// Create accessibility for a tree item
    pub fn tree_item(label: impl Into<String>, expanded: bool) -> Self {
        let state = if expanded {
            AccessibilityStateFlags::FOCUSABLE | AccessibilityStateFlags::EXPANDED
        } else {
            AccessibilityStateFlags::FOCUSABLE
        };
        Self {
            role: AccessibilityRole::TreeItem,
            label: label.into(),
            state,
            ..Self::default()
        }
    }

    /// Create accessibility for a list item
    pub fn list_item(content: impl Into<String>) -> Self {
        Self {
            role: AccessibilityRole::ListItem,
            label: content.into(),
            ..Self::default()
        }
    }

    /// Create accessibility for a heading
    pub fn heading(text: impl Into<String>, level: u32) -> Self {
        let mut a11y = Self {
            role: AccessibilityRole::Heading,
            label: text.into(),
            ..Self::default()
        };
        a11y.aria_attributes.insert("level".to_string(), level.to_string());
        a11y
    }

    /// Create accessibility for an image
    pub fn image(alt_text: impl Into<String>) -> Self {
        Self {
            role: AccessibilityRole::Image,
            label: alt_text.into(),
            ..Self::default()
        }
    }

    /// Create accessibility for a link
    pub fn link(text: impl Into<String>) -> Self {
        Self {
            role: AccessibilityRole::Link,
            label: text.into(),
            state: AccessibilityStateFlags::FOCUSABLE,
            ..Self::default()
        }
    }

    /// Create accessibility for a progress bar
    pub fn progress_bar(label: impl Into<String>, value: f64, max: f64) -> Self {
        let mut a11y = Self {
            role: AccessibilityRole::ProgressBar,
            label: label.into(),
            ..Self::default()
        };
        a11y.aria_attributes.insert("valuenow".to_string(), value.to_string());
        a11y.aria_attributes.insert("valuemin".to_string(), "0".to_string());
        a11y.aria_attributes.insert("valuemax".to_string(), max.to_string());
        a11y
    }

    /// Create accessibility for a dialog
    pub fn dialog(title: impl Into<String>, modal: bool) -> Self {
        let role = if modal {
            AccessibilityRole::AlertDialog
        } else {
            AccessibilityRole::Dialog
        };
        let state = if modal {
            AccessibilityStateFlags::MODAL
        } else {
            AccessibilityStateFlags::default()
        };
        Self {
            role,
            label: title.into(),
            state,
            live_region: LiveRegionMode::Assertive,
            ..Self::default()
        }
    }

    /// Set the description
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Set the hint
    pub fn with_hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// Add a keyboard shortcut
    pub fn with_shortcut(mut self, shortcut: KeyboardShortcut) -> Self {
        self.keyboard_shortcuts.push(shortcut);
        self
    }

    /// Set live region mode
    pub fn with_live_region(mut self, mode: LiveRegionMode) -> Self {
        self.live_region = mode;
        self
    }

    /// Mark as disabled
    pub fn with_disabled(mut self) -> Self {
        self.state |= AccessibilityStateFlags::DISABLED;
        self
    }

    /// Mark as required
    pub fn with_required(mut self) -> Self {
        self.state |= AccessibilityStateFlags::REQUIRED;
        self
    }

    /// Mark as invalid
    pub fn with_invalid(mut self, error_message: impl Into<String>) -> Self {
        self.state |= AccessibilityStateFlags::INVALID;
        self.aria_attributes.insert("errormessage".to_string(), error_message.into());
        self
    }

    /// Mark as expanded
    pub fn with_expanded(mut self) -> Self {
        self.state |= AccessibilityStateFlags::EXPANDED;
        self
    }

    /// Mark as collapsed
    pub fn with_collapsed(mut self) -> Self {
        self.state |= AccessibilityStateFlags::COLLAPSED;
        self
    }

    /// Set aria attribute
    pub fn with_aria(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.aria_attributes.insert(key.into(), value.into());
        self
    }

    /// Set labeled-by relationship
    pub fn with_labeled_by(mut self, node: NodeId) -> Self {
        self.labeled_by = Some(node);
        self
    }

    /// Add controls relationship
    pub fn add_controls(&mut self, node: NodeId) {
        self.controls.push(node);
    }

    /// Add describes relationship
    pub fn add_describes(&mut self, node: NodeId) {
        self.describes.push(node);
    }

    /// Add owns relationship
    pub fn add_owns(&mut self, node: NodeId) {
        self.owns.push(node);
    }

    /// Convert to an AccessKitNode
    pub fn to_node(&self, id: NodeId, bounds: Bounds) -> AccessKitNode {
        AccessKitNode {
            id,
            role: self.role,
            label: self.label.clone(),
            description: self.description.clone(),
            value: self.aria_attributes.get("valuenow").cloned(),
            bounds,
            state: self.state,
            children: Vec::new(),
            parent: None,
            keyboard_shortcuts: self.keyboard_shortcuts.iter().map(|s| s.to_string()).collect(),
            attributes: self.aria_attributes.clone(),
        }
    }

    /// Check if this widget needs a label
    pub fn needs_label(&self) -> bool {
        matches!(
            self.role,
            AccessibilityRole::Button
                | AccessibilityRole::TextField
                | AccessibilityRole::TextArea
                | AccessibilityRole::Checkbox
                | AccessibilityRole::RadioButton
                | AccessibilityRole::Link
                | AccessibilityRole::MenuItem
                | AccessibilityRole::Tab
                | AccessibilityRole::TreeItem
                | AccessibilityRole::ComboBox
        ) && self.label.is_empty()
    }

    /// Get the accessible name (priority: label, then aria-label, then aria-labelledby)
    pub fn accessible_name(&self) -> &str {
        if !self.label.is_empty() {
            &self.label
        } else if let Some(label) = self.aria_attributes.get("aria-label") {
            label
        } else {
            ""
        }
    }

    /// Get all keyboard shortcuts as strings
    pub fn shortcut_strings(&self) -> Vec<String> {
        self.keyboard_shortcuts.iter().map(|s| s.to_string()).collect()
    }
}

/// Live region announcement mode.
///
/// Live regions automatically announce content changes to screen readers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LiveRegionMode {
    /// Not a live region
    Off,
    /// Announce changes politely (don't interrupt)
    Polite,
    /// Announce changes assertively (interrupt current speech)
    Assertive,
}

impl Default for LiveRegionMode {
    fn default() -> Self {
        Self::Off
    }
}

/// Keyboard shortcut definition.
///
/// Represents a keyboard shortcut that can activate or focus a widget.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct KeyboardShortcut {
    /// Modifier keys (Ctrl, Alt, Shift, Meta/Command)
    pub modifiers: Vec<ModifierKey>,
    /// Main key
    pub key: String,
    /// Description of what this shortcut does
    pub description: Option<String>,
}

impl Default for KeyboardShortcut {
    fn default() -> Self {
        Self {
            modifiers: Vec::new(),
            key: String::new(),
            description: None,
        }
    }
}

impl KeyboardShortcut {
    /// Create a new keyboard shortcut
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            modifiers: Vec::new(),
            key: key.into(),
            description: None,
        }
    }

    /// Create Ctrl+key shortcut
    pub fn ctrl(key: impl Into<String>) -> Self {
        Self {
            modifiers: vec![ModifierKey::Ctrl],
            key: key.into(),
            description: None,
        }
    }

    /// Create Alt+key shortcut
    pub fn alt(key: impl Into<String>) -> Self {
        Self {
            modifiers: vec![ModifierKey::Alt],
            key: key.into(),
            description: None,
        }
    }

    /// Create Ctrl+Shift+key shortcut
    pub fn ctrl_shift(key: impl Into<String>) -> Self {
        Self {
            modifiers: vec![ModifierKey::Ctrl, ModifierKey::Shift],
            key: key.into(),
            description: None,
        }
    }

    /// Create Command+key shortcut (macOS)
    pub fn cmd(key: impl Into<String>) -> Self {
        Self {
            modifiers: vec![ModifierKey::Meta],
            key: key.into(),
            description: None,
        }
    }

    /// Add description
    pub fn with_description(mut self, desc: impl Into<String>) -> Self {
        self.description = Some(desc.into());
        self
    }

    /// Check if this shortcut matches the given event
    pub fn matches(&self, key: &str, ctrl: bool, alt: bool, shift: bool, meta: bool) -> bool {
        let key_matches = self.key.to_lowercase() == key.to_lowercase();
        
        let ctrl_matches = ctrl == self.modifiers.contains(&ModifierKey::Ctrl);
        let alt_matches = alt == self.modifiers.contains(&ModifierKey::Alt);
        let shift_matches = shift == self.modifiers.contains(&ModifierKey::Shift);
        let meta_matches = meta == self.modifiers.contains(&ModifierKey::Meta);
        
        key_matches && ctrl_matches && alt_matches && shift_matches && meta_matches
    }
}

impl std::fmt::Display for KeyboardShortcut {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let modifier_strs: Vec<_> = self.modifiers.iter().map(|m| m.to_string()).collect();
        let modifier_part = modifier_strs.join("+");
        
        if modifier_part.is_empty() {
            write!(f, "{}", self.key)
        } else {
            write!(f, "{}+{}", modifier_part, self.key)
        }
    }
}

/// Modifier key types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ModifierKey {
    /// Control key (Ctrl)
    Ctrl,
    /// Alt key (Option on macOS)
    Alt,
    /// Shift key
    Shift,
    /// Meta key (Command on macOS, Windows key on Windows)
    Meta,
}

impl std::fmt::Display for ModifierKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Ctrl => write!(f, "Ctrl"),
            Self::Alt => write!(f, "Alt"),
            Self::Shift => write!(f, "Shift"),
            Self::Meta => write!(f, "Meta"),
        }
    }
}

/// Trait for widgets that support accessibility.
///
/// This trait provides a fluent API for setting accessibility properties
/// on any widget type. Implement this trait for your custom widgets.
pub trait A11yExtensions: Sized {
    /// Set the accessibility role
    fn with_a11y_role(self, role: AccessibilityRole) -> Self;

    /// Set the accessibility label
    fn with_a11y_label(self, label: impl Into<String>) -> Self;

    /// Set the accessibility description
    fn with_a11y_description(self, description: impl Into<String>) -> Self;

    /// Add a keyboard shortcut
    fn with_a11y_shortcut(self, shortcut: KeyboardShortcut) -> Self;

    /// Mark as focusable
    fn with_a11y_focusable(self) -> Self;

    /// Mark as disabled
    fn with_a11y_disabled(self) -> Self;

    /// Set live region mode
    fn with_a11y_live_region(self, mode: LiveRegionMode) -> Self;

    /// Get the widget's accessibility metadata
    fn accessibility(&self) -> &WidgetAccessibility;

    /// Get mutable accessibility metadata
    fn accessibility_mut(&mut self) -> &mut WidgetAccessibility;
}

/// A widget wrapper that adds accessibility support.
///
/// Use this to wrap any widget type to add accessibility metadata.
#[derive(Debug, Clone)]
pub struct AccessibleWidgetWrapper<T> {
    /// The wrapped widget
    pub inner: T,
    /// Accessibility metadata
    pub a11y: WidgetAccessibility,
}

impl<T> AccessibleWidgetWrapper<T> {
    /// Create a new accessible widget wrapper
    pub fn new(widget: T, a11y: WidgetAccessibility) -> Self {
        Self {
            inner: widget,
            a11y,
        }
    }

    /// Get the inner widget
    pub fn into_inner(self) -> T {
        self.inner
    }

    /// Get a reference to the inner widget
    pub fn inner(&self) -> &T {
        &self.inner
    }

    /// Get a mutable reference to the inner widget
    pub fn inner_mut(&mut self) -> &mut T {
        &mut self.inner
    }
}

impl<T> A11yExtensions for AccessibleWidgetWrapper<T> {
    fn with_a11y_role(mut self, role: AccessibilityRole) -> Self {
        self.a11y.role = role;
        self
    }

    fn with_a11y_label(mut self, label: impl Into<String>) -> Self {
        self.a11y.label = label.into();
        self
    }

    fn with_a11y_description(mut self, description: impl Into<String>) -> Self {
        self.a11y.description = Some(description.into());
        self
    }

    fn with_a11y_shortcut(mut self, shortcut: KeyboardShortcut) -> Self {
        self.a11y.keyboard_shortcuts.push(shortcut);
        self
    }

    fn with_a11y_focusable(mut self) -> Self {
        self.a11y.state |= AccessibilityStateFlags::FOCUSABLE;
        self
    }

    fn with_a11y_disabled(mut self) -> Self {
        self.a11y.state |= AccessibilityStateFlags::DISABLED;
        self
    }

    fn with_a11y_live_region(mut self, mode: LiveRegionMode) -> Self {
        self.a11y.live_region = mode;
        self
    }

    fn accessibility(&self) -> &WidgetAccessibility {
        &self.a11y
    }

    fn accessibility_mut(&mut self) -> &mut WidgetAccessibility {
        &mut self.a11y
    }
}

/// Widget type accessibility builders.
///
/// These functions provide convenient constructors for common widget types.
pub mod builders {
    use super::*;

    /// Build accessibility for a button widget
    pub fn button(label: impl Into<String>) -> WidgetAccessibility {
        WidgetAccessibility::button(label)
    }

    /// Build accessibility for a text field widget
    pub fn text_field(label: impl Into<String>) -> WidgetAccessibility {
        WidgetAccessibility::text_field(label)
    }

    /// Build accessibility for a checkbox widget
    pub fn checkbox(label: impl Into<String>, checked: bool) -> WidgetAccessibility {
        WidgetAccessibility::checkbox(label, checked)
    }

    /// Build accessibility for a menu item widget
    pub fn menu_item(label: impl Into<String>) -> WidgetAccessibility {
        WidgetAccessibility::menu_item(label)
    }

    /// Build accessibility for a tab widget
    pub fn tab(label: impl Into<String>) -> WidgetAccessibility {
        WidgetAccessibility::tab(label)
    }

    /// Build accessibility for a tree item widget
    pub fn tree_item(label: impl Into<String>, expanded: bool) -> WidgetAccessibility {
        WidgetAccessibility::tree_item(label, expanded)
    }

    /// Build accessibility for a list widget
    pub fn list() -> WidgetAccessibility {
        WidgetAccessibility::new(AccessibilityRole::List)
    }

    /// Build accessibility for a list item widget
    pub fn list_item(content: impl Into<String>) -> WidgetAccessibility {
        WidgetAccessibility::list_item(content)
    }

    /// Build accessibility for a heading widget
    pub fn heading(text: impl Into<String>, level: u32) -> WidgetAccessibility {
        WidgetAccessibility::heading(text, level)
    }

    /// Build accessibility for an image widget
    pub fn image(alt_text: impl Into<String>) -> WidgetAccessibility {
        WidgetAccessibility::image(alt_text)
    }

    /// Build accessibility for a link widget
    pub fn link(text: impl Into<String>) -> WidgetAccessibility {
        WidgetAccessibility::link(text)
    }

    /// Build accessibility for a progress bar widget
    pub fn progress_bar(label: impl Into<String>, value: f64, max: f64) -> WidgetAccessibility {
        WidgetAccessibility::progress_bar(label, value, max)
    }

    /// Build accessibility for a dialog widget
    pub fn dialog(title: impl Into<String>, modal: bool) -> WidgetAccessibility {
        WidgetAccessibility::dialog(title, modal)
    }

    /// Build accessibility for a spin button widget
    pub fn spin_button(label: impl Into<String>) -> WidgetAccessibility {
        WidgetAccessibility::new(AccessibilityRole::SpinButton)
            .with_shortcut(KeyboardShortcut::new("Up").with_description("Increment"))
            .with_shortcut(KeyboardShortcut::new("Down").with_description("Decrement"))
    }

    /// Build accessibility for a slider widget
    pub fn slider(label: impl Into<String>) -> WidgetAccessibility {
        WidgetAccessibility::new(AccessibilityRole::Slider)
            .with_shortcut(KeyboardShortcut::new("Left").with_description("Decrease"))
            .with_shortcut(KeyboardShortcut::new("Right").with_description("Increase"))
    }

    /// Build accessibility for a menu bar widget
    pub fn menu_bar() -> WidgetAccessibility {
        WidgetAccessibility::new(AccessibilityRole::Menubar)
    }

    /// Build accessibility for a toolbar widget
    pub fn toolbar() -> WidgetAccessibility {
        WidgetAccessibility::new(AccessibilityRole::Toolbar)
    }

    /// Build accessibility for a tree widget
    pub fn tree() -> WidgetAccessibility {
        WidgetAccessibility::new(AccessibilityRole::Tree)
    }

    /// Build accessibility for a table widget
    pub fn table() -> WidgetAccessibility {
        WidgetAccessibility::new(AccessibilityRole::Table)
    }

    /// Build accessibility for a status bar widget
    pub fn status_bar() -> WidgetAccessibility {
        WidgetAccessibility::new(AccessibilityRole::StatusBar)
            .with_live_region(LiveRegionMode::Polite)
    }

    /// Build accessibility for an alert widget
    pub fn alert(message: impl Into<String>) -> WidgetAccessibility {
        WidgetAccessibility::new(AccessibilityRole::Alert)
            .with_live_region(LiveRegionMode::Assertive)
            .with_a11y_label(message)
    }

    /// Build accessibility for a region widget
    pub fn region(label: impl Into<String>) -> WidgetAccessibility {
        WidgetAccessibility::new(AccessibilityRole::Region)
            .with_a11y_label(label)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_widget_accessibility_button() {
        let a11y = WidgetAccessibility::button("Submit");
        assert_eq!(a11y.role, AccessibilityRole::Button);
        assert_eq!(a11y.label, "Submit");
        assert!(a11y.state.focusable());
    }

    #[test]
    fn test_widget_accessibility_checkbox() {
        let checked_a11y = WidgetAccessibility::checkbox("Accept terms", true);
        assert!(checked_a11y.state.checked());

        let unchecked_a11y = WidgetAccessibility::checkbox("Accept terms", false);
        assert!(!unchecked_a11y.state.checked());
    }

    #[test]
    fn test_widget_accessibility_builder_methods() {
        let a11y = WidgetAccessibility::text_field("Email")
            .with_description("Enter your email address")
            .with_hint("Format: name@domain.com")
            .with_required();

        assert_eq!(a11y.role, AccessibilityRole::TextField);
        assert_eq!(a11y.label, "Email");
        assert_eq!(a11y.description, Some("Enter your email address".to_string()));
        assert_eq!(a11y.hint, Some("Format: name@domain.com".to_string()));
        assert!(a11y.state.required());
    }

    #[test]
    fn test_widget_accessibility_disabled() {
        let a11y = WidgetAccessibility::button("Save")
            .with_disabled();

        assert!(a11y.state.disabled());
    }

    #[test]
    fn test_keyboard_shortcut_display() {
        let shortcut = KeyboardShortcut::ctrl("S");
        assert_eq!(shortcut.to_string(), "Ctrl+S");

        let shortcut = KeyboardShortcut::ctrl_shift("K");
        assert_eq!(shortcut.to_string(), "Ctrl+Shift+K");

        let shortcut = KeyboardShortcut::new("Escape");
        assert_eq!(shortcut.to_string(), "Escape");
    }

    #[test]
    fn test_keyboard_shortcut_matches() {
        let shortcut = KeyboardShortcut::ctrl("S");

        assert!(shortcut.matches("s", true, false, false, false));
        assert!(shortcut.matches("S", true, false, false, false));
        assert!(!shortcut.matches("s", false, false, false, false));
        assert!(!shortcut.matches("s", true, true, false, false));
    }

    #[test]
    fn test_live_region_mode() {
        let a11y = WidgetAccessibility::new(AccessibilityRole::Text)
            .with_live_region(LiveRegionMode::Assertive);

        assert_eq!(a11y.live_region, LiveRegionMode::Assertive);
    }

    #[test]
    fn test_needs_label() {
        let button = WidgetAccessibility::button("");
        assert!(button.needs_label());

        let button_with_label = WidgetAccessibility::button("Click me");
        assert!(!button_with_label.needs_label());

        let text = WidgetAccessibility::new(AccessibilityRole::Text);
        assert!(!text.needs_label());
    }

    #[test]
    fn test_accessible_widget_wrapper() {
        let wrapper = AccessibleWidgetWrapper::new(
            (),
            WidgetAccessibility::button("Submit"),
        );

        assert_eq!(wrapper.accessibility().label, "Submit");
    }

    #[test]
    fn test_accessible_widget_wrapper_extensions() {
        let wrapper = AccessibleWidgetWrapper::new((), WidgetAccessibility::default())
            .with_a11y_role(AccessibilityRole::Button)
            .with_a11y_label("Click")
            .with_a11y_focusable();

        assert_eq!(wrapper.a11y.role, AccessibilityRole::Button);
        assert_eq!(wrapper.a11y.label, "Click");
        assert!(wrapper.a11y.state.focusable());
    }

    #[test]
    fn test_builders_module() {
        let btn = builders::button("OK");
        assert_eq!(btn.role, AccessibilityRole::Button);

        let text = builders::text_field("Search");
        assert_eq!(text.role, AccessibilityRole::TextField);

        let dialog = builders::dialog("Confirm Action", true);
        assert_eq!(dialog.role, AccessibilityRole::AlertDialog);
        assert_eq!(dialog.live_region, LiveRegionMode::Assertive);
    }

    #[test]
    fn test_to_node() {
        let a11y = WidgetAccessibility::button("Submit")
            .with_shortcut(KeyboardShortcut::ctrl("Enter"));

        let node = a11y.to_node(NodeId(1), Bounds::new(0.0, 0.0, 100.0, 40.0));

        assert_eq!(node.id, NodeId(1));
        assert_eq!(node.role, AccessibilityRole::Button);
        assert_eq!(node.label, "Submit");
        assert_eq!(node.keyboard_shortcuts.len(), 1);
        assert_eq!(node.keyboard_shortcuts[0], "Ctrl+Enter");
    }

    #[test]
    fn test_aria_attributes() {
        let a11y = WidgetAccessibility::new(AccessibilityRole::TextField)
            .with_aria("autocomplete", "email")
            .with_aria("placeholder", "you@example.com");

        assert_eq!(a11y.aria_attributes.get("autocomplete"), Some(&"email".to_string()));
        assert_eq!(a11y.aria_attributes.get("placeholder"), Some(&"you@example.com".to_string()));
    }

    #[test]
    fn test_progress_bar() {
        let a11y = WidgetAccessibility::progress_bar("Upload progress", 75.0, 100.0);

        assert_eq!(a11y.role, AccessibilityRole::ProgressBar);
        assert_eq!(a11y.aria_attributes.get("valuenow"), Some(&"75".to_string()));
        assert_eq!(a11y.aria_attributes.get("valuemin"), Some(&"0".to_string()));
        assert_eq!(a11y.aria_attributes.get("valuemax"), Some(&"100".to_string()));
    }

    #[test]
    fn test_heading() {
        let a11y = WidgetAccessibility::heading("Chapter 1", 2);

        assert_eq!(a11y.role, AccessibilityRole::Heading);
        assert_eq!(a11y.label, "Chapter 1");
        assert_eq!(a11y.aria_attributes.get("level"), Some(&"2".to_string()));
    }

    #[test]
    fn test_invalid_state() {
        let a11y = WidgetAccessibility::text_field("Email")
            .with_invalid("Please enter a valid email address");

        assert!(a11y.state.invalid());
        assert_eq!(
            a11y.aria_attributes.get("errormessage"),
            Some(&"Please enter a valid email address".to_string())
        );
    }

    #[test]
    fn test_expanded_collapsed() {
        let expanded = WidgetAccessibility::tree_item("Folder", true)
            .with_expanded();
        assert!(expanded.state.expanded());

        let collapsed = WidgetAccessibility::tree_item("Folder", false)
            .with_collapsed();
        assert!(collapsed.state.collapsed());
    }

    #[test]
    fn test_modifier_key_display() {
        assert_eq!(ModifierKey::Ctrl.to_string(), "Ctrl");
        assert_eq!(ModifierKey::Alt.to_string(), "Alt");
        assert_eq!(ModifierKey::Shift.to_string(), "Shift");
        assert_eq!(ModifierKey::Meta.to_string(), "Meta");
    }
}
