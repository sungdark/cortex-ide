//! AccessKit Integration Module
//!
//! This module provides core AccessKit structures for accessibility tree management.
//! AccessKit is a Rust accessibility library that provides a cross-platform abstraction
//! for accessibility APIs (Windows UI Automation, macOS NSAccessibility, Linux AT-SPI).
//!
//! # Accessibility Tree
//!
//! The accessibility tree is a parallel structure to the UI tree that exposes the
//! semantic structure of the application to assistive technologies like screen readers.
//!
//! ## Key Concepts
//!
//! - **Nodes**: Represent semantic UI elements (buttons, text fields, menus)
//! - **Roles**: Define the semantic type of each node (Role::Button, Role::TextField)
//! - **Bounds**: Screen coordinates for each node (used for screen magnification)
//! - **Labels**: Human-readable text describing the element's purpose

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Unique identifier for an accessibility node.
///
/// Node IDs must be stable across tree updates to maintain focus and
/// enable assistive technologies to track elements.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct NodeId(pub u64);

impl Default for NodeId {
    fn default() -> Self {
        Self(0)
    }
}

/// Bounding rectangle for an accessibility node.
///
/// Coordinates are in device-independent pixels (DIPs) relative to the
/// window's top-left corner.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Bounds {
    /// X coordinate of the top-left corner
    pub x: f64,
    /// Y coordinate of the top-left corner
    pub y: f64,
    /// Width of the bounding box
    pub width: f64,
    /// Height of the bounding box
    pub height: f64,
}

impl Default for Bounds {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0,
        }
    }
}

impl Bounds {
    /// Create a new bounding box
    pub fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self { x, y, width, height }
    }

    /// Check if a point is inside the bounds
    pub fn contains_point(&self, x: f64, y: f64) -> bool {
        x >= self.x && x <= self.x + self.width && y >= self.y && y <= self.y + self.height
    }

    /// Get the center point of the bounds
    pub fn center(&self) -> (f64, f64) {
        (self.x + self.width / 2.0, self.y + self.height / 2.0)
    }
}

/// Accessibility role defining the semantic type of a UI element.
///
/// These roles correspond to ARIA roles and platform accessibility APIs.
/// Screen readers use roles to determine how to announce elements.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AccessibilityRole {
    /// An interactive element that performs an action when activated
    Button,
    /// A button that opens a menu when clicked
    MenuButton,
    /// A checkbox that can be toggled on/off
    Checkbox,
    /// A radio button that is part of a radio group
    RadioButton,
    /// A text input field for user input
    TextField,
    /// A text input field for passwords (masked input)
    PasswordField,
    /// A search input field
    SearchField,
    /// A multiline text input area
    TextArea,
    /// A non-interactive text label or content
    Text,
    /// A heading that labels a section of content
    Heading,
    /// A link to another resource
    Link,
    /// An image or icon
    Image,
    /// A list container for list items
    List,
    /// An item within a list
    ListItem,
    /// A menu container for menu items
    Menu,
    /// An item within a menu
    MenuItem,
    /// A menu item that opens a submenu
    MenuItemCheckbox,
    /// A menu item that toggles a radio option
    MenuItemRadio,
    /// A menubar container for top-level menus
    Menubar,
    /// A tab button in a tab control
    Tab,
    /// A container for tab panels
    TabList,
    /// A panel shown when a tab is selected
    TabPanel,
    /// A tree view container
    Tree,
    /// An item in a tree view
    TreeItem,
    /// A table container
    Table,
    /// A row in a table
    TableRow,
    /// A column header in a table
    TableColumnHeader,
    /// A row header in a table
    TableRowHeader,
    /// A cell in a table
    TableCell,
    /// A toolbar container for buttons and controls
    Toolbar,
    /// A status bar showing status information
    StatusBar,
    /// A progress bar showing completion
    ProgressBar,
    /// A slider for adjusting a value
    Slider,
    /// A spin button for numeric input
    SpinButton,
    /// A dialog or modal window
    Dialog,
    /// An alert dialog requiring user response
    AlertDialog,
    /// A notification or alert message
    Alert,
    /// A generic container with no semantic meaning
    Generic,
    /// A disabled element that cannot be interacted with
    Disabled,
    /// A grouping container for related elements
    Group,
    /// A region with a specific purpose
    Region,
    /// The root node of the accessibility tree
    RootGroup,
    /// A checkbox in an indeterminate state
    CheckboxTri,
    /// A combo box combining text input with dropdown
    ComboBox,
    /// An editable combo box with free text input
    ComboBoxEditable,
    /// A disclosure triangle that expands/collapses content
    DisclosureTriangle,
    /// A pane that splits the window
    PaneSplitter,
    /// A scrollbar for scrolling content
    ScrollBar,
    /// An application-level region
    Application,
    /// A form container
    Form,
    /// A main content area
    Main,
    /// A navigation region
    Navigation,
    /// A complementary content region
    Complementary,
    /// Unknown/unspecified role
    Unknown,
}

impl Default for AccessibilityRole {
    fn default() -> Self {
        Self::Unknown
    }
}

impl AccessibilityRole {
    /// Check if this role represents an interactive element
    pub fn is_interactive(&self) -> bool {
        matches!(
            self,
            Self::Button
                | Self::MenuButton
                | Self::Checkbox
                | Self::RadioButton
                | Self::TextField
                | Self::PasswordField
                | Self::SearchField
                | Self::TextArea
                | Self::Link
                | Self::MenuItem
                | Self::Tab
                | Self::Slider
                | Self::SpinButton
                | Self::ComboBox
                | Self::ComboBoxEditable
                | Self::DisclosureTriangle
        )
    }

    /// Check if this role represents a text input element
    pub fn is_text_input(&self) -> bool {
        matches!(
            self,
            Self::TextField | Self::PasswordField | Self::SearchField | Self::TextArea
        )
    }

    /// Check if this role represents a container element
    pub fn is_container(&self) -> bool {
        matches!(
            self,
            Self::List
                | Self::Menu
                | Self::Menubar
                | Self::TabList
                | Self::Tree
                | Self::Table
                | Self::Toolbar
                | Self::Group
                | Self::Region
                | Self::RootGroup
        )
    }

    /// Get the ARIA role name for this role
    pub fn aria_name(&self) -> &'static str {
        match self {
            Self::Button => "button",
            Self::MenuButton => "button",
            Self::Checkbox => "checkbox",
            Self::RadioButton => "radio",
            Self::TextField => "textbox",
            Self::PasswordField => "textbox",
            Self::SearchField => "searchbox",
            Self::TextArea => "textbox",
            Self::Text => "text",
            Self::Heading => "heading",
            Self::Link => "link",
            Self::Image => "img",
            Self::List => "list",
            Self::ListItem => "listitem",
            Self::Menu => "menu",
            Self::MenuItem => "menuitem",
            Self::MenuItemCheckbox => "menuitemcheckbox",
            Self::MenuItemRadio => "menuitemradio",
            Self::Menubar => "menubar",
            Self::Tab => "tab",
            Self::TabList => "tablist",
            Self::TabPanel => "tabpanel",
            Self::Tree => "tree",
            Self::TreeItem => "treeitem",
            Self::Table => "table",
            Self::TableRow => "row",
            Self::TableColumnHeader => "columnheader",
            Self::TableRowHeader => "rowheader",
            Self::TableCell => "cell",
            Self::Toolbar => "toolbar",
            Self::StatusBar => "status",
            Self::ProgressBar => "progressbar",
            Self::Slider => "slider",
            Self::SpinButton => "spinbutton",
            Self::Dialog => "dialog",
            Self::AlertDialog => "alertdialog",
            Self::Alert => "alert",
            Self::Generic => "generic",
            Self::Disabled => "none",
            Self::Group => "group",
            Self::Region => "region",
            Self::RootGroup => "group",
            Self::CheckboxTri => "checkbox",
            Self::ComboBox => "combobox",
            Self::ComboBoxEditable => "combobox",
            Self::DisclosureTriangle => "button",
            Self::PaneSplitter => "separator",
            Self::ScrollBar => "scrollbar",
            Self::Application => "application",
            Self::Form => "form",
            Self::Main => "main",
            Self::Navigation => "navigation",
            Self::Complementary => "complementary",
            Self::Unknown => "none",
        }
    }
}

/// Accessibility actions that can be performed on a node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AccessibilityAction {
    /// Default action (click, press, activate)
    Default,
    /// Focus this node
    Focus,
    /// Blur (remove focus from) this node
    Blur,
    /// Expand a collapsed node
    Expand,
    /// Collapse an expanded node
    Collapse,
    /// Select this node
    Select,
    /// Set selection from anchor to this node
    SelectExtended,
    /// Add this node to selection
    SelectAdd,
    /// Scroll to make this node visible
    ScrollToMakeVisible,
    /// Set the text value
    SetTextValue,
    /// Set numeric value
    SetNumericValue,
    /// Increment a numeric value
    Increment,
    /// Decrement a numeric value
    Decrement,
}

/// State flags for accessibility nodes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct AccessibilityStateFlags(u32);

impl AccessibilityStateFlags {
    pub const NONE: Self = Self(0);
    pub const FOCUSED: Self = Self(1 << 0);
    pub const FOCUSABLE: Self = Self(1 << 1);
    pub const SELECTED: Self = Self(1 << 2);
    pub const SELECTABLE: Self = Self(1 << 3);
    pub const EXPANDED: Self = Self(1 << 4);
    pub const EXPANDABLE: Self = Self(1 << 5);
    pub const COLLAPSED: Self = Self(1 << 6);
    pub const CHECKED: Self = Self(1 << 7);
    pub const CHECKABLE: Self = Self(1 << 8);
    pub const INDETERMINATE: Self = Self(1 << 9);
    pub const DISABLED: Self = Self(1 << 10);
    pub const READONLY: Self = Self(1 << 11);
    pub const REQUIRED: Self = Self(1 << 12);
    pub const INVALID: Self = Self(1 << 13);
    pub const BUSY: Self = Self(1 << 14);
    pub const HIDDEN: Self = Self(1 << 15);
    pub const VISIBLE: Self = Self(1 << 16);
    pub const MODAL: Self = Self(1 << 17);
    pub const MULTILINE: Self = Self(1 << 18);
    pub const MULTISELECTABLE: Self = Self(1 << 19);
    pub const EDITABLE: Self = Self(1 << 20);
    pub const DEFAULT_BUTTON: Self = Self(1 << 21);
    pub const VISITED: Self = Self(1 << 22);
}

impl Default for AccessibilityStateFlags {
    fn default() -> Self {
        Self(0)
    }
}

impl std::ops::BitOr for AccessibilityStateFlags {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

impl std::ops::BitOrAssign for AccessibilityStateFlags {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

impl std::ops::BitAnd for AccessibilityStateFlags {
    type Output = bool;

    fn bitand(self, rhs: Self) -> bool {
        (self.0 & rhs.0) != 0
    }
}

impl AccessibilityStateFlags {
    /// Create new state flags
    pub fn new() -> Self {
        Self(0)
    }

    /// Check if focused
    pub fn focused(self) -> bool {
        self & Self::FOCUSED
    }

    /// Check if focusable
    pub fn focusable(self) -> bool {
        self & Self::FOCUSABLE
    }

    /// Check if selected
    pub fn selected(self) -> bool {
        self & Self::SELECTED
    }

    /// Check if disabled
    pub fn disabled(self) -> bool {
        self & Self::DISABLED
    }

    /// Check if hidden
    pub fn hidden(self) -> bool {
        self & Self::HIDDEN
    }

    /// Check if expanded
    pub fn expanded(self) -> bool {
        self & Self::EXPANDED
    }

    /// Check if collapsed
    pub fn collapsed(self) -> bool {
        self & Self::COLLAPSED
    }

    /// Check if checked
    pub fn checked(self) -> bool {
        self & Self::CHECKED
    }

    /// Check if invalid
    pub fn invalid(self) -> bool {
        self & Self::INVALID
    }
}

/// A single node in the accessibility tree.
///
/// Each node represents a semantic UI element and contains
/// all information needed by assistive technologies.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccessKitNode {
    /// Unique identifier for this node
    pub id: NodeId,
    /// Semantic role of this node
    pub role: AccessibilityRole,
    /// Accessible label (used by screen readers)
    pub label: String,
    /// Extended description of this element
    pub description: Option<String>,
    /// Value for text inputs, checkboxes, etc.
    pub value: Option<String>,
    /// Bounding rectangle in window coordinates
    pub bounds: Bounds,
    /// State flags for this node
    pub state: AccessibilityStateFlags,
    /// Child node IDs
    pub children: Vec<NodeId>,
    /// Parent node ID (None for root)
    pub parent: Option<NodeId>,
    /// Keyboard shortcuts for this element
    pub keyboard_shortcuts: Vec<String>,
    /// Additional attributes
    pub attributes: HashMap<String, String>,
}

impl Default for AccessKitNode {
    fn default() -> Self {
        Self {
            id: NodeId::default(),
            role: AccessibilityRole::default(),
            label: String::new(),
            description: None,
            value: None,
            bounds: Bounds::default(),
            state: AccessibilityStateFlags::default(),
            children: Vec::new(),
            parent: None,
            keyboard_shortcuts: Vec::new(),
            attributes: HashMap::new(),
        }
    }
}

impl AccessKitNode {
    /// Create a new accessibility node
    pub fn new(id: NodeId, role: AccessibilityRole) -> Self {
        Self {
            id,
            role,
            ..Self::default()
        }
    }

    /// Set the label
    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// Set the description
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Set the bounds
    pub fn with_bounds(mut self, bounds: Bounds) -> Self {
        self.bounds = bounds;
        self
    }

    /// Set the value
    pub fn with_value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Set the parent
    pub fn with_parent(mut self, parent: NodeId) -> Self {
        self.parent = Some(parent);
        self
    }

    /// Add a child
    pub fn add_child(&mut self, child: NodeId) {
        self.children.push(child);
    }

    /// Add a keyboard shortcut
    pub fn add_shortcut(&mut self, shortcut: impl Into<String>) {
        self.keyboard_shortcuts.push(shortcut.into());
    }

    /// Set a state flag
    pub fn set_state(&mut self, flag: AccessibilityStateFlags) {
        self.state |= flag;
    }

    /// Check if this node is focusable
    pub fn is_focusable(&self) -> bool {
        self.state.focusable() && !self.state.disabled()
    }

    /// Check if this node is interactive
    pub fn is_interactive(&self) -> bool {
        self.role.is_interactive() && !self.state.disabled()
    }

    /// Get the accessible name for screen readers
    pub fn accessible_name(&self) -> &str {
        if !self.label.is_empty() {
            &self.label
        } else if let Some(ref value) = self.value {
            value
        } else {
            ""
        }
    }

    /// Get all interactive descendants
    pub fn get_interactive_descendants(&self, tree: &AccessibilityTree) -> Vec<NodeId> {
        let mut result = Vec::new();
        for child_id in &self.children {
            if let Some(child) = tree.get(*child_id) {
                if child.is_interactive() {
                    result.push(*child_id);
                }
                result.extend(child.get_interactive_descendants(tree));
            }
        }
        result
    }
}

/// The accessibility tree structure.
///
/// Maintains the complete accessibility hierarchy for a window or application.
/// This tree is synchronized with the UI tree and provides the model for
/// accessibility APIs.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccessibilityTree {
    /// All nodes indexed by ID
    nodes: HashMap<NodeId, AccessKitNode>,
    /// Root node ID
    pub root: NodeId,
    /// Next available ID for new nodes
    next_id: u64,
}

impl Default for AccessibilityTree {
    fn default() -> Self {
        Self::new()
    }
}

impl AccessibilityTree {
    /// Create a new empty accessibility tree
    pub fn new() -> Self {
        let root_id = NodeId(0);
        let root = AccessKitNode::new(root_id, AccessibilityRole::RootGroup);
        let mut nodes = HashMap::new();
        nodes.insert(root_id, root);

        Self {
            nodes,
            root: root_id,
            next_id: 1,
        }
    }

    /// Generate a new unique node ID
    pub fn generate_id(&mut self) -> NodeId {
        let id = NodeId(self.next_id);
        self.next_id += 1;
        id
    }

    /// Get a node by ID
    pub fn get(&self, id: NodeId) -> Option<&AccessKitNode> {
        self.nodes.get(&id)
    }

    /// Get a mutable node by ID
    pub fn get_mut(&mut self, id: NodeId) -> Option<&mut AccessKitNode> {
        self.nodes.get_mut(&id)
    }

    /// Insert a new node
    pub fn insert(&mut self, node: AccessKitNode) {
        self.nodes.insert(node.id, node);
    }

    /// Remove a node and all its descendants
    pub fn remove(&mut self, id: NodeId) {
        if let Some(node) = self.nodes.remove(&id) {
            // Remove from parent's children
            if let Some(parent_id) = node.parent {
                if let Some(parent) = self.nodes.get_mut(&parent_id) {
                    parent.children.retain(|c| *c != id);
                }
            }
            // Remove descendants
            for child in node.children {
                self.remove(child);
            }
        }
    }

    /// Add a child node to a parent
    pub fn add_child(&mut self, parent_id: NodeId, child_id: NodeId) {
        if let (Some(parent), Some(child)) =
            (self.nodes.get_mut(&parent_id), self.nodes.get_mut(&child_id))
        {
            parent.children.push(child_id);
            child.parent = Some(parent_id);
        }
    }

    /// Get the focused node (if any)
    pub fn focused_node(&self) -> Option<&AccessKitNode> {
        self.nodes.values().find(|n| n.state.focused())
    }

    /// Set focus to a node
    pub fn set_focus(&mut self, id: NodeId) {
        // Clear focus from currently focused node
        if let Some(focused) = self.focused_node() {
            let focused_id = focused.id;
            if let Some(node) = self.nodes.get_mut(&focused_id) {
                node.state = node.state | AccessibilityStateFlags::FOCUSED;
                // Remove focused bit (workaround - need proper bit manipulation)
                node.state.0 ^= AccessibilityStateFlags::FOCUSED.0;
            }
        }

        // Set focus to new node
        if let Some(node) = self.nodes.get_mut(&id) {
            node.state |= AccessibilityStateFlags::FOCUSED;
        }
    }

    /// Build the accessibility tree from focusable widgets
    pub fn build_from_widgets(&mut self, widgets: &[AccessibleWidget]) {
        for widget in widgets {
            let node = self.create_node_from_widget(widget);
            self.insert(node);
        }
    }

    fn create_node_from_widget(&mut self, widget: &AccessibleWidget) -> AccessKitNode {
        let mut node = AccessKitNode::new(widget.id, widget.role)
            .with_label(&widget.label);

        if let Some(ref desc) = widget.description {
            node = node.with_description(desc);
        }

        if let Some(ref value) = widget.value {
            node = node.with_value(value);
        }

        node.bounds = widget.bounds;
        
        for flag in &widget.state_flags {
            node.set_state(*flag);
        }

        for shortcut in &widget.keyboard_shortcuts {
            node.add_shortcut(shortcut);
        }

        node
    }

    /// Get all focusable nodes in tree order
    pub fn focusable_nodes(&self) -> Vec<NodeId> {
        let mut result = Vec::new();
        self.collect_focusable(&self.root, &mut result);
        result
    }

    fn collect_focusable(&self, node_id: &NodeId, result: &mut Vec<NodeId>) {
        if let Some(node) = self.get(*node_id) {
            if node.is_focusable() {
                result.push(*node_id);
            }
            for child_id in &node.children {
                self.collect_focusable(child_id, result);
            }
        }
    }

    /// Update bounds for a node
    pub fn update_bounds(&mut self, id: NodeId, bounds: Bounds) {
        if let Some(node) = self.nodes.get_mut(&id) {
            node.bounds = bounds;
        }
    }

    /// Update state for a node
    pub fn update_state(&mut self, id: NodeId, state: AccessibilityStateFlags) {
        if let Some(node) = self.nodes.get_mut(&id) {
            node.state = state;
        }
    }

    /// Update value for a node
    pub fn update_value(&mut self, id: NodeId, value: String) {
        if let Some(node) = self.nodes.get_mut(&id) {
            node.value = Some(value);
        }
    }
}

/// A widget representation for building accessibility trees.
///
/// This is a simplified representation used to build the tree
/// from the UI layer.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccessibleWidget {
    /// Node ID
    pub id: NodeId,
    /// Role
    pub role: AccessibilityRole,
    /// Label
    pub label: String,
    /// Description
    pub description: Option<String>,
    /// Value
    pub value: Option<String>,
    /// Bounds
    pub bounds: Bounds,
    /// State flags
    pub state_flags: Vec<AccessibilityStateFlags>,
    /// Keyboard shortcuts
    pub keyboard_shortcuts: Vec<String>,
}

impl Default for AccessibleWidget {
    fn default() -> Self {
        Self {
            id: NodeId(0),
            role: AccessibilityRole::default(),
            label: String::new(),
            description: None,
            value: None,
            bounds: Bounds::default(),
            state_flags: Vec::new(),
            keyboard_shortcuts: Vec::new(),
        }
    }
}

/// Global accessibility state for the application.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccessibilityState {
    /// The accessibility tree
    pub tree: AccessibilityTree,
    /// Currently focused node
    pub focused_node: Option<NodeId>,
    /// Role mappings for custom elements
    pub custom_role_mappings: HashMap<String, AccessibilityRole>,
    /// Screen reader announcement queue
    pub announcements: Vec<String>,
}

impl Default for AccessibilityState {
    fn default() -> Self {
        Self {
            tree: AccessibilityTree::new(),
            focused_node: None,
            custom_role_mappings: HashMap::new(),
            announcements: Vec::new(),
        }
    }
}

impl AccessibilityState {
    /// Create new accessibility state
    pub fn new() -> Self {
        Self::default()
    }

    /// Focus a node
    pub fn focus_node(&mut self, id: NodeId) {
        self.tree.set_focus(id);
        self.focused_node = Some(id);
    }

    /// Announce a message to screen readers
    pub fn announce(&mut self, message: impl Into<String>) {
        self.announcements.push(message.into());
    }

    /// Clear announcements
    pub fn clear_announcements(&mut self) {
        self.announcements.clear();
    }

    /// Register a custom role mapping
    pub fn register_custom_role(&mut self, element_type: String, role: AccessibilityRole) {
        self.custom_role_mappings.insert(element_type, role);
    }

    /// Build the tree from widgets
    pub fn build_node_tree(&mut self, widgets: &[AccessibleWidget]) {
        self.tree.build_from_widgets(widgets);
    }

    /// Get next focusable node after given ID
    pub fn next_focusable(&self, current: NodeId) -> Option<NodeId> {
        let focusable = self.tree.focusable_nodes();
        let position = focusable.iter().position(|id| *id == current)?;
        focusable.get(position + 1).copied()
    }

    /// Get previous focusable node before given ID
    pub fn prev_focusable(&self, current: NodeId) -> Option<NodeId> {
        let focusable = self.tree.focusable_nodes();
        let position = focusable.iter().position(|id| *id == current)?;
        if position > 0 {
            Some(focusable[position - 1])
        } else {
            None
        }
    }

    /// Get first focusable node
    pub fn first_focusable(&self) -> Option<NodeId> {
        self.tree.focusable_nodes().first().copied()
    }

    /// Get last focusable node
    pub fn last_focusable(&self) -> Option<NodeId> {
        self.tree.focusable_nodes().last().copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_node_id_default() {
        let id = NodeId::default();
        assert_eq!(id.0, 0);
    }

    #[test]
    fn test_bounds_contains_point() {
        let bounds = Bounds::new(10.0, 20.0, 100.0, 50.0);
        assert!(bounds.contains_point(50.0, 40.0));
        assert!(bounds.contains_point(10.0, 20.0));
        assert!(!bounds.contains_point(5.0, 10.0));
        assert!(!bounds.contains_point(150.0, 100.0));
    }

    #[test]
    fn test_bounds_center() {
        let bounds = Bounds::new(0.0, 0.0, 100.0, 50.0);
        let (cx, cy) = bounds.center();
        assert_eq!(cx, 50.0);
        assert_eq!(cy, 25.0);
    }

    #[test]
    fn test_role_is_interactive() {
        assert!(AccessibilityRole::Button.is_interactive());
        assert!(AccessibilityRole::TextField.is_interactive());
        assert!(!AccessibilityRole::Text.is_interactive());
        assert!(!AccessibilityRole::Image.is_interactive());
    }

    #[test]
    fn test_role_is_text_input() {
        assert!(AccessibilityRole::TextField.is_text_input());
        assert!(AccessibilityRole::TextArea.is_text_input());
        assert!(!AccessibilityRole::Button.is_text_input());
    }

    #[test]
    fn test_role_aria_name() {
        assert_eq!(AccessibilityRole::Button.aria_name(), "button");
        assert_eq!(AccessibilityRole::TextField.aria_name(), "textbox");
        assert_eq!(AccessibilityRole::Checkbox.aria_name(), "checkbox");
    }

    #[test]
    fn test_state_flags() {
        let mut flags = AccessibilityStateFlags::new();
        flags |= AccessibilityStateFlags::FOCUSED;
        flags |= AccessibilityStateFlags::FOCUSABLE;

        assert!(flags.focused());
        assert!(flags.focusable());
        assert!(!flags.disabled());
        assert!(!flags.selected());
    }

    #[test]
    fn test_access_kit_node_builder() {
        let node = AccessKitNode::new(NodeId(1), AccessibilityRole::Button)
            .with_label("Click Me")
            .with_description("A clickable button")
            .with_bounds(Bounds::new(0.0, 0.0, 100.0, 40.0));

        assert_eq!(node.id.0, 1);
        assert_eq!(node.role, AccessibilityRole::Button);
        assert_eq!(node.label, "Click Me");
        assert_eq!(node.description, Some("A clickable button".to_string()));
    }

    #[test]
    fn test_node_focusable() {
        let mut node = AccessKitNode::new(NodeId(1), AccessibilityRole::Button);
        node.set_state(AccessibilityStateFlags::FOCUSABLE);
        
        assert!(node.is_focusable());
        
        node.set_state(AccessibilityStateFlags::DISABLED);
        assert!(!node.is_focusable());
    }

    #[test]
    fn test_tree_creation() {
        let tree = AccessibilityTree::new();
        assert!(tree.get(tree.root).is_some());
        assert_eq!(tree.root.0, 0);
    }

    #[test]
    fn test_tree_insert_and_get() {
        let mut tree = AccessibilityTree::new();
        let id = tree.generate_id();
        let node = AccessKitNode::new(id, AccessibilityRole::Button);
        
        tree.insert(node);
        
        assert!(tree.get(id).is_some());
        assert_eq!(tree.get(id).unwrap().role, AccessibilityRole::Button);
    }

    #[test]
    fn test_tree_generate_id() {
        let mut tree = AccessibilityTree::new();
        
        let id1 = tree.generate_id();
        let id2 = tree.generate_id();
        let id3 = tree.generate_id();
        
        assert_eq!(id1.0, 1);
        assert_eq!(id2.0, 2);
        assert_eq!(id3.0, 3);
    }

    #[test]
    fn test_tree_add_child() {
        let mut tree = AccessibilityTree::new();
        let parent_id = tree.generate_id();
        let child_id = tree.generate_id();
        
        tree.insert(AccessKitNode::new(parent_id, AccessibilityRole::Group));
        tree.insert(AccessKitNode::new(child_id, AccessibilityRole::Button));
        
        tree.add_child(tree.root, parent_id);
        tree.add_child(parent_id, child_id);
        
        let parent = tree.get(parent_id).unwrap();
        assert!(parent.children.contains(&child_id));
        
        let child = tree.get(child_id).unwrap();
        assert_eq!(child.parent, Some(parent_id));
    }

    #[test]
    fn test_tree_remove() {
        let mut tree = AccessibilityTree::new();
        let parent_id = tree.generate_id();
        let child_id = tree.generate_id();
        
        tree.insert(AccessKitNode::new(parent_id, AccessibilityRole::Group));
        tree.insert(AccessKitNode::new(child_id, AccessibilityRole::Button));
        tree.add_child(tree.root, parent_id);
        tree.add_child(parent_id, child_id);
        
        tree.remove(parent_id);
        
        assert!(tree.get(parent_id).is_none());
        assert!(tree.get(child_id).is_none());
    }

    #[test]
    fn test_tree_focus() {
        let mut tree = AccessibilityTree::new();
        let id = tree.generate_id();
        
        let mut node = AccessKitNode::new(id, AccessibilityRole::Button);
        node.set_state(AccessibilityStateFlags::FOCUSABLE);
        tree.insert(node);
        
        tree.set_focus(id);
        
        let node = tree.get(id).unwrap();
        assert!(node.state.focused());
    }

    #[test]
    fn test_tree_focusable_nodes() {
        let mut tree = AccessibilityTree::new();
        
        // Create root child (not focusable)
        let group_id = tree.generate_id();
        tree.insert(AccessKitNode::new(group_id, AccessibilityRole::Group));
        tree.add_child(tree.root, group_id);
        
        // Create focusable buttons
        let btn1_id = tree.generate_id();
        let mut btn1 = AccessKitNode::new(btn1_id, AccessibilityRole::Button);
        btn1.set_state(AccessibilityStateFlags::FOCUSABLE);
        tree.insert(btn1);
        tree.add_child(group_id, btn1_id);
        
        let btn2_id = tree.generate_id();
        let mut btn2 = AccessKitNode::new(btn2_id, AccessibilityRole::Button);
        btn2.set_state(AccessibilityStateFlags::FOCUSABLE);
        tree.insert(btn2);
        tree.add_child(group_id, btn2_id);
        
        let focusable = tree.focusable_nodes();
        assert_eq!(focusable.len(), 2);
        assert!(focusable.contains(&btn1_id));
        assert!(focusable.contains(&btn2_id));
    }

    #[test]
    fn test_accessibility_state_focus() {
        let mut state = AccessibilityState::new();
        let id = state.tree.generate_id();
        
        let mut node = AccessKitNode::new(id, AccessibilityRole::Button);
        node.set_state(AccessibilityStateFlags::FOCUSABLE);
        state.tree.insert(node);
        
        state.focus_node(id);
        
        assert_eq!(state.focused_node, Some(id));
    }

    #[test]
    fn test_accessibility_state_announcements() {
        let mut state = AccessibilityState::new();
        state.announce("Hello, world!");
        state.announce("Button clicked");
        
        assert_eq!(state.announcements.len(), 2);
        assert_eq!(state.announcements[0], "Hello, world!");
        
        state.clear_announcements();
        assert!(state.announcements.is_empty());
    }

    #[test]
    fn test_accessibility_state_navigation() {
        let mut state = AccessibilityState::new();
        
        // Create focusable nodes
        let btn1_id = state.tree.generate_id();
        let mut btn1 = AccessKitNode::new(btn1_id, AccessibilityRole::Button);
        btn1.set_state(AccessibilityStateFlags::FOCUSABLE);
        state.tree.insert(btn1);
        state.tree.add_child(state.tree.root, btn1_id);
        
        let btn2_id = state.tree.generate_id();
        let mut btn2 = AccessKitNode::new(btn2_id, AccessibilityRole::Button);
        btn2.set_state(AccessibilityStateFlags::FOCUSABLE);
        state.tree.insert(btn2);
        state.tree.add_child(state.tree.root, btn2_id);
        
        let btn3_id = state.tree.generate_id();
        let mut btn3 = AccessKitNode::new(btn3_id, AccessibilityRole::Button);
        btn3.set_state(AccessibilityStateFlags::FOCUSABLE);
        state.tree.insert(btn3);
        state.tree.add_child(state.tree.root, btn3_id);
        
        // Test navigation
        assert_eq!(state.first_focusable(), Some(btn1_id));
        assert_eq!(state.last_focusable(), Some(btn3_id));
        assert_eq!(state.next_focusable(btn1_id), Some(btn2_id));
        assert_eq!(state.prev_focusable(btn2_id), Some(btn1_id));
        assert!(state.next_focusable(btn3_id).is_none());
        assert!(state.prev_focusable(btn1_id).is_none());
    }

    #[test]
    fn test_accessible_name() {
        let node = AccessKitNode::new(NodeId(1), AccessibilityRole::Button)
            .with_label("Submit");
        assert_eq!(node.accessible_name(), "Submit");
        
        let node_with_value = AccessKitNode::new(NodeId(1), AccessibilityRole::TextField)
            .with_value("test@example.com");
        assert_eq!(node_with_value.accessible_name(), "test@example.com");
        
        let empty_node = AccessKitNode::new(NodeId(1), AccessibilityRole::Group);
        assert_eq!(empty_node.accessible_name(), "");
    }
}
