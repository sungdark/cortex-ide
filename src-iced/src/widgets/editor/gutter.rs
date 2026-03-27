//! Enhanced line number gutter with fold indicators

use crate::theme::{CortexTheme, ThemeColors};
use iced::mouse;
use iced::widget::canvas;
use iced::widget::canvas::{Cache, Geometry};
use iced::{Color, Element, Font, Length, Point, Rectangle, Renderer, Size, Theme};
use std::collections::HashSet;

const LINE_HEIGHT: f32 = 18.0;
const FONT_SIZE: f32 = 14.0;
const GUTTER_WIDTH: f32 = 106.0;
const FOLD_INDICATOR_WIDTH: f32 = 12.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FoldState {
    Expanded,
    Collapsed,
}

#[derive(Debug, Clone)]
pub struct FoldRegion {
    pub start_line: usize,
    pub end_line: usize,
    pub state: FoldState,
}

impl FoldRegion {
    pub fn new(start_line: usize, end_line: usize) -> Self {
        Self {
            start_line,
            end_line,
            state: FoldState::Expanded,
        }
    }

    pub fn is_collapsed(&self) -> bool {
        self.state == FoldState::Collapsed
    }

    pub fn toggle(&mut self) {
        self.state = match self.state {
            FoldState::Expanded => FoldState::Collapsed,
            FoldState::Collapsed => FoldState::Expanded,
        }
    }
}

#[derive(Debug, Clone)]
pub struct GutterState {
    pub line_count: usize,
    pub cursor_line: usize,
    pub scroll_offset_y: f32,
    pub folded_lines: HashSet<usize>,
    pub fold_regions: Vec<FoldRegion>,
    pub breakpoints: HashSet<usize>,
    pub show_line_numbers: bool,
    pub show_fold_indicators: bool,
}

impl Default for GutterState {
    fn default() -> Self {
        Self {
            line_count: 0,
            cursor_line: 0,
            scroll_offset_y: 0.0,
            folded_lines: HashSet::new(),
            fold_regions: Vec::new(),
            breakpoints: HashSet::new(),
            show_line_numbers: true,
            show_fold_indicators: true,
        }
    }
}

impl GutterState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_line_count(mut self, count: usize) -> Self {
        self.line_count = count;
        self
    }

    pub fn set_cursor_line(&mut self, line: usize) {
        self.cursor_line = line;
    }

    pub fn set_scroll_offset(&mut self, offset: f32) {
        self.scroll_offset_y = offset.max(0.0);
    }

    pub fn toggle_fold(&mut self, line: usize) {
        for region in &mut self.fold_regions {
            if region.start_line == line {
                region.toggle();
                if region.is_collapsed() {
                    for l in region.start_line..=region.end_line {
                        self.folded_lines.insert(l);
                    }
                } else {
                    for l in region.start_line..=region.end_line {
                        self.folded_lines.remove(&l);
                    }
                }
                break;
            }
        }
    }

    pub fn toggle_breakpoint(&mut self, line: usize) {
        if self.breakpoints.contains(&line) {
            self.breakpoints.remove(&line);
        } else {
            self.breakpoints.insert(line);
        }
    }

    pub fn add_fold_region(&mut self, region: FoldRegion) {
        self.fold_regions.push(region);
    }

    pub fn is_line_visible(&self, line: usize) -> bool {
        !self.folded_lines.contains(&line)
            || self
                .fold_regions
                .iter()
                .any(|r| r.start_line == line && r.is_collapsed())
    }
}

#[derive(Debug, Clone)]
pub enum GutterMessage {
    LineClicked { line: usize },
    FoldClicked { line: usize },
    BreakpointToggled { line: usize },
    Scroll { delta: f32 },
}

pub struct Gutter {
    state: GutterState,
    theme: CortexTheme,
    line_cache: Cache,
    fold_cache: Cache,
    breakpoint_cache: Cache,
}

impl Gutter {
    pub fn new(state: GutterState) -> Self {
        Self {
            state,
            theme: CortexTheme::default(),
            line_cache: Cache::new(),
            fold_cache: Cache::new(),
            breakpoint_cache: Cache::new(),
        }
    }

    pub fn with_theme(mut self, theme: CortexTheme) -> Self {
        self.theme = theme;
        self
    }

    pub fn state(&self) -> &GutterState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut GutterState {
        &mut self.state
    }

    pub fn update(&mut self, message: GutterMessage) {
        match message {
            GutterMessage::LineClicked { line } => {
                self.state.set_cursor_line(line);
            }
            GutterMessage::FoldClicked { line } => {
                self.state.toggle_fold(line);
                self.invalidate();
            }
            GutterMessage::BreakpointToggled { line } => {
                self.state.toggle_breakpoint(line);
                self.invalidate();
            }
            GutterMessage::Scroll { delta } => {
                let new_offset = self.state.scroll_offset_y + delta * 20.0;
                self.state.set_scroll_offset(new_offset);
                self.invalidate();
            }
        }
    }

    fn invalidate(&mut self) {
        self.line_cache.clear();
        self.fold_cache.clear();
        self.breakpoint_cache.clear();
    }

    fn colors(&self) -> ThemeColors {
        ThemeColors::from_theme(self.theme)
    }

    fn visible_line_range(&self, height: f32) -> (usize, usize) {
        let start_line = (self.state.scroll_offset_y / LINE_HEIGHT).floor() as usize;
        let visible_lines = (height / LINE_HEIGHT).ceil() as usize;
        let end_line = (start_line + visible_lines + 1).min(self.state.line_count.max(1));
        (start_line, end_line)
    }

    pub fn view(&self) -> Element<'_, GutterMessage> {
        canvas::Canvas::new(GutterRenderer {
            state: self.state.clone(),
            theme: self.theme,
        })
        .width(Length::Fixed(GUTTER_WIDTH))
        .height(Length::Fill)
        .into()
    }

    pub fn width(&self) -> f32 {
        GUTTER_WIDTH
    }
}

#[derive(Clone)]
struct GutterRenderer {
    state: GutterState,
    theme: CortexTheme,
}

impl<Message> canvas::Program<Message> for GutterRenderer {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let colors = ThemeColors::from_theme(self.theme);
        let cache = Cache::new();

        let geometry = cache.draw(renderer, bounds.size(), |frame| {
            let start_line = (self.state.scroll_offset_y / LINE_HEIGHT).floor() as usize;
            let visible_lines = (bounds.height / LINE_HEIGHT).ceil() as usize;
            let end_line = (start_line + visible_lines + 1).min(self.state.line_count.max(1));

            for line_idx in start_line..end_line {
                let y = (line_idx as f32 * LINE_HEIGHT) - self.state.scroll_offset_y;
                let line_num = line_idx + 1;

                let bg_color = if line_idx == self.state.cursor_line {
                    Color::from_rgba(colors.accent.r, colors.accent.g, colors.accent.b, 0.15)
                } else {
                    Color::TRANSPARENT
                };
                frame.fill_rectangle(
                    Point::new(0.0, y),
                    Size::new(GUTTER_WIDTH, LINE_HEIGHT),
                    bg_color,
                );

                let num_color = if line_idx == self.state.cursor_line {
                    colors.text
                } else {
                    colors.text_muted
                };

                frame.fill_text(canvas::Text {
                    content: line_num.to_string(),
                    position: Point::new(GUTTER_WIDTH - FOLD_INDICATOR_WIDTH - 10.0, y + FONT_SIZE),
                    color: num_color,
                    size: FONT_SIZE.into(),
                    font: Font::MONOSPACE,
                    align_x: iced::alignment::Horizontal::Right.into(),
                    align_y: iced::alignment::Vertical::Top,
                    shaping: iced::widget::text::Shaping::Basic,
                    line_height: Default::default(),
                    max_width: f32::MAX,
                });

                if self.state.breakpoints.contains(&line_idx) {
                    frame.fill_rectangle(
                        Point::new(8.0, y + 4.0),
                        Size::new(10.0, 10.0),
                        colors.error,
                    );
                }

                for region in &self.state.fold_regions {
                    if region.start_line == line_idx && self.state.show_fold_indicators {
                        let fold_char = if region.is_collapsed() { "▶" } else { "▼" };
                        frame.fill_text(canvas::Text {
                            content: fold_char.to_string(),
                            position: Point::new(GUTTER_WIDTH - 8.0, y + FONT_SIZE),
                            color: colors.text_muted,
                            size: (FONT_SIZE - 2.0).into(),
                            font: Font::MONOSPACE,
                            align_x: iced::alignment::Horizontal::Right.into(),
                            align_y: iced::alignment::Vertical::Top,
                            shaping: iced::widget::text::Shaping::Basic,
                            line_height: Default::default(),
                            max_width: f32::MAX,
                        });
                    }
                }
            }
        });

        vec![geometry]
    }
}

impl Default for Gutter {
    fn default() -> Self {
        Self::new(GutterState::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gutter_state_default() {
        let state = GutterState::default();
        assert_eq!(state.line_count, 0);
        assert_eq!(state.cursor_line, 0);
        assert!(state.folded_lines.is_empty());
    }

    #[test]
    fn test_gutter_state_with_line_count() {
        let state = GutterState::new().with_line_count(100);
        assert_eq!(state.line_count, 100);
    }

    #[test]
    fn test_gutter_state_set_cursor() {
        let mut state = GutterState::new();
        state.set_cursor_line(42);
        assert_eq!(state.cursor_line, 42);
    }

    #[test]
    fn test_fold_region() {
        let mut region = FoldRegion::new(0, 10);
        assert!(!region.is_collapsed());

        region.toggle();
        assert!(region.is_collapsed());

        region.toggle();
        assert!(!region.is_collapsed());
    }

    #[test]
    fn test_gutter_state_toggle_breakpoint() {
        let mut state = GutterState::new();
        state.toggle_breakpoint(5);
        assert!(state.breakpoints.contains(&5));

        state.toggle_breakpoint(5);
        assert!(!state.breakpoints.contains(&5));
    }

    #[test]
    fn test_gutter_state_add_fold_region() {
        let mut state = GutterState::new();
        state.add_fold_region(FoldRegion::new(0, 10));
        assert_eq!(state.fold_regions.len(), 1);
    }

    #[test]
    fn test_gutter_creation() {
        let gutter = Gutter::new(GutterState::new());
        assert_eq!(gutter.state().line_count, 0);
    }

    #[test]
    fn test_gutter_with_theme() {
        let gutter = Gutter::new(GutterState::new()).with_theme(CortexTheme::Light);
        assert!(matches!(gutter.theme, CortexTheme::Light));
    }

    #[test]
    fn test_gutter_update_line_clicked() {
        let mut gutter = Gutter::new(GutterState::new());
        gutter.update(GutterMessage::LineClicked { line: 10 });
        assert_eq!(gutter.state().cursor_line, 10);
    }

    #[test]
    fn test_gutter_update_breakpoint() {
        let mut gutter = Gutter::new(GutterState::new());
        gutter.update(GutterMessage::BreakpointToggled { line: 5 });
        assert!(gutter.state().breakpoints.contains(&5));
    }

    #[test]
    fn test_gutter_view() {
        let gutter = Gutter::new(GutterState::new().with_line_count(10));
        let _view = gutter.view();
    }

    #[test]
    fn test_gutter_width() {
        let gutter = Gutter::new(GutterState::new());
        assert_eq!(gutter.width(), GUTTER_WIDTH);
    }
}
