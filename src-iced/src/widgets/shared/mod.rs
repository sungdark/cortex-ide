//! Shared widgets and UI primitives.
//!
//! This module contains reusable UI components that follow the
//! design tokens from Figma specs, including icon systems and empty states.

pub mod badge;
pub mod button;
pub mod container;
pub mod empty_state;
pub mod file_icon;
pub mod folder_icon;
pub mod icon_registry;
pub mod input;
pub mod interactable;
pub mod text;

pub use badge::{pill_badge, status_badge, tag_badge};
pub use button::{
    centered_icon_button, ghost_button, icon_button, primary_button, secondary_button, ButtonState,
    ButtonStyle, ButtonStyleFn, IconRadius, IconSize,
};
pub use container::{
    auto_sized_container, card_container_style, elevated_container_style, panel_container_style,
    panel_with_header, scrollable_panel, surface_container_style,
};
pub use empty_state::{EmptyState, EmptyStateAction, EmptyStateBuilder};
pub use file_icon::FileIcon;
pub use folder_icon::FolderIcon;
pub use icon_registry::IconRegistry;
pub use input::{styled_input_style, styled_text_input};
pub use interactable::{Interactable, InteractionState};
pub use text::{
    hoverable_text_style, placeholder_text_style, primary_text_style, secondary_text_style,
    tertiary_text_style,
};
