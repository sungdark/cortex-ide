use iced::widget::{container, text};
use iced::{Element, Length};

use crate::theme::tokens::{
    BREAKPOINT_COLOR, FONT_SIZE_CODE, GUTTER_WIDTH, LINE_HEIGHT, LINE_NUMBER_ACTIVE_COLOR,
    LINE_NUMBER_COLOR, SPACE_4,
};

#[derive(Debug, Clone, Copy, PartialEq)]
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

    pub fn toggle(&mut self) {
        self.state = match self.state {
            FoldState::Expanded => FoldState::Collapsed,
            FoldState::Collapsed => FoldState::Expanded,
        };
    }

    pub fn is_collapsed(&self) -> bool {
        self.state == FoldState::Collapsed
    }
}

#[derive(Debug, Clone)]
pub enum GutterMessage {
    ToggleFold(usize),
    ToggleBreakpoint(usize),
    Scroll(f32),
}

#[derive(Debug, Clone)]
pub struct GutterState {
    pub total_lines: usize,
    pub visible_start: usize,
    pub visible_end: usize,
    pub folds: Vec<FoldRegion>,
    pub breakpoints: Vec<usize>,
    pub scroll_offset: f32,
}

impl Default for GutterState {
    fn default() -> Self {
        Self {
            total_lines: 100,
            visible_start: 0,
            visible_end: 30,
            folds: Vec::new(),
            breakpoints: Vec::new(),
            scroll_offset: 0.0,
        }
    }
}

impl GutterState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_lines(mut self, lines: usize) -> Self {
        self.total_lines = lines.max(1);
        self.visible_end = self.visible_end.min(self.total_lines);
        self
    }

    pub fn set_viewport(&mut self, start: usize, end: usize) {
        self.visible_start = start.min(self.total_lines.saturating_sub(1));
        self.visible_end = end.min(self.total_lines);
    }

    pub fn add_fold(&mut self, fold: FoldRegion) {
        self.folds.push(fold);
    }

    pub fn toggle_breakpoint(&mut self, line: usize) {
        if let Some(pos) = self.breakpoints.iter().position(|&l| l == line) {
            self.breakpoints.remove(pos);
        } else {
            self.breakpoints.push(line);
        }
    }

    pub fn has_breakpoint(&self, line: usize) -> bool {
        self.breakpoints.contains(&line)
    }
}

pub struct Gutter {
    state: GutterState,
}

impl Gutter {
    pub fn new(state: GutterState) -> Self {
        Self { state }
    }

    pub fn state(&self) -> &GutterState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut GutterState {
        &mut self.state
    }

    pub fn update(&mut self, message: GutterMessage) {
        match message {
            GutterMessage::ToggleFold(line) => {
                if let Some(fold) = self.state.folds.iter_mut().find(|f| f.start_line == line) {
                    fold.toggle();
                }
            }
            GutterMessage::ToggleBreakpoint(line) => {
                self.state.toggle_breakpoint(line);
            }
            GutterMessage::Scroll(offset) => {
                self.state.scroll_offset = offset.max(0.0);
            }
        }
    }

    pub fn view(&self) -> Element<'_, GutterMessage> {
        let line_nums: Vec<Element<'_, GutterMessage>> = (self.state.visible_start
            ..=self.state.visible_end)
            .map(|line_num| {
                let has_breakpoint = self.state.has_breakpoint(line_num);
                let color = if line_num == self.state.visible_start {
                    LINE_NUMBER_ACTIVE_COLOR
                } else {
                    LINE_NUMBER_COLOR
                };

                container(
                    text(format!("{:>4}", line_num + 1))
                        .size(FONT_SIZE_CODE)
                        .style(move |_theme| text::Style {
                            color: Some(
                                iced::Color::parse(color)
                                    .unwrap_or_else(|| iced::Color::from_rgb8(0x8C, 0x8D, 0x8F)),
                            ),
                        }),
                )
                .width(Length::Fixed(GUTTER_WIDTH))
                .height(Length::Fixed(LINE_HEIGHT))
                .padding(SPACE_4)
                .style(move |_theme| container::Style {
                    background: if has_breakpoint {
                        Some(iced::Background::Color(
                            iced::Color::parse(BREAKPOINT_COLOR)
                                .unwrap_or_else(|| iced::Color::from_rgb8(0xEF, 0x44, 0x44)),
                        ))
                    } else {
                        None
                    },
                    ..Default::default()
                })
                .into()
            })
            .collect();

        iced::widget::column(line_nums)
            .spacing(0)
            .width(Length::Fixed(GUTTER_WIDTH))
            .into()
    }

    pub fn width(&self) -> f32 {
        GUTTER_WIDTH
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
    fn test_gutter_width_matches_figma() {
        assert_eq!(GUTTER_WIDTH, 60.0, "Gutter width must be 60px per Figma");
    }

    #[test]
    fn test_fold_region_new() {
        let fold = FoldRegion::new(10, 20);
        assert_eq!(fold.start_line, 10);
        assert_eq!(fold.end_line, 20);
        assert_eq!(fold.state, FoldState::Expanded);
    }

    #[test]
    fn test_fold_region_toggle() {
        let mut fold = FoldRegion::new(10, 20);
        assert!(!fold.is_collapsed());
        fold.toggle();
        assert!(fold.is_collapsed());
        fold.toggle();
        assert!(!fold.is_collapsed());
    }

    #[test]
    fn test_gutter_state_default() {
        let state = GutterState::default();
        assert_eq!(state.total_lines, 100);
        assert!(state.folds.is_empty());
        assert!(state.breakpoints.is_empty());
    }

    #[test]
    fn test_gutter_state_with_lines() {
        let state = GutterState::new().with_lines(50);
        assert_eq!(state.total_lines, 50);
    }

    #[test]
    fn test_gutter_state_breakpoint() {
        let mut state = GutterState::new();
        state.toggle_breakpoint(5);
        assert!(state.has_breakpoint(5));
        state.toggle_breakpoint(5);
        assert!(!state.has_breakpoint(5));
    }

    #[test]
    fn test_gutter_update_breakpoint() {
        let mut gutter = Gutter::default();
        gutter.update(GutterMessage::ToggleBreakpoint(10));
        assert!(gutter.state().has_breakpoint(10));
    }

    #[test]
    fn test_gutter_view() {
        let gutter = Gutter::default();
        let _view = gutter.view();
    }
}
