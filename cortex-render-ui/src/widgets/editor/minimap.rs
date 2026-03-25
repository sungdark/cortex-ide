//! Code overview minimap widget.
//!
//! Figma specs:
//! - Minimap width: 100px
//! - Background: rgba(30,31,33,0.5)
//! - Viewport highlight: rgba(178,255,34,0.15)
//! - Character width: 3px
//! - Character height: 2px (min)

use crate::theme::tokens::{
    ACCENT_LIME, LINE_NUMBER_COLOR, MINIMAP_CHAR_WIDTH, MINIMAP_MIN_CHAR_HEIGHT, MINIMAP_WIDTH,
    TEXT_PRIMARY,
};
use iced::mouse;
use iced::widget::canvas;
use iced::widget::canvas::Geometry;
use iced::{Color, Element, Length, Point, Rectangle, Renderer, Size, Theme};

#[derive(Debug, Clone)]
pub struct MinimapState {
    pub text: String,
    pub line_count: usize,
    pub viewport_start_line: usize,
    pub viewport_end_line: usize,
    pub scroll_offset_y: f32,
}

impl Default for MinimapState {
    fn default() -> Self {
        Self {
            text: String::new(),
            line_count: 0,
            viewport_start_line: 0,
            viewport_end_line: 20,
            scroll_offset_y: 0.0,
        }
    }
}

impl MinimapState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_text(mut self, text: String) -> Self {
        self.line_count = text.lines().count().max(1);
        self.text = text;
        self
    }

    pub fn set_viewport(&mut self, start: usize, end: usize) {
        self.viewport_start_line = start;
        self.viewport_end_line = end;
    }

    pub fn set_scroll_offset(&mut self, offset: f32) {
        self.scroll_offset_y = offset.max(0.0);
    }
}

#[derive(Debug, Clone)]
pub enum MinimapMessage {
    ViewportChanged { start: usize, end: usize },
    ScrollTo { line: usize },
    Click { y: f32 },
}

pub struct Minimap {
    state: MinimapState,
}

impl Minimap {
    pub fn new(state: MinimapState) -> Self {
        Self { state }
    }

    pub fn state(&self) -> &MinimapState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut MinimapState {
        &mut self.state
    }

    pub fn update(&mut self, message: MinimapMessage) {
        match message {
            MinimapMessage::ViewportChanged { start, end } => {
                self.state.set_viewport(start, end);
            }
            MinimapMessage::ScrollTo { line } => {
                self.state.viewport_start_line = line;
            }
            MinimapMessage::Click { y } => {
                if self.state.line_count > 0 {
                    let line = (y / MINIMAP_MIN_CHAR_HEIGHT) as usize;
                    self.state.viewport_start_line =
                        line.min(self.state.line_count.saturating_sub(1));
                }
            }
        }
    }

    pub fn view(&self) -> Element<'_, MinimapMessage> {
        canvas::Canvas::new(MinimapRenderer {
            state: self.state.clone(),
        })
        .width(Length::Fixed(MINIMAP_WIDTH))
        .height(Length::Fill)
        .into()
    }

    pub fn width(&self) -> f32 {
        MINIMAP_WIDTH
    }
}

impl Default for Minimap {
    fn default() -> Self {
        Self::new(MinimapState::new())
    }
}

struct MinimapRenderer {
    state: MinimapState,
}

impl<Message> canvas::Program<Message> for MinimapRenderer {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let cache = iced::widget::canvas::Cache::new();

        let geometry = cache.draw(renderer, bounds.size(), |frame| {
            let bg_r = 30.0 / 255.0;
            let bg_g = 31.0 / 255.0;
            let bg_b = 33.0 / 255.0;
            frame.fill_rectangle(
                Point { x: 0.0, y: 0.0 },
                bounds.size(),
                Color::from_rgba(bg_r, bg_g, bg_b, 0.5),
            );

            let line_height = MINIMAP_MIN_CHAR_HEIGHT;
            let lines: Vec<&str> = self.state.text.lines().collect();

            let muted_color = Color::parse(LINE_NUMBER_COLOR)
                .unwrap_or_else(|| Color::from_rgb8(0x8C, 0x8D, 0x8F));
            let bright_color =
                Color::parse(TEXT_PRIMARY).unwrap_or_else(|| Color::from_rgb8(0xFC, 0xFC, 0xFC));

            for (idx, line) in lines.iter().enumerate() {
                let y = idx as f32 * line_height;
                if y > bounds.height {
                    break;
                }

                let char_count = line.chars().count();
                if char_count == 0 {
                    continue;
                }

                let width = (char_count as f32 * MINIMAP_CHAR_WIDTH).min(MINIMAP_WIDTH - 4.0);
                let color = if idx >= self.state.viewport_start_line
                    && idx <= self.state.viewport_end_line
                {
                    bright_color
                } else {
                    muted_color
                };

                frame.fill_rectangle(
                    Point::new(2.0, y),
                    Size::new(width, line_height - 0.5),
                    Color::from_rgba(color.r, color.g, color.b, 0.6),
                );
            }

            let total_lines = self.state.line_count.max(1);
            let total_height = total_lines as f32 * line_height;

            let viewport_start_y = (self.state.viewport_start_line as f32 / total_lines as f32)
                * total_height.min(bounds.height);
            let viewport_height = 20.0f32.max(bounds.height * 0.1);

            let accent_lime =
                Color::parse(ACCENT_LIME).unwrap_or_else(|| Color::from_rgb8(0xB2, 0xFF, 0x22));
            frame.fill_rectangle(
                Point::new(0.0, viewport_start_y),
                Size::new(MINIMAP_WIDTH, viewport_height),
                Color::from_rgba(accent_lime.r, accent_lime.g, accent_lime.b, 0.15),
            );
        });

        vec![geometry]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_minimap_width_matches_figma() {
        assert_eq!(
            MINIMAP_WIDTH, 100.0,
            "Minimap width must be 100px per Figma"
        );
    }

    #[test]
    fn test_minimap_char_width() {
        assert_eq!(MINIMAP_CHAR_WIDTH, 3.0, "Minimap char width must be 3px");
    }

    #[test]
    fn test_minimap_min_char_height() {
        assert_eq!(
            MINIMAP_MIN_CHAR_HEIGHT, 2.0,
            "Minimap char height must be 2px"
        );
    }

    #[test]
    fn test_minimap_state_default() {
        let state = MinimapState::default();
        assert!(state.text.is_empty());
        assert_eq!(state.line_count, 0);
    }

    #[test]
    fn test_minimap_state_with_text() {
        let state = MinimapState::new().with_text("Hello\nWorld\nTest".to_string());
        assert_eq!(state.line_count, 3);
    }

    #[test]
    fn test_minimap_state_set_viewport() {
        let mut state = MinimapState::new();
        state.set_viewport(5, 25);
        assert_eq!(state.viewport_start_line, 5);
        assert_eq!(state.viewport_end_line, 25);
    }

    #[test]
    fn test_minimap_state_scroll_offset() {
        let mut state = MinimapState::new();
        state.set_scroll_offset(50.0);
        assert_eq!(state.scroll_offset_y, 50.0);
    }

    #[test]
    fn test_minimap_creation() {
        let minimap = Minimap::new(MinimapState::new());
        assert_eq!(minimap.state().line_count, 0);
    }

    #[test]
    fn test_minimap_update_viewport() {
        let mut minimap = Minimap::new(MinimapState::new());
        minimap.update(MinimapMessage::ViewportChanged { start: 0, end: 10 });
        assert_eq!(minimap.state().viewport_start_line, 0);
        assert_eq!(minimap.state().viewport_end_line, 10);
    }

    #[test]
    fn test_minimap_update_click() {
        let mut state = MinimapState::new().with_text("a\nb\nc\nd\ne\nf\ng\nh\ni\nj".to_string());
        state.set_viewport(0, 5);
        let mut minimap = Minimap::new(state);
        minimap.update(MinimapMessage::Click { y: 1.0 });
    }

    #[test]
    fn test_minimap_view() {
        let minimap = Minimap::new(MinimapState::new().with_text("Hello".to_string()));
        let _view = minimap.view();
    }

    #[test]
    fn test_minimap_width() {
        let minimap = Minimap::new(MinimapState::new());
        assert_eq!(minimap.width(), MINIMAP_WIDTH);
    }

    #[test]
    fn test_default() {
        let minimap = Minimap::default();
        assert_eq!(minimap.state().line_count, 0);
    }
}
