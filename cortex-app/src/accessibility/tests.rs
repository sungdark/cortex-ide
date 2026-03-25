//! Accessibility Verification Tests
//!
//! This module provides comprehensive tests for accessibility verification.
//! These tests ensure that all interactive elements have proper accessibility
//! labels, tab order is correct, and focus indicators are visible.

use super::accesskit::{
    AccessibilityRole, AccessibilityStateFlags, AccessKitNode, AccessibilityTree, AccessibilityState,
    Bounds, NodeId, AccessibleWidget,
};
use super::focus::{FocusManager, FocusScope, FocusableInfo, FocusIndicator, FocusStyle};
use super::keyboard_nav::{
    FocusRing, KeyboardNavigationState, NavigationDirection, NavigationMode,
};
use super::widget_a11y::{
    builders, KeyboardShortcut, LiveRegionMode, WidgetAccessibility, A11yExtensions,
    AccessibleWidgetWrapper,
};

// ============================================================================
// Test: All interactive elements have accessible labels
// ============================================================================

#[test]
fn test_all_buttons_have_labels() {
    let button = builders::button("Submit");
    assert!(
        !button.label.is_empty(),
        "Button must have an accessible label"
    );
    assert_eq!(button.role, AccessibilityRole::Button);
}

#[test]
fn test_all_text_fields_have_labels() {
    let text_field = builders::text_field("Email Address");
    assert!(
        !text_field.label.is_empty(),
        "Text field must have an accessible label"
    );
    assert_eq!(text_field.role, AccessibilityRole::TextField);
}

#[test]
fn test_all_checkboxes_have_labels() {
    let checkbox = builders::checkbox("Accept Terms", false);
    assert!(
        !checkbox.label.is_empty(),
        "Checkbox must have an accessible label"
    );
    assert_eq!(checkbox.role, AccessibilityRole::Checkbox);
}

#[test]
fn test_all_menu_items_have_labels() {
    let menu_item = builders::menu_item("File");
    assert!(
        !menu_item.label.is_empty(),
        "Menu item must have an accessible label"
    );
    assert_eq!(menu_item.role, AccessibilityRole::MenuItem);
}

#[test]
fn test_all_tabs_have_labels() {
    let tab = builders::tab("Settings");
    assert!(
        !tab.label.is_empty(),
        "Tab must have an accessible label"
    );
    assert_eq!(tab.role, AccessibilityRole::Tab);
}

#[test]
fn test_all_tree_items_have_labels() {
    let tree_item = builders::tree_item("Documents", false);
    assert!(
        !tree_item.label.is_empty(),
        "Tree item must have an accessible label"
    );
    assert_eq!(tree_item.role, AccessibilityRole::TreeItem);
}

#[test]
fn test_all_links_have_labels() {
    let link = builders::link("Learn More");
    assert!(
        !link.label.is_empty(),
        "Link must have an accessible label"
    );
    assert_eq!(link.role, AccessibilityRole::Link);
}

#[test]
fn test_all_images_have_alt_text() {
    let image = builders::image("Company Logo");
    assert!(
        !image.label.is_empty(),
        "Image must have alt text"
    );
    assert_eq!(image.role, AccessibilityRole::Image);
}

#[test]
fn test_needs_label_detection() {
    let empty_button = WidgetAccessibility::button("");
    assert!(
        empty_button.needs_label(),
        "Button with empty label should need label"
    );

    let labeled_button = WidgetAccessibility::button("Click Me");
    assert!(
        !labeled_button.needs_label(),
        "Button with label should not need label"
    );

    let text = WidgetAccessibility::new(AccessibilityRole::Text);
    assert!(
        !text.needs_label(),
        "Non-interactive text should not need label"
    );
}

// ============================================================================
// Test: Tab navigation order is correct
// ============================================================================

#[test]
fn test_tab_order_preserves_sequence() {
    let mut nav = KeyboardNavigationState::new();
    let id1 = NodeId(1);
    let id2 = NodeId(2);
    let id3 = NodeId(3);

    nav.register_focusable(id1, AccessibilityRole::Button);
    nav.register_focusable(id2, AccessibilityRole::Button);
    nav.register_focusable(id3, AccessibilityRole::Button);

    assert_eq!(nav.focusable_widgets.len(), 3);
    assert_eq!(nav.focusable_widgets[0], id1);
    assert_eq!(nav.focusable_widgets[1], id2);
    assert_eq!(nav.focusable_widgets[2], id3);
}

#[test]
fn test_focus_next_follows_tab_order() {
    let mut nav = KeyboardNavigationState::new();
    let id1 = NodeId(1);
    let id2 = NodeId(2);
    let id3 = NodeId(3);

    nav.register_focusable(id1, AccessibilityRole::Button);
    nav.register_focusable(id2, AccessibilityRole::TextField);
    nav.register_focusable(id3, AccessibilityRole::Button);

    nav.focus_first();
    assert_eq!(nav.current_focus, Some(id1));

    nav.focus_next();
    assert_eq!(nav.current_focus, Some(id2));

    nav.focus_next();
    assert_eq!(nav.current_focus, Some(id3));
}

#[test]
fn test_focus_previous_wraps_correctly() {
    let mut nav = KeyboardNavigationState::new();
    let id1 = NodeId(1);
    let id2 = NodeId(2);
    let id3 = NodeId(3);

    nav.register_focusable(id1, AccessibilityRole::Button);
    nav.register_focusable(id2, AccessibilityRole::Button);
    nav.register_focusable(id3, AccessibilityRole::Button);

    nav.set_focus(id1);
    nav.focus_previous();
    assert_eq!(nav.current_focus, Some(id3));
}

#[test]
fn test_focus_ring_tab_index_ordering() {
    let mut ring = FocusRing::new();
    let id1 = NodeId(1);
    let id2 = NodeId(2);
    let id3 = NodeId(3);

    ring.add_to_order(id1, Some(3));
    ring.add_to_order(id2, Some(1));
    ring.add_to_order(id3, Some(2));

    assert_eq!(ring.focus_order, vec![id2, id3, id1]);
}

#[test]
fn test_focus_ring_negative_tab_index_excluded() {
    let mut ring = FocusRing::new();
    let id1 = NodeId(1);
    let id2 = NodeId(2);

    ring.add_to_order(id1, Some(0));
    ring.add_to_order(id2, Some(-1));

    assert_eq!(ring.focus_order.len(), 1);
    assert_eq!(ring.focus_order[0], id1);
}

#[test]
fn test_move_focus_direction() {
    let mut nav = KeyboardNavigationState::new();
    let id1 = NodeId(1);
    let id2 = NodeId(2);

    nav.register_focusable(id1, AccessibilityRole::Button);
    nav.register_focusable(id2, AccessibilityRole::Button);

    let next = nav.move_focus(NavigationDirection::Next);
    assert_eq!(next, Some(id1));

    let next = nav.move_focus(NavigationDirection::Next);
    assert_eq!(next, Some(id2));

    let prev = nav.move_focus(NavigationDirection::Previous);
    assert_eq!(prev, Some(id1));

    let last = nav.move_focus(NavigationDirection::Last);
    assert_eq!(last, Some(id2));

    let first = nav.move_focus(NavigationDirection::First);
    assert_eq!(first, Some(id1));
}

// ============================================================================
// Test: Focus indicators are visible
// ============================================================================

#[test]
fn test_focus_indicator_default_visible() {
    let indicator = FocusIndicator::new();
    assert!(
        indicator.enabled,
        "Focus indicator should be visible by default"
    );
}

#[test]
fn test_focus_ring_default_visible() {
    let ring = FocusRing::new();
    assert!(
        ring.visible,
        "Focus ring should be visible by default"
    );
}

#[test]
fn test_focus_indicator_can_be_disabled() {
    let mut indicator = FocusIndicator::new();
    indicator.disable();
    assert!(
        !indicator.enabled,
        "Focus indicator should be disabled after disable()"
    );

    indicator.enable();
    assert!(
        indicator.enabled,
        "Focus indicator should be enabled after enable()"
    );
}

#[test]
fn test_focus_ring_styles() {
    let solid = FocusStyle::Solid;
    let dotted = FocusStyle::Dotted;
    let dashed = FocusStyle::Dashed;
    let double = FocusStyle::Double;
    let none = FocusStyle::None;

    assert_ne!(solid, dotted);
    assert_ne!(dotted, dashed);
    assert_ne!(dashed, double);
    assert_ne!(double, none);
}

#[test]
fn test_focus_indicator_customization() {
    let mut indicator = FocusIndicator::new();
    indicator.set_color("#ff6600");
    indicator.set_width(3.0);
    indicator.set_style(FocusStyle::Dashed);

    assert_eq!(indicator.color, "#ff6600");
    assert_eq!(indicator.width, 3.0);
    assert_eq!(indicator.style, FocusStyle::Dashed);
}

#[test]
fn test_focus_ring_customization() {
    let mut ring = FocusRing::new();
    ring.set_color("#007bff");
    ring.set_width(3.0);
    ring.set_offset(1.0);

    assert_eq!(ring.color, "#007bff");
    assert_eq!(ring.width, 3.0);
    assert_eq!(ring.offset, 1.0);
}

// ============================================================================
// Test: Keyboard shortcuts work
// ============================================================================

#[test]
fn test_keyboard_shortcut_creation() {
    let ctrl_s = KeyboardShortcut::ctrl("S");
    assert_eq!(ctrl_s.to_string(), "Ctrl+S");

    let alt_f4 = KeyboardShortcut::alt("F4");
    assert_eq!(alt_f4.to_string(), "Alt+F4");

    let ctrl_shift_k = KeyboardShortcut::ctrl_shift("K");
    assert_eq!(ctrl_shift_k.to_string(), "Ctrl+Shift+K");

    let cmd_q = KeyboardShortcut::cmd("Q");
    assert_eq!(cmd_q.to_string(), "Meta+Q");
}

#[test]
fn test_keyboard_shortcut_matching() {
    let shortcut = KeyboardShortcut::ctrl("S");

    assert!(shortcut.matches("s", true, false, false, false));
    assert!(shortcut.matches("S", true, false, false, false));
    assert!(!shortcut.matches("s", false, false, false, false));
    assert!(!shortcut.matches("s", true, true, false, false));
}

#[test]
fn test_widget_keyboard_shortcuts() {
    let menu_item = builders::menu_item("Save")
        .with_shortcut(KeyboardShortcut::ctrl("S"));

    assert_eq!(menu_item.keyboard_shortcuts.len(), 1);
    assert_eq!(menu_item.keyboard_shortcuts[0].to_string(), "Ctrl+S");
}

#[test]
fn test_multiple_keyboard_shortcuts() {
    let text_field = WidgetAccessibility::text_field("Search")
        .with_shortcut(KeyboardShortcut::ctrl("F"))
        .with_shortcut(KeyboardShortcut::new("/"));

    assert_eq!(text_field.keyboard_shortcuts.len(), 2);
}

#[test]
fn test_keyboard_shortcut_with_description() {
    let shortcut = KeyboardShortcut::ctrl("S")
        .with_description("Save current file");

    assert_eq!(shortcut.description, Some("Save current file".to_string()));
}

// ============================================================================
// Test: Accessibility tree完整性
// ============================================================================

#[test]
fn test_accessibility_tree_builds_correctly() {
    let mut tree = AccessibilityTree::new();

    let btn_id = tree.generate_id();
    let btn = AccessKitNode::new(btn_id, AccessibilityRole::Button)
        .with_label("Click Me")
        .with_bounds(Bounds::new(0.0, 0.0, 100.0, 40.0));

    tree.insert(btn);
    assert!(tree.get(btn_id).is_some());
}

#[test]
fn test_accessibility_state_navigation() {
    let mut state = AccessibilityState::new();

    for i in 1..=3 {
        let id = state.tree.generate_id();
        let mut node = AccessKitNode::new(id, AccessibilityRole::Button);
        node.set_state(AccessibilityStateFlags::FOCUSABLE);
        state.tree.insert(node);
        state.tree.add_child(state.tree.root, id);
    }

    let first = state.first_focusable();
    assert!(first.is_some());

    if let Some(first_id) = first {
        assert_eq!(state.next_focusable(first_id), state.last_focusable().and_then(|last| state.prev_focusable(last)));
    }
}

// ============================================================================
// Test: Focus trap for modals
// ============================================================================

#[test]
fn test_focus_trap_creation() {
    let mut nav = KeyboardNavigationState::new();
    let trap_id = NodeId(100);
    let id1 = NodeId(1);
    let id2 = NodeId(2);

    nav.create_focus_trap(trap_id, true);
    nav.add_to_trap(trap_id, id1);
    nav.add_to_trap(trap_id, id2);

    assert!(nav.focus_traps.contains_key(&trap_id));
}

#[test]
fn test_focus_trap_activation() {
    let mut nav = KeyboardNavigationState::new();
    let trap_id = NodeId(100);
    let id1 = NodeId(1);
    let id2 = NodeId(2);

    nav.register_focusable(id1, AccessibilityRole::Button);
    nav.register_focusable(id2, AccessibilityRole::Button);
    nav.create_focus_trap(trap_id, true);
    nav.add_to_trap(trap_id, id1);
    nav.add_to_trap(trap_id, id2);

    nav.set_focus(NodeId(999));
    nav.enter_focus_trap(trap_id);

    assert_eq!(nav.current_focus, Some(id1));
}

#[test]
fn test_focus_trap_prevents_escape() {
    let mut nav = KeyboardNavigationState::new();
    let trap_id = NodeId(100);
    let id1 = NodeId(1);
    let id2 = NodeId(2);

    nav.create_focus_trap(trap_id, true);
    nav.add_to_trap(trap_id, id1);
    nav.add_to_trap(trap_id, id2);

    nav.enter_focus_trap(trap_id);

    nav.focus_next();
    assert_eq!(nav.current_focus, Some(id2));

    nav.focus_next();
    assert_eq!(nav.current_focus, Some(id1));
}

// ============================================================================
// Test: Live regions for announcements
// ============================================================================

#[test]
fn test_live_region_polite() {
    let status = builders::status_bar();
    assert_eq!(status.live_region, LiveRegionMode::Polite);
}

#[test]
fn test_live_region_assertive() {
    let alert = builders::alert("Error occurred");
    assert_eq!(alert.live_region, LiveRegionMode::Assertive);
}

#[test]
fn test_dialog_live_region() {
    let dialog = builders::dialog("Confirm", true);
    assert_eq!(dialog.live_region, LiveRegionMode::Assertive);
}

// ============================================================================
// Test: ARIA attributes
// ============================================================================

#[test]
fn test_aria_attributes_set() {
    let text_field = WidgetAccessibility::text_field("Email")
        .with_aria("autocomplete", "email")
        .with_aria("required", "true");

    assert_eq!(
        text_field.aria_attributes.get("autocomplete"),
        Some(&"email".to_string())
    );
    assert_eq!(
        text_field.aria_attributes.get("required"),
        Some(&"true".to_string())
    );
}

#[test]
fn test_progress_bar_aria_values() {
    let progress = builders::progress_bar("Upload", 50.0, 100.0);

    assert_eq!(
        progress.aria_attributes.get("valuenow"),
        Some(&"50".to_string())
    );
    assert_eq!(
        progress.aria_attributes.get("valuemin"),
        Some(&"0".to_string())
    );
    assert_eq!(
        progress.aria_attributes.get("valuemax"),
        Some(&"100".to_string())
    );
}

// ============================================================================
// Test: Focus manager integration
// ============================================================================

#[test]
fn test_focus_manager_lifecycle() {
    let mut manager = FocusManager::new();
    let id1 = NodeId(1);
    let id2 = NodeId(2);

    manager.register(id1, FocusableInfo::new(AccessibilityRole::Button));
    manager.register(id2, FocusableInfo::new(AccessibilityRole::Button));

    assert_eq!(manager.get_focusable_count(), 2);

    manager.set_focus(id1);
    assert_eq!(manager.get_focus(), Some(id1));

    manager.unregister(id1);
    assert_eq!(manager.get_focusable_count(), 1);
}

#[test]
fn test_focus_manager_scope_navigation() {
    let mut manager = FocusManager::new();
    let id1 = NodeId(1);
    let id2 = NodeId(2);
    let scope_id = NodeId(100);

    manager.register(id1, FocusableInfo::new(AccessibilityRole::Button));
    manager.register(id2, FocusableInfo::new(AccessibilityRole::Button));

    let mut scope = FocusScope::new(scope_id);
    scope.add_element(id1);
    scope.add_element(id2);
    manager.create_scope(scope);

    manager.push_scope(scope_id);
    manager.focus_first();

    assert_eq!(manager.get_focus(), Some(id1));

    manager.pop_scope();
}

#[test]
fn test_focusable_info_validation() {
    let valid = FocusableInfo::new(AccessibilityRole::Button);
    assert!(valid.can_focus());

    let disabled = FocusableInfo::new(AccessibilityRole::Button)
        .with_enabled(false);
    assert!(!disabled.can_focus());

    let hidden = FocusableInfo::new(AccessibilityRole::Button)
        .with_visible(false);
    assert!(!hidden.can_focus());

    let not_focusable = FocusableInfo::new(AccessibilityRole::Button)
        .with_focusable(false);
    assert!(!not_focusable.can_focus());
}

// ============================================================================
// Test: Role mappings
// ============================================================================

#[test]
fn test_role_aria_names() {
    assert_eq!(AccessibilityRole::Button.aria_name(), "button");
    assert_eq!(AccessibilityRole::TextField.aria_name(), "textbox");
    assert_eq!(AccessibilityRole::Checkbox.aria_name(), "checkbox");
    assert_eq!(AccessibilityRole::Tab.aria_name(), "tab");
    assert_eq!(AccessibilityRole::MenuItem.aria_name(), "menuitem");
}

#[test]
fn test_role_categories() {
    assert!(AccessibilityRole::Button.is_interactive());
    assert!(AccessibilityRole::TextField.is_text_input());
    assert!(AccessibilityRole::List.is_container());

    assert!(!AccessibilityRole::Text.is_interactive());
    assert!(!AccessibilityRole::Button.is_text_input());
    assert!(!AccessibilityRole::Button.is_container());
}

// ============================================================================
// Test: Bounds calculation
// ============================================================================

#[test]
fn test_bounds_point_containment() {
    let bounds = Bounds::new(10.0, 20.0, 100.0, 50.0);

    assert!(bounds.contains_point(50.0, 40.0));
    assert!(bounds.contains_point(10.0, 20.0));
    assert!(bounds.contains_point(110.0, 70.0));
    assert!(!bounds.contains_point(5.0, 10.0));
    assert!(!bounds.contains_point(150.0, 100.0));
}

#[test]
fn test_bounds_center_calculation() {
    let bounds = Bounds::new(0.0, 0.0, 100.0, 60.0);
    let (cx, cy) = bounds.center();

    assert_eq!(cx, 50.0);
    assert_eq!(cy, 30.0);
}
