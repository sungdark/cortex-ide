//! Diff Viewer - Side-by-side diff visualization with syntax highlighting
//!
//! Layout from Figma:
//! - Header height: 40px showing file paths and stats
//! - Line height: 18px (LINE_HEIGHT)
//! - Line number width: 50px each side
//! - Gutter indicator: 4px colored bar for additions/deletions

use crate::theme::tokens::{
    BG_PRIMARY, BG_SURFACE, FONT_SIZE_CODE, LINE_NUMBER_COLOR, RADIUS_8, SPACE_12, TERMINAL_GREEN,
    TERMINAL_RED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use iced::widget::{container, row, scrollable, text};
use iced::{Alignment, Background, Border, Color, Element, Length, Theme};

pub const LINE_HEIGHT: f32 = 18.0;
pub const LINE_NUMBER_WIDTH: f32 = 50.0;
pub const GUTTER_WIDTH: f32 = 4.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffLineType {
    Context,
    Addition,
    Deletion,
    Header,
    Empty,
}

impl DiffLineType {
    pub fn bg_color(&self) -> Color {
        match self {
            DiffLineType::Addition => Color::from_rgba(0.13, 0.77, 0.37, 0.15),
            DiffLineType::Deletion => Color::from_rgba(0.94, 0.27, 0.27, 0.15),
            DiffLineType::Header => {
                crate::theme::tokens::parse_color_or(BG_SURFACE, Color::from_rgb8(0x1C, 0x1C, 0x1D))
            }
            DiffLineType::Context | DiffLineType::Empty => {
                crate::theme::tokens::parse_color_or(BG_PRIMARY, Color::from_rgb8(0x14, 0x14, 0x15))
            }
        }
    }

    pub fn gutter_color(&self) -> Color {
        match self {
            DiffLineType::Addition => Color::from_rgba(0.13, 0.77, 0.37, 0.4),
            DiffLineType::Deletion => Color::from_rgba(0.94, 0.27, 0.27, 0.4),
            _ => Color::TRANSPARENT,
        }
    }

    pub fn text_color(&self) -> Color {
        match self {
            DiffLineType::Addition => crate::theme::tokens::parse_color_or(
                TERMINAL_GREEN,
                Color::from_rgb8(0xAC, 0xC8, 0x33),
            ),
            DiffLineType::Deletion => crate::theme::tokens::parse_color_or(
                TERMINAL_RED,
                Color::from_rgb8(0xEF, 0x44, 0x44),
            ),
            _ => crate::theme::tokens::parse_color_or(
                TEXT_PRIMARY,
                Color::from_rgb8(0xFC, 0xFC, 0xFC),
            ),
        }
    }

    pub fn prefix(&self) -> &'static str {
        match self {
            DiffLineType::Addition => "+",
            DiffLineType::Deletion => "-",
            _ => " ",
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

    pub fn empty() -> Self {
        Self {
            old_line_num: None,
            new_line_num: None,
            content: String::new(),
            line_type: DiffLineType::Empty,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct DiffHunk {
    pub lines: Vec<DiffLine>,
    pub old_start: usize,
    pub old_count: usize,
    pub new_start: usize,
    pub new_count: usize,
}

impl DiffHunk {
    pub fn new(old_start: usize, old_count: usize, new_start: usize, new_count: usize) -> Self {
        Self {
            lines: Vec::new(),
            old_start,
            old_count,
            new_start,
            new_count,
        }
    }

    pub fn add_line(&mut self, line: DiffLine) {
        self.lines.push(line);
    }

    pub fn header_text(&self) -> String {
        format!(
            "@@ -{},{} +{},{} @@",
            self.old_start, self.old_count, self.new_start, self.new_count
        )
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

    pub fn display_path(&self) -> String {
        if self.old_path == self.new_path {
            self.new_path.clone()
        } else {
            format!("{} → {}", self.old_path, self.new_path)
        }
    }

    pub fn with_mock_data() -> Self {
        let mut file = Self::new("src/utils.rs", "src/utils.rs");
        let mut hunk = DiffHunk::new(10, 5, 10, 7);

        hunk.add_line(DiffLine::context(
            "fn process_data(input: &str) -> Result<Data> {",
            10,
            10,
        ));
        hunk.add_line(DiffLine::context("    let parsed = parse(input)?;", 11, 11));
        hunk.add_line(DiffLine::deletion(
            "    let result = old_process(parsed);",
            12,
        ));
        hunk.add_line(DiffLine::addition(
            "    let result = new_process(parsed)?;",
            12,
        ));
        hunk.add_line(DiffLine::addition(
            "    let validated = validate(&result)?;",
            13,
        ));
        hunk.add_line(DiffLine::context("    Ok(result)", 13, 14));
        hunk.add_line(DiffLine::context("}", 14, 15));

        file.add_hunk(hunk);
        file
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

    pub fn toggle_view_mode(&mut self) {
        self.show_side_by_side = !self.show_side_by_side;
    }

    pub fn with_mock_data() -> Self {
        let mut state = Self::new();
        state.files.push(DiffFile::with_mock_data());

        let mut file2 = DiffFile::new("src/lib.rs", "src/lib.rs");
        let mut hunk = DiffHunk::new(1, 3, 1, 4);
        hunk.add_line(DiffLine::addition("// New file header", 1));
        hunk.add_line(DiffLine::addition("pub mod utils;", 2));
        hunk.add_line(DiffLine::addition("pub mod types;", 3));
        file2.add_hunk(hunk);
        state.files.push(file2);

        state
    }
}

#[derive(Debug, Clone)]
pub enum DiffMessage {
    NextFile,
    PrevFile,
    ToggleViewMode,
    SelectFile(usize),
    Scroll(f32),
}

pub struct DiffViewer {
    state: DiffState,
}

impl DiffViewer {
    pub fn new(state: DiffState) -> Self {
        Self { state }
    }

    pub fn state(&self) -> &DiffState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut DiffState {
        &mut self.state
    }

    pub fn update(&mut self, message: DiffMessage) {
        match message {
            DiffMessage::NextFile => self.state.next_file(),
            DiffMessage::PrevFile => self.state.prev_file(),
            DiffMessage::ToggleViewMode => self.state.toggle_view_mode(),
            DiffMessage::SelectFile(idx) => {
                if idx < self.state.files.len() {
                    self.state.current_file_index = idx;
                    self.state.scroll_offset = 0.0;
                }
            }
            DiffMessage::Scroll(offset) => {
                self.state.scroll_offset = (self.state.scroll_offset + offset).max(0.0);
            }
        }
    }

    fn view_line<'a>(line: &'a DiffLine) -> Element<'a, DiffMessage> {
        let line_num_color = crate::theme::tokens::parse_color_or(
            LINE_NUMBER_COLOR,
            Color::from_rgb8(0x8C, 0x8D, 0x8F),
        );

        let old_num = text(line.old_line_num.map(|n| n.to_string()).unwrap_or_default())
            .size(FONT_SIZE_CODE - 1.0)
            .font(iced::Font::MONOSPACE)
            .color(line_num_color);

        let new_num = text(line.new_line_num.map(|n| n.to_string()).unwrap_or_default())
            .size(FONT_SIZE_CODE - 1.0)
            .font(iced::Font::MONOSPACE)
            .color(line_num_color);

        let prefix = text(line.line_type.prefix())
            .size(FONT_SIZE_CODE)
            .font(iced::Font::MONOSPACE)
            .color(line.line_type.text_color());

        let content = text(&line.content)
            .size(FONT_SIZE_CODE)
            .font(iced::Font::MONOSPACE)
            .color(line.line_type.text_color());

        row![
            container(old_num)
                .width(LINE_NUMBER_WIDTH)
                .align_x(iced::Alignment::Center),
            container(new_num)
                .width(LINE_NUMBER_WIDTH)
                .align_x(iced::Alignment::Center),
            prefix,
            content,
        ]
        .spacing(4)
        .align_y(Alignment::Center)
        .padding([0.0, SPACE_12])
        .into()
    }

    fn view_hunk_header(header_text: String) -> Element<'static, DiffMessage> {
        let header = text(header_text)
            .size(FONT_SIZE_CODE)
            .font(iced::Font::MONOSPACE)
            .color(crate::theme::tokens::parse_color_or(
                TEXT_SECONDARY,
                Color::from_rgb8(0x8C, 0x8D, 0x8F),
            ));

        row![container(text("").width(LINE_NUMBER_WIDTH * 2.0)), header,]
            .spacing(4)
            .align_y(Alignment::Center)
            .padding([0.0, SPACE_12])
            .into()
    }

    fn view_file_header<'a>(file: &'a DiffFile) -> Element<'a, DiffMessage> {
        let path = text(file.display_path()).size(FONT_SIZE_CODE).color(
            crate::theme::tokens::parse_color_or(TEXT_PRIMARY, Color::WHITE),
        );

        let stats = text(format!("+{} -{}", file.additions(), file.deletions()))
            .size(FONT_SIZE_CODE)
            .color(crate::theme::tokens::parse_color_or(
                TEXT_SECONDARY,
                Color::from_rgb8(0x8C, 0x8D, 0x8F),
            ));

        row![path, text("  ").size(FONT_SIZE_CODE), stats]
            .spacing(SPACE_12)
            .align_y(Alignment::Center)
            .padding([SPACE_12, SPACE_12])
            .into()
    }

    pub fn view(&self) -> Element<'_, DiffMessage> {
        let content: Element<'_, DiffMessage> = if let Some(file) = self.state.current_file() {
            let mut lines = vec![Self::view_file_header(file)];

            for hunk in &file.hunks {
                lines.push(Self::view_hunk_header(hunk.header_text()));

                for line in &hunk.lines {
                    lines.push(Self::view_line(line));
                }
            }

            scrollable(iced::widget::column(lines).spacing(0))
                .width(Length::Fill)
                .height(Length::Fill)
                .into()
        } else {
            container(text("No diff to display").size(FONT_SIZE_CODE).color(
                crate::theme::tokens::parse_color_or(
                    TEXT_SECONDARY,
                    Color::from_rgb8(0x8C, 0x8D, 0x8F),
                ),
            ))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(iced::Alignment::Center)
            .align_y(iced::Alignment::Center)
            .into()
        };

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_theme: &Theme| container::Style {
                background: Some(Background::Color(crate::theme::tokens::parse_color_or(
                    BG_PRIMARY,
                    Color::from_rgb8(0x14, 0x14, 0x15),
                ))),
                border: Border {
                    radius: RADIUS_8.into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..Default::default()
            })
            .into()
    }

    pub fn with_mock_data() -> Self {
        Self::new(DiffState::with_mock_data())
    }
}

impl Default for DiffViewer {
    fn default() -> Self {
        Self::new(DiffState::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diff_line_type_colors() {
        let add = DiffLineType::Addition;
        assert!(add.bg_color().r > 0.0);

        let del = DiffLineType::Deletion;
        assert!(del.bg_color().r > 0.5);
    }

    #[test]
    fn diff_line_creation() {
        let ctx = DiffLine::context("code", 1, 1);
        assert_eq!(ctx.old_line_num, Some(1));
        assert_eq!(ctx.new_line_num, Some(1));
        assert_eq!(ctx.line_type, DiffLineType::Context);

        let add = DiffLine::addition("new", 2);
        assert_eq!(add.new_line_num, Some(2));
        assert!(add.old_line_num.is_none());
        assert_eq!(add.line_type, DiffLineType::Addition);

        let del = DiffLine::deletion("old", 3);
        assert_eq!(del.old_line_num, Some(3));
        assert!(del.new_line_num.is_none());
        assert_eq!(del.line_type, DiffLineType::Deletion);
    }

    #[test]
    fn diff_hunk_header() {
        let hunk = DiffHunk::new(10, 5, 10, 7);
        assert_eq!(hunk.header_text(), "@@ -10,5 +10,7 @@");
    }

    #[test]
    fn diff_file_stats() {
        let file = DiffFile::with_mock_data();
        assert!(file.additions() > 0);
        assert!(file.deletions() > 0);
    }

    #[test]
    fn diff_state_navigation() {
        let mut state = DiffState::with_mock_data();
        assert_eq!(state.current_file_index, 0);
        assert_eq!(state.files.len(), 2);

        state.next_file();
        assert_eq!(state.current_file_index, 1);

        state.next_file();
        assert_eq!(state.current_file_index, 1);

        state.prev_file();
        assert_eq!(state.current_file_index, 0);
    }

    #[test]
    fn diff_viewer_creation() {
        let viewer = DiffViewer::with_mock_data();
        assert!(viewer.state().current_file().is_some());
    }

    #[test]
    fn diff_viewer_update() {
        let mut viewer = DiffViewer::with_mock_data();
        viewer.update(DiffMessage::NextFile);
        assert_eq!(viewer.state().current_file_index, 1);

        viewer.update(DiffMessage::PrevFile);
        assert_eq!(viewer.state().current_file_index, 0);
    }

    #[test]
    fn diff_viewer_view_mode_toggle() {
        let mut viewer = DiffViewer::new(DiffState::new());
        assert!(!viewer.state().show_side_by_side);

        viewer.update(DiffMessage::ToggleViewMode);
        assert!(viewer.state().show_side_by_side);

        viewer.update(DiffMessage::ToggleViewMode);
        assert!(!viewer.state().show_side_by_side);
    }

    #[test]
    fn diff_viewer_view_renders() {
        let viewer = DiffViewer::with_mock_data();
        let _view: Element<'_, DiffMessage> = viewer.view();
    }
}
