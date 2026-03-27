//! Side-by-side diff viewer

use crate::theme::{CortexTheme, ThemeColors};
use iced::mouse;
use iced::widget::canvas;
use iced::widget::canvas::{Cache, Geometry};
use iced::widget::text::{Alignment, Shaping};
use iced::{Color, Element, Font, Length, Point, Rectangle, Renderer, Size, Theme};

const LINE_HEIGHT: f32 = 18.0;
const FONT_SIZE: f32 = 13.0;
const CHAR_WIDTH: f32 = 8.0;
const LINE_NUMBER_WIDTH: f32 = 50.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffLineType {
    Context,
    Addition,
    Deletion,
    Header,
    Empty,
}

impl DiffLineType {
    pub fn bg_color(&self, colors: &ThemeColors) -> Color {
        match self {
            DiffLineType::Addition => Color::from_rgba(0.0, 1.0, 0.0, 0.15),
            DiffLineType::Deletion => Color::from_rgba(1.0, 0.0, 0.0, 0.15),
            DiffLineType::Header => colors.surface,
            DiffLineType::Context => colors.background,
            DiffLineType::Empty => colors.background,
        }
    }

    pub fn gutter_color(&self, colors: &ThemeColors) -> Color {
        match self {
            DiffLineType::Addition => Color::from_rgba(0.0, 1.0, 0.0, 0.3),
            DiffLineType::Deletion => Color::from_rgba(1.0, 0.0, 0.0, 0.3),
            _ => Color::TRANSPARENT,
        }
    }
}

#[derive(Debug, Clone)]
pub struct DiffLine {
    pub old_line_num: Option<usize>,
    pub new_line_num: Option<usize>,
    pub content: String,
    pub line_type: DiffLineType,
}

impl DiffLine {
    pub fn context(content: impl Into<String>, old_num: usize, new_num: usize) -> Self {
        Self {
            old_line_num: Some(old_num),
            new_line_num: Some(new_num),
            content: content.into(),
            line_type: DiffLineType::Context,
        }
    }

    pub fn addition(content: impl Into<String>, new_num: usize) -> Self {
        Self {
            old_line_num: None,
            new_line_num: Some(new_num),
            content: content.into(),
            line_type: DiffLineType::Addition,
        }
    }

    pub fn deletion(content: impl Into<String>, old_num: usize) -> Self {
        Self {
            old_line_num: Some(old_num),
            new_line_num: None,
            content: content.into(),
            line_type: DiffLineType::Deletion,
        }
    }

    pub fn header(content: impl Into<String>) -> Self {
        Self {
            old_line_num: None,
            new_line_num: None,
            content: content.into(),
            line_type: DiffLineType::Header,
        }
    }
}

#[derive(Debug, Clone)]
pub struct DiffHunk {
    pub lines: Vec<DiffLine>,
    pub old_start: usize,
    pub old_count: usize,
    pub new_start: usize,
    pub new_count: usize,
}

impl DiffHunk {
    pub fn new() -> Self {
        Self {
            lines: Vec::new(),
            old_start: 0,
            old_count: 0,
            new_start: 0,
            new_count: 0,
        }
    }

    pub fn add_line(&mut self, line: DiffLine) {
        self.lines.push(line);
    }
}

impl Default for DiffHunk {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub struct DiffFile {
    pub old_path: String,
    pub new_path: String,
    pub hunks: Vec<DiffHunk>,
}

impl DiffFile {
    pub fn new(old_path: impl Into<String>, new_path: impl Into<String>) -> Self {
        Self {
            old_path: old_path.into(),
            new_path: new_path.into(),
            hunks: Vec::new(),
        }
    }

    pub fn add_hunk(&mut self, hunk: DiffHunk) {
        self.hunks.push(hunk);
    }

    pub fn total_lines(&self) -> usize {
        self.hunks.iter().map(|h| h.lines.len()).sum()
    }

    pub fn additions(&self) -> usize {
        self.hunks
            .iter()
            .flat_map(|h| &h.lines)
            .filter(|l| l.line_type == DiffLineType::Addition)
            .count()
    }

    pub fn deletions(&self) -> usize {
        self.hunks
            .iter()
            .flat_map(|h| &h.lines)
            .filter(|l| l.line_type == DiffLineType::Deletion)
            .count()
    }
}

#[derive(Debug, Clone, Default)]
pub struct DiffState {
    pub files: Vec<DiffFile>,
    pub current_file_index: usize,
    pub scroll_offset: f32,
    pub show_side_by_side: bool,
}

impl DiffState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_files(&mut self, files: Vec<DiffFile>) {
        self.files = files;
        self.current_file_index = 0;
        self.scroll_offset = 0.0;
    }

    pub fn current_file(&self) -> Option<&DiffFile> {
        self.files.get(self.current_file_index)
    }

    pub fn next_file(&mut self) {
        if self.current_file_index < self.files.len().saturating_sub(1) {
            self.current_file_index += 1;
            self.scroll_offset = 0.0;
        }
    }

    pub fn prev_file(&mut self) {
        if self.current_file_index > 0 {
            self.current_file_index -= 1;
            self.scroll_offset = 0.0;
        }
    }

    pub fn scroll_up(&mut self, amount: f32) {
        self.scroll_offset = (self.scroll_offset + amount).max(0.0);
    }

    pub fn scroll_down(&mut self, amount: f32, max_scroll: f32) {
        self.scroll_offset = (self.scroll_offset - amount).max(-max_scroll);
    }

    pub fn toggle_view_mode(&mut self) {
        self.show_side_by_side = !self.show_side_by_side;
    }
}

#[derive(Debug, Clone)]
pub enum DiffMessage {
    NextFile,
    PrevFile,
    ScrollUp(f32),
    ScrollDown(f32),
    ToggleViewMode,
    SelectFile(usize),
}

pub struct DiffViewer {
    state: DiffState,
    theme: CortexTheme,
    cache: Cache,
}

impl DiffViewer {
    pub fn new(state: DiffState) -> Self {
        Self {
            state,
            theme: CortexTheme::default(),
            cache: Cache::new(),
        }
    }

    pub fn with_theme(mut self, theme: CortexTheme) -> Self {
        self.theme = theme;
        self
    }

    pub fn state(&self) -> &DiffState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut DiffState {
        &mut self.state
    }

    pub fn update(&mut self, message: DiffMessage) {
        match message {
            DiffMessage::NextFile => {
                self.state.next_file();
                self.invalidate();
            }
            DiffMessage::PrevFile => {
                self.state.prev_file();
                self.invalidate();
            }
            DiffMessage::ScrollUp(amount) => {
                self.state.scroll_up(amount);
                self.invalidate();
            }
            DiffMessage::ScrollDown(amount) => {
                let lines = self
                    .state
                    .current_file()
                    .map(|f| f.total_lines())
                    .unwrap_or(0);
                let max_scroll = (lines as f32 * LINE_HEIGHT).max(0.0);
                self.state.scroll_down(amount, max_scroll);
                self.invalidate();
            }
            DiffMessage::ToggleViewMode => {
                self.state.toggle_view_mode();
                self.invalidate();
            }
            DiffMessage::SelectFile(idx) => {
                if idx < self.state.files.len() {
                    self.state.current_file_index = idx;
                    self.state.scroll_offset = 0.0;
                    self.invalidate();
                }
            }
        }
    }

    fn invalidate(&mut self) {
        self.cache.clear();
    }

    pub fn view(&self) -> Element<'_, DiffMessage> {
        canvas::Canvas::new(DiffRenderer {
            state: self.state.clone(),
            theme: self.theme,
        })
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }
}

impl Default for DiffViewer {
    fn default() -> Self {
        Self::new(DiffState::new())
    }
}

#[derive(Clone)]
struct DiffRenderer {
    state: DiffState,
    theme: CortexTheme,
}

impl<Message> canvas::Program<Message> for DiffRenderer {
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
            frame.fill_rectangle(Point { x: 0.0, y: 0.0 }, bounds.size(), colors.background);

            if let Some(file) = self.state.current_file() {
                let header_height = 40.0;
                frame.fill_rectangle(
                    Point::new(0.0, 0.0),
                    Size::new(bounds.width, header_height),
                    colors.surface,
                );

                frame.fill_text(canvas::Text {
                    content: format!("{} -> {}", file.old_path, file.new_path),
                    position: Point::new(10.0, 25.0),
                    color: colors.text,
                    size: FONT_SIZE.into(),
                    font: Font::MONOSPACE,
                    align_x: Alignment::Left,
                    align_y: iced::alignment::Vertical::Top,
                    shaping: iced::widget::text::Shaping::Basic,
                    line_height: Default::default(),
                    max_width: f32::MAX,
                });

                let stats = format!("+{} -{}", file.additions(), file.deletions());
                frame.fill_text(canvas::Text {
                    content: stats,
                    position: Point::new(bounds.width - 100.0, 25.0),
                    color: colors.text_muted,
                    size: FONT_SIZE.into(),
                    font: Font::MONOSPACE,
                    align_x: Alignment::Right,
                    align_y: iced::alignment::Vertical::Top,
                    shaping: iced::widget::text::Shaping::Basic,
                    line_height: Default::default(),
                    max_width: f32::MAX,
                });

                let mut y = header_height + self.state.scroll_offset;
                let content_width = if self.state.show_side_by_side {
                    bounds.width / 2.0
                } else {
                    bounds.width
                };

                for hunk in &file.hunks {
                    for line in &hunk.lines {
                        if y > bounds.height {
                            break;
                        }
                        if y + LINE_HEIGHT >= header_height {
                            let line_y = y;

                            frame.fill_rectangle(
                                Point::new(0.0, line_y),
                                Size::new(bounds.width, LINE_HEIGHT),
                                line.line_type.bg_color(&colors),
                            );

                            frame.fill_rectangle(
                                Point::new(0.0, line_y),
                                Size::new(4.0, LINE_HEIGHT),
                                line.line_type.gutter_color(&colors),
                            );

                            if let Some(num) = line.old_line_num {
                                frame.fill_text(canvas::Text {
                                    content: num.to_string(),
                                    position: Point::new(
                                        LINE_NUMBER_WIDTH - 10.0,
                                        line_y + FONT_SIZE,
                                    ),
                                    color: colors.text_muted,
                                    size: (FONT_SIZE - 1.0).into(),
                                    font: Font::MONOSPACE,
                                    align_x: Alignment::Right,
                                    align_y: iced::alignment::Vertical::Top,
                                    shaping: iced::widget::text::Shaping::Basic,
                                    line_height: Default::default(),
                                    max_width: f32::MAX,
                                });
                            }

                            if let Some(num) = line.new_line_num {
                                frame.fill_text(canvas::Text {
                                    content: num.to_string(),
                                    position: Point::new(
                                        LINE_NUMBER_WIDTH * 2.0 - 10.0,
                                        line_y + FONT_SIZE,
                                    ),
                                    color: colors.text_muted,
                                    size: (FONT_SIZE - 1.0).into(),
                                    font: Font::MONOSPACE,
                                    align_x: Alignment::Right,
                                    align_y: iced::alignment::Vertical::Top,
                                    shaping: iced::widget::text::Shaping::Basic,
                                    line_height: Default::default(),
                                    max_width: f32::MAX,
                                });
                            }

                            let prefix = match line.line_type {
                                DiffLineType::Addition => "+",
                                DiffLineType::Deletion => "-",
                                _ => " ",
                            };

                            let text_color = match line.line_type {
                                DiffLineType::Addition => colors.success,
                                DiffLineType::Deletion => colors.error,
                                _ => colors.text,
                            };

                            frame.fill_text(canvas::Text {
                                content: format!("{}{}", prefix, line.content),
                                position: Point::new(
                                    LINE_NUMBER_WIDTH * 2.0 + 10.0,
                                    line_y + FONT_SIZE,
                                ),
                                color: text_color,
                                size: FONT_SIZE.into(),
                                font: Font::MONOSPACE,
                                align_x: Alignment::Left,
                                align_y: iced::alignment::Vertical::Top,
                                shaping: iced::widget::text::Shaping::Basic,
                                line_height: Default::default(),
                                max_width: f32::MAX,
                            });
                        }
                        y += LINE_HEIGHT;
                    }
                    y += LINE_HEIGHT / 2.0;
                }
            } else {
                frame.fill_text(canvas::Text {
                    content: "No diff to display".to_string(),
                    position: Point::new(bounds.width / 2.0, bounds.height / 2.0),
                    color: colors.text_muted,
                    size: FONT_SIZE.into(),
                    font: Font::default(),
                    align_x: Alignment::Center,
                    align_y: iced::alignment::Vertical::Center,
                    shaping: iced::widget::text::Shaping::Basic,
                    line_height: Default::default(),
                    max_width: f32::MAX,
                });
            }
        });

        vec![geometry]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_diff_line_types() {
        let line = DiffLine::addition("+ new line", 1);
        assert_eq!(line.line_type, DiffLineType::Addition);
        assert!(line.new_line_num.is_some());

        let line = DiffLine::deletion("- old line", 1);
        assert_eq!(line.line_type, DiffLineType::Deletion);
        assert!(line.old_line_num.is_some());
    }

    #[test]
    fn test_diff_hunk() {
        let mut hunk = DiffHunk::new();
        hunk.add_line(DiffLine::context("context", 1, 1));
        hunk.add_line(DiffLine::addition("+ addition", 2));
        assert_eq!(hunk.lines.len(), 2);
    }

    #[test]
    fn test_diff_file() {
        let mut file = DiffFile::new("old.txt", "new.txt");
        file.add_hunk(DiffHunk::new());
        assert_eq!(file.hunks.len(), 1);
        assert_eq!(file.old_path, "old.txt");
    }

    #[test]
    fn test_diff_file_stats() {
        let mut file = DiffFile::new("a", "b");
        let mut hunk = DiffHunk::new();
        hunk.add_line(DiffLine::addition("a", 1));
        hunk.add_line(DiffLine::addition("b", 2));
        hunk.add_line(DiffLine::deletion("c", 1));
        file.add_hunk(hunk);

        assert_eq!(file.additions(), 2);
        assert_eq!(file.deletions(), 1);
    }

    #[test]
    fn test_diff_state_default() {
        let state = DiffState::default();
        assert!(state.files.is_empty());
        assert!(!state.show_side_by_side);
    }

    #[test]
    fn test_diff_state_navigation() {
        let mut state = DiffState::new();
        state.files.push(DiffFile::new("a", "a"));
        state.files.push(DiffFile::new("b", "b"));

        state.next_file();
        assert_eq!(state.current_file_index, 1);

        state.prev_file();
        assert_eq!(state.current_file_index, 0);
    }

    #[test]
    fn test_diff_viewer_creation() {
        let viewer = DiffViewer::new(DiffState::new());
        assert!(viewer.state().files.is_empty());
    }

    #[test]
    fn test_diff_viewer_update_navigation() {
        let mut viewer = DiffViewer::new(DiffState::new());
        viewer.state_mut().files.push(DiffFile::new("a", "a"));
        viewer.state_mut().files.push(DiffFile::new("b", "b"));

        viewer.update(DiffMessage::NextFile);
        assert_eq!(viewer.state().current_file_index, 1);

        viewer.update(DiffMessage::PrevFile);
        assert_eq!(viewer.state().current_file_index, 0);
    }

    #[test]
    fn test_diff_viewer_toggle_view() {
        let mut viewer = DiffViewer::new(DiffState::new());
        assert!(!viewer.state().show_side_by_side);
        viewer.update(DiffMessage::ToggleViewMode);
        assert!(viewer.state().show_side_by_side);
    }

    #[test]
    fn test_diff_viewer_view() {
        let viewer = DiffViewer::new(DiffState::new());
        let _view = viewer.view();
    }
}
