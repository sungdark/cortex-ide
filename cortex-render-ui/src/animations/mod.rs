//! Animation framework for Cortex Render UI
//!
//! This module provides a comprehensive animation system including:
//! - Animation timing constants
//! - Easing functions
//! - Transition types (fade, slide, scale)
//! - Hover state transitions
//!
//! # Example
//! ```rust,ignore
//! use cortex_render_ui::animations::{FadeTransition, ANIMATION_DURATION_NORMAL};
//!
//! let fade = FadeTransition::new(ANIMATION_DURATION_NORMAL);
//! ```

pub mod transitions;

pub use transitions::{
    AnimationState, FadeTransition, HoverState, HoverTransition, ScaleTransition, SlideDirection,
    SlideTransition, Transition,
};

// =============================================================================
// ANIMATION TIMING CONSTANTS (from design spec)
// =============================================================================

/// Fast animation duration (100ms) - Used for micro-interactions
/// Examples: Button hover, checkbox toggle, quick state changes
pub const ANIMATION_DURATION_FAST: u64 = 100;

/// Normal animation duration (200ms) - Default for most transitions
/// Examples: Panel expand/collapse, modal appear, dropdown open
pub const ANIMATION_DURATION_NORMAL: u64 = 200;

/// Slow animation duration (400ms) - For deliberate, attention-grabbing effects
/// Examples: Screen transitions, large content reveals, drag-and-drop settle
pub const ANIMATION_DURATION_SLOW: u64 = 400;

/// Extra slow animation duration (800ms) - For emphasis animations
/// Examples: Full-screen overlays, complex multi-stage animations
pub const ANIMATION_DURATION_EXTRA_SLOW: u64 = 800;

// =============================================================================
// EASING FUNCTIONS
// =============================================================================

/// Standard ease-in-out curve (Material Design inspired)
/// Smooth acceleration and deceleration
pub const EASE_IN_OUT: &str = "cubic-bezier(0.4, 0, 0.2, 1)";

/// Ease-out curve for elements entering the screen
/// Quick start, gentle stop
pub const EASE_OUT: &str = "cubic-bezier(0, 0, 0.2, 1)";

/// Ease-in curve for elements leaving the screen
/// Gentle start, quick stop
pub const EASE_IN: &str = "cubic-bezier(0.4, 0, 1, 1)";

/// Bounce easing for playful interactions
/// Overshoots and settles
pub const EASE_BOUNCE: &str = "cubic-bezier(0.68, -0.55, 0.265, 1.55)";

/// Linear timing for continuous animations
/// Constant speed throughout
pub const EASE_LINEAR: &str = "linear";

// =============================================================================
// SCALE CONSTANTS
// =============================================================================

/// Scale factor for subtle hover effects
pub const SCALE_HOVER: f32 = 1.02;

/// Scale factor for pressed/active states
pub const SCALE_PRESSED: f32 = 0.98;

/// Scale factor for emphasis (e.g., selected items)
pub const SCALE_EMPHASIS: f32 = 1.05;

/// Scale factor for minimap/preview states
pub const SCALE_MINIMAP: f32 = 0.85;

// =============================================================================
// OPACITY CONSTANTS
// =============================================================================

/// Default hidden opacity (fully transparent)
pub const OPACITY_HIDDEN: f32 = 0.0;

/// Default visible opacity (fully opaque)
pub const OPACITY_VISIBLE: f32 = 1.0;

/// Opacity for disabled states
pub const OPACITY_DISABLED: f32 = 0.5;

/// Opacity for hover states
pub const OPACITY_HOVER: f32 = 0.85;

/// Opacity for background overlays
pub const OPACITY_OVERLAY: f32 = 0.6;

// =============================================================================
// SLIDE DISTANCE CONSTANTS
// =============================================================================

/// Small slide distance for subtle transitions
pub const SLIDE_DISTANCE_SMALL: f32 = 8.0;

/// Default slide distance for panel transitions
pub const SLIDE_DISTANCE_DEFAULT: f32 = 16.0;

/// Large slide distance for full panel reveals
pub const SLIDE_DISTANCE_LARGE: f32 = 32.0;

/// Full-width slide for screen transitions
pub const SLIDE_DISTANCE_FULL: f32 = 100.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn animation_durations_ordered() {
        assert!(ANIMATION_DURATION_FAST < ANIMATION_DURATION_NORMAL);
        assert!(ANIMATION_DURATION_NORMAL < ANIMATION_DURATION_SLOW);
        assert!(ANIMATION_DURATION_SLOW < ANIMATION_DURATION_EXTRA_SLOW);
    }

    #[test]
    fn animation_durations_values() {
        assert_eq!(ANIMATION_DURATION_FAST, 100);
        assert_eq!(ANIMATION_DURATION_NORMAL, 200);
        assert_eq!(ANIMATION_DURATION_SLOW, 400);
        assert_eq!(ANIMATION_DURATION_EXTRA_SLOW, 800);
    }

    #[test]
    fn easing_functions_format() {
        assert!(EASE_IN_OUT.starts_with("cubic-bezier"));
        assert!(EASE_OUT.starts_with("cubic-bezier"));
        assert!(EASE_IN.starts_with("cubic-bezier"));
        assert!(EASE_BOUNCE.starts_with("cubic-bezier"));
        assert_eq!(EASE_LINEAR, "linear");
    }

    #[test]
    fn scale_values_valid() {
        assert!(SCALE_HOVER > 1.0);
        assert!(SCALE_PRESSED < 1.0);
        assert!(SCALE_EMPHASIS > SCALE_HOVER);
        assert!(SCALE_MINIMAP < 1.0);
    }

    #[test]
    fn opacity_values_valid() {
        assert_eq!(OPACITY_HIDDEN, 0.0);
        assert_eq!(OPACITY_VISIBLE, 1.0);
        assert!(OPACITY_DISABLED > OPACITY_HIDDEN && OPACITY_DISABLED < OPACITY_VISIBLE);
        assert!(OPACITY_HOVER > OPACITY_DISABLED);
    }

    #[test]
    fn slide_distances_ordered() {
        assert!(SLIDE_DISTANCE_SMALL < SLIDE_DISTANCE_DEFAULT);
        assert!(SLIDE_DISTANCE_DEFAULT < SLIDE_DISTANCE_LARGE);
        assert!(SLIDE_DISTANCE_LARGE < SLIDE_DISTANCE_FULL);
    }
}
