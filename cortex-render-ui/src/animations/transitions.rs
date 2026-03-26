use crate::animations::{
    ANIMATION_DURATION_NORMAL, EASE_IN_OUT, EASE_OUT, OPACITY_HIDDEN, OPACITY_VISIBLE, SCALE_HOVER,
    SCALE_PRESSED, SLIDE_DISTANCE_DEFAULT,
};

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum AnimationState {
    #[default]
    Idle,
    Running {
        progress: f32,
        start_time: u64,
    },
    Completed,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SlideDirection {
    Up,
    Down,
    Left,
    Right,
}

impl Default for SlideDirection {
    fn default() -> Self {
        Self::Up
    }
}

pub trait Transition {
    fn duration_ms(&self) -> u64;
    fn easing(&self) -> &str;
    fn interpolate(&self, progress: f32) -> f32;
}

#[derive(Debug, Clone)]
pub struct FadeTransition {
    pub duration_ms: u64,
    pub easing: String,
    pub start_opacity: f32,
    pub end_opacity: f32,
}

impl FadeTransition {
    pub fn new(duration_ms: u64) -> Self {
        Self {
            duration_ms,
            easing: EASE_OUT.to_string(),
            start_opacity: OPACITY_HIDDEN,
            end_opacity: OPACITY_VISIBLE,
        }
    }

    pub fn with_easing(mut self, easing: impl Into<String>) -> Self {
        self.easing = easing.into();
        self
    }

    pub fn with_opacity(mut self, start: f32, end: f32) -> Self {
        self.start_opacity = start;
        self.end_opacity = end;
        self
    }

    pub fn fade_in() -> Self {
        Self::new(ANIMATION_DURATION_NORMAL).with_opacity(OPACITY_HIDDEN, OPACITY_VISIBLE)
    }

    pub fn fade_out() -> Self {
        Self::new(ANIMATION_DURATION_NORMAL).with_opacity(OPACITY_VISIBLE, OPACITY_HIDDEN)
    }

    pub fn compute_opacity(&self, progress: f32) -> f32 {
        let clamped_progress = progress.clamp(0.0, 1.0);
        self.start_opacity + (self.end_opacity - self.start_opacity) * clamped_progress
    }
}

impl Default for FadeTransition {
    fn default() -> Self {
        Self::new(ANIMATION_DURATION_NORMAL)
    }
}

impl Transition for FadeTransition {
    fn duration_ms(&self) -> u64 {
        self.duration_ms
    }

    fn easing(&self) -> &str {
        &self.easing
    }

    fn interpolate(&self, progress: f32) -> f32 {
        self.compute_opacity(progress)
    }
}

#[derive(Debug, Clone)]
pub struct SlideTransition {
    pub duration_ms: u64,
    pub easing: String,
    pub direction: SlideDirection,
    pub distance: f32,
}

impl SlideTransition {
    pub fn new(duration_ms: u64) -> Self {
        Self {
            duration_ms,
            easing: EASE_IN_OUT.to_string(),
            direction: SlideDirection::default(),
            distance: SLIDE_DISTANCE_DEFAULT,
        }
    }

    pub fn direction(mut self, direction: SlideDirection) -> Self {
        self.direction = direction;
        self
    }

    pub fn distance(mut self, distance: f32) -> Self {
        self.distance = distance;
        self
    }

    pub fn slide_up() -> Self {
        Self::new(ANIMATION_DURATION_NORMAL).direction(SlideDirection::Up)
    }

    pub fn slide_down() -> Self {
        Self::new(ANIMATION_DURATION_NORMAL).direction(SlideDirection::Down)
    }

    pub fn slide_left() -> Self {
        Self::new(ANIMATION_DURATION_NORMAL).direction(SlideDirection::Left)
    }

    pub fn slide_right() -> Self {
        Self::new(ANIMATION_DURATION_NORMAL).direction(SlideDirection::Right)
    }

    pub fn compute_offset(&self, progress: f32) -> (f32, f32) {
        let clamped_progress = progress.clamp(0.0, 1.0);
        let offset = self.distance * (1.0 - clamped_progress);

        match self.direction {
            SlideDirection::Up => (0.0, offset),
            SlideDirection::Down => (0.0, -offset),
            SlideDirection::Left => (offset, 0.0),
            SlideDirection::Right => (-offset, 0.0),
        }
    }
}

impl Default for SlideTransition {
    fn default() -> Self {
        Self::new(ANIMATION_DURATION_NORMAL)
    }
}

impl Transition for SlideTransition {
    fn duration_ms(&self) -> u64 {
        self.duration_ms
    }

    fn easing(&self) -> &str {
        &self.easing
    }

    fn interpolate(&self, progress: f32) -> f32 {
        progress.clamp(0.0, 1.0)
    }
}

#[derive(Debug, Clone)]
pub struct ScaleTransition {
    pub duration_ms: u64,
    pub easing: String,
    pub from_scale: f32,
    pub to_scale: f32,
}

impl ScaleTransition {
    pub fn new(duration_ms: u64) -> Self {
        Self {
            duration_ms,
            easing: EASE_OUT.to_string(),
            from_scale: SCALE_PRESSED,
            to_scale: SCALE_HOVER,
        }
    }

    pub fn from(mut self, scale: f32) -> Self {
        self.from_scale = scale;
        self
    }

    pub fn to(mut self, scale: f32) -> Self {
        self.to_scale = scale;
        self
    }

    pub fn grow() -> Self {
        Self::new(ANIMATION_DURATION_NORMAL)
            .from(1.0)
            .to(SCALE_HOVER)
    }

    pub fn shrink() -> Self {
        Self::new(ANIMATION_DURATION_NORMAL)
            .from(1.0)
            .to(SCALE_PRESSED)
    }

    pub fn compute_scale(&self, progress: f32) -> f32 {
        let clamped_progress = progress.clamp(0.0, 1.0);
        self.from_scale + (self.to_scale - self.from_scale) * clamped_progress
    }
}

impl Default for ScaleTransition {
    fn default() -> Self {
        Self::new(ANIMATION_DURATION_NORMAL)
    }
}

impl Transition for ScaleTransition {
    fn duration_ms(&self) -> u64 {
        self.duration_ms
    }

    fn easing(&self) -> &str {
        &self.easing
    }

    fn interpolate(&self, progress: f32) -> f32 {
        self.compute_scale(progress)
    }
}

#[derive(Debug, Clone)]
pub struct HoverTransition {
    pub scale_transition: ScaleTransition,
    pub fade_transition: FadeTransition,
    pub is_hovering: bool,
}

impl HoverTransition {
    pub fn new() -> Self {
        Self {
            scale_transition: ScaleTransition::grow(),
            fade_transition: FadeTransition::fade_in(),
            is_hovering: false,
        }
    }

    pub fn set_hovering(&mut self, hovering: bool) {
        self.is_hovering = hovering;
    }

    pub fn compute_state(&self, progress: f32) -> HoverState {
        let clamped_progress = progress.clamp(0.0, 1.0);
        let scale = self.scale_transition.compute_scale(clamped_progress);
        let opacity = self.fade_transition.compute_opacity(clamped_progress);

        HoverState { scale, opacity }
    }
}

impl Default for HoverTransition {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Copy)]
pub struct HoverState {
    pub scale: f32,
    pub opacity: f32,
}

impl Default for HoverState {
    fn default() -> Self {
        Self {
            scale: 1.0,
            opacity: OPACITY_VISIBLE,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fade_transition_default() {
        let fade = FadeTransition::default();
        assert_eq!(fade.duration_ms, ANIMATION_DURATION_NORMAL);
        assert_eq!(fade.start_opacity, OPACITY_HIDDEN);
        assert_eq!(fade.end_opacity, OPACITY_VISIBLE);
    }

    #[test]
    fn fade_transition_compute_opacity() {
        let fade = FadeTransition::fade_in();
        assert_eq!(fade.compute_opacity(0.0), 0.0);
        assert_eq!(fade.compute_opacity(1.0), 1.0);
        assert!((fade.compute_opacity(0.5) - 0.5).abs() < f32::EPSILON);
    }

    #[test]
    fn fade_transition_clamped() {
        let fade = FadeTransition::fade_in();
        assert_eq!(fade.compute_opacity(-0.5), 0.0);
        assert_eq!(fade.compute_opacity(1.5), 1.0);
    }

    #[test]
    fn slide_transition_default() {
        let slide = SlideTransition::default();
        assert_eq!(slide.duration_ms, ANIMATION_DURATION_NORMAL);
        assert_eq!(slide.direction, SlideDirection::Up);
    }

    #[test]
    fn slide_transition_directions() {
        let up = SlideTransition::slide_up();
        let down = SlideTransition::slide_down();
        let left = SlideTransition::slide_left();
        let right = SlideTransition::slide_right();

        assert_eq!(up.direction, SlideDirection::Up);
        assert_eq!(down.direction, SlideDirection::Down);
        assert_eq!(left.direction, SlideDirection::Left);
        assert_eq!(right.direction, SlideDirection::Right);
    }

    #[test]
    fn slide_transition_compute_offset() {
        let slide = SlideTransition::slide_up().distance(100.0);

        let (x, y) = slide.compute_offset(0.0);
        assert_eq!(x, 0.0);
        assert_eq!(y, 100.0);

        let (x, y) = slide.compute_offset(1.0);
        assert_eq!(x, 0.0);
        assert_eq!(y, 0.0);

        let (x, y) = slide.compute_offset(0.5);
        assert_eq!(x, 0.0);
        assert!((y - 50.0).abs() < f32::EPSILON);
    }

    #[test]
    fn scale_transition_default() {
        let scale = ScaleTransition::default();
        assert_eq!(scale.duration_ms, ANIMATION_DURATION_NORMAL);
        assert_eq!(scale.from_scale, SCALE_PRESSED);
        assert_eq!(scale.to_scale, SCALE_HOVER);
    }

    #[test]
    fn scale_transition_compute_scale() {
        let scale = ScaleTransition::grow().from(1.0).to(2.0);

        assert_eq!(scale.compute_scale(0.0), 1.0);
        assert_eq!(scale.compute_scale(1.0), 2.0);
        assert!((scale.compute_scale(0.5) - 1.5).abs() < f32::EPSILON);
    }

    #[test]
    fn scale_transition_clamped() {
        let scale = ScaleTransition::grow();
        assert!((scale.compute_scale(-0.5) - scale.from_scale).abs() < f32::EPSILON);
        assert!((scale.compute_scale(1.5) - scale.to_scale).abs() < f32::EPSILON);
    }

    #[test]
    fn hover_transition_default() {
        let hover = HoverTransition::default();
        assert!(!hover.is_hovering);
    }

    #[test]
    fn hover_transition_set_hovering() {
        let mut hover = HoverTransition::new();
        hover.set_hovering(true);
        assert!(hover.is_hovering);
    }

    #[test]
    fn hover_transition_compute_state() {
        let hover = HoverTransition::new();
        let state = hover.compute_state(0.5);

        assert!(state.scale > 0.0);
        assert!(state.opacity >= 0.0 && state.opacity <= 1.0);
    }

    #[test]
    fn animation_state_default() {
        let state = AnimationState::default();
        assert_eq!(state, AnimationState::Idle);
    }

    #[test]
    fn slide_direction_default() {
        let direction = SlideDirection::default();
        assert_eq!(direction, SlideDirection::Up);
    }

    #[test]
    fn hover_state_default() {
        let state = HoverState::default();
        assert_eq!(state.scale, 1.0);
        assert_eq!(state.opacity, OPACITY_VISIBLE);
    }

    #[test]
    fn transition_trait_implementation() {
        let fade: &dyn Transition = &FadeTransition::fade_in();
        assert_eq!(fade.duration_ms(), ANIMATION_DURATION_NORMAL);

        let slide: &dyn Transition = &SlideTransition::slide_up();
        assert_eq!(slide.duration_ms(), ANIMATION_DURATION_NORMAL);

        let scale: &dyn Transition = &ScaleTransition::grow();
        assert_eq!(scale.duration_ms(), ANIMATION_DURATION_NORMAL);
    }
}
