use crate::theme::editor_tokens;
use crate::theme::{CortexTheme, ThemeColors};
use cortex_editor::EditorBuffer;
use iced::alignment::{Horizontal, Vertical};
use iced::mouse;
use iced::widget::canvas;
use iced::widget::canvas::{Cache, Geometry};
use iced::widget::text::Alignment;
use iced::widget::text::Shaping;
use iced::{Color, Element, Font, Length, Point, Rectangle, Renderer, Size, Theme};

use super::cursor::CursorState;

const LINE_HEIGHT: f32 = 18.0;
const FONT_SIZE: f32 = 14.0;
const GUTTER_WIDTH: f32 = 50.0;
const CHAR_WIDTH: f32 = 8.4;

pub struct EditorRenderer {
    pub text: String,
    pub line_count: usize,
    pub cursor_line: usize,
    pub cursor_column: usize,
    pub cursor_anchor: Option<usize>,
    pub cursor_state: CursorState,
    cursor_cache: Cache,
    content_cache: Cache,
    gutter_cache: Cache,
    selection_cache: Cache,
    pub scroll_offset_y: f32,
    pub theme: CortexTheme,
}

impl EditorRenderer {
    pub fn new(buffer: EditorBuffer, theme: CortexTheme) -> Self {
        let text = buffer.text();
        let line_count = text.lines().count().max(1);
        let cursor = buffer.cursor();
        Self {
            text,
            line_count,
            cursor_line: cursor.line,
            cursor_column: cursor.column,
            cursor_anchor: cursor.anchor,
            cursor_state: CursorState::new(),
            cursor_cache: Cache::new(),
            content_cache: Cache::new(),
            gutter_cache: Cache::new(),
            selection_cache: Cache::new(),
            scroll_offset_y: 0.0,
            theme,
        }
    }

    pub fn sync_from_buffer(&mut self, buffer: &EditorBuffer) {
        self.text = buffer.text();
        self.line_count = self.text.lines().count().max(1);
        let cursor = buffer.cursor();
        self.cursor_line = cursor.line;
        self.cursor_column = cursor.column;
        self.cursor_anchor = cursor.anchor;
        self.invalidate();
    }

    pub fn scroll_offset(&self) -> f32 {
        self.scroll_offset_y
    }

    pub fn set_scroll_offset(&mut self, offset: f32) {
        self.scroll_offset_y = offset.max(0.0);
    }

    pub fn scroll_to_cursor(&mut self, viewport_height: f32) {
        let cursor_y = self.cursor_line as f32 * LINE_HEIGHT;
        let cursor_bottom = cursor_y + LINE_HEIGHT;

        if cursor_y < self.scroll_offset_y {
            self.scroll_offset_y = cursor_y;
        } else if cursor_bottom > self.scroll_offset_y + viewport_height {
            self.scroll_offset_y = cursor_bottom - viewport_height;
        }
    }

    fn colors(&self) -> ThemeColors {
        ThemeColors::from_theme(self.theme)
    }

    fn get_line(&self, idx: usize) -> Option<&str> {
        self.text.lines().nth(idx)
    }

    fn line_length(&self, idx: usize) -> usize {
        self.get_line(idx).map(|l| l.chars().count()).unwrap_or(0)
    }

    fn visible_line_range(&self, height: f32) -> (usize, usize) {
        let start_line = (self.scroll_offset_y / LINE_HEIGHT).floor() as usize;
        let visible_lines = (height / LINE_HEIGHT).ceil() as usize;
        let end_line = (start_line + visible_lines + 1).min(self.line_count);
        (start_line, end_line)
    }

    pub fn invalidate(&mut self) {
        self.cursor_cache.clear();
        self.content_cache.clear();
        self.gutter_cache.clear();
        self.selection_cache.clear();
    }

    pub fn update_cursor_blink(&mut self) {
        self.cursor_state.update();
        self.cursor_cache.clear();
    }

    pub fn reset_cursor_blink(&mut self) {
        self.cursor_state.reset();
        self.cursor_cache.clear();
    }

    pub fn view(&self) -> Element<'static, ()> {
        canvas::Canvas::new(EditorRendererClone {
            text: self.text.clone(),
            line_count: self.line_count,
            cursor_line: self.cursor_line,
            cursor_column: self.cursor_column,
            cursor_anchor: self.cursor_anchor,
            cursor_state: self.cursor_state.clone(),
            theme: self.theme,
            scroll_offset_y: self.scroll_offset_y,
        })
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }

    fn has_selection(&self) -> bool {
        self.cursor_anchor.is_some()
    }

    fn pos_to_offset(&self, line: usize, column: usize) -> usize {
        let mut offset = 0;
        let mut current_line = 0;

        for ch in self.text.chars() {
            if current_line == line {
                break;
            }
            offset += ch.len_utf8();
            if ch == '\n' {
                current_line += 1;
            }
        }

        offset + column.min(self.line_length(line))
    }

    fn offset_to_pos(&self, offset: usize) -> (usize, usize) {
        let mut line = 0;
        let mut col = 0;
        let mut current_offset = 0;

        for ch in self.text.chars() {
            if current_offset >= offset {
                break;
            }
            if ch == '\n' {
                line += 1;
                col = 0;
            } else {
                col += 1;
            }
            current_offset += ch.len_utf8();
        }

        (line, col)
    }
}

impl<Message> canvas::Program<Message> for EditorRenderer {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let colors = self.colors();
        let mut geometries = Vec::new();

        let background = self.content_cache.draw(renderer, bounds.size(), |frame| {
            frame.fill_rectangle(Point { x: 0.0, y: 0.0 }, bounds.size(), colors.background);
        });
        geometries.push(background);

        let (start_line, end_line) = self.visible_line_range(bounds.height);

        let gutter = self.gutter_cache.draw(renderer, bounds.size(), |frame| {
            for line_idx in start_line..end_line {
                let y = (line_idx as f32 * LINE_HEIGHT) - self.scroll_offset_y;
                let line_num = line_idx + 1;

                frame.fill_text(canvas::Text {
                    content: line_num.to_string(),
                    position: Point::new(GUTTER_WIDTH - 10.0, y + FONT_SIZE),
                    color: editor_tokens::TEXT_SECONDARY,
                    size: FONT_SIZE.into(),
                    font: Font::MONOSPACE,
                    align_x: Alignment::Right,
                    align_y: Vertical::Top,
                    shaping: Shaping::Basic,
                    line_height: Default::default(),
                    max_width: f32::MAX,
                });
            }
        });
        geometries.push(gutter);

        if self.has_selection() {
            let selection = self.selection_cache.draw(renderer, bounds.size(), |frame| {
                if let Some(anchor) = self.cursor_anchor {
                    let cursor_offset = self.pos_to_offset(self.cursor_line, self.cursor_column);
                    let (start_offset, end_offset) = if anchor <= cursor_offset {
                        (anchor, cursor_offset)
                    } else {
                        (cursor_offset, anchor)
                    };

                    let start_pos = self.offset_to_pos(start_offset);
                    let end_pos = self.offset_to_pos(end_offset);

                    let selection_color =
                        Color::from_rgba(colors.accent.r, colors.accent.g, colors.accent.b, 0.25);

                    for line_idx in start_pos.0..=end_pos.0 {
                        let y = (line_idx as f32 * LINE_HEIGHT) - self.scroll_offset_y;
                        let line_start_col = if line_idx == start_pos.0 {
                            start_pos.1
                        } else {
                            0
                        };
                        let line_end_col = if line_idx == end_pos.0 {
                            end_pos.1
                        } else {
                            self.line_length(line_idx)
                        };

                        let x = GUTTER_WIDTH + (line_start_col as f32 * CHAR_WIDTH);
                        let width =
                            ((line_end_col - line_start_col) as f32 * CHAR_WIDTH).max(CHAR_WIDTH);

                        frame.fill_rectangle(
                            Point::new(x, y),
                            Size::new(width, LINE_HEIGHT),
                            selection_color,
                        );
                    }
                }
            });
            geometries.push(selection);
        }

        let text = self.content_cache.draw(renderer, bounds.size(), |frame| {
            for line_idx in start_line..end_line {
                if let Some(line_text) = self.get_line(line_idx) {
                    let y = (line_idx as f32 * LINE_HEIGHT) - self.scroll_offset_y;

                    frame.fill_text(canvas::Text {
                        content: line_text.to_string(),
                        position: Point::new(GUTTER_WIDTH, y + FONT_SIZE),
                        color: colors.text,
                        size: FONT_SIZE.into(),
                        font: Font::MONOSPACE,
                        align_x: Alignment::Left,
                        align_y: Vertical::Top,
                        shaping: Shaping::Basic,
                        line_height: Default::default(),
                        max_width: f32::MAX,
                    });
                }
            }
        });
        geometries.push(text);

        if self.cursor_state.visible {
            let cursor = self.cursor_cache.draw(renderer, bounds.size(), |frame| {
                let y = (self.cursor_line as f32 * LINE_HEIGHT) - self.scroll_offset_y;
                let x = GUTTER_WIDTH + (self.cursor_column as f32 * CHAR_WIDTH);

                frame.fill_rectangle(Point::new(x, y), Size::new(2.0, LINE_HEIGHT), colors.accent);
            });
            geometries.push(cursor);
        }

        geometries
    }
}

#[derive(Clone)]
pub struct EditorRendererClone {
    pub text: String,
    pub line_count: usize,
    pub cursor_line: usize,
    pub cursor_column: usize,
    pub cursor_anchor: Option<usize>,
    pub cursor_state: CursorState,
    pub theme: CortexTheme,
    pub scroll_offset_y: f32,
}

impl<Message> canvas::Program<Message> for EditorRendererClone {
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

            let start_line = (self.scroll_offset_y / LINE_HEIGHT).floor() as usize;
            let visible_lines = (bounds.height / LINE_HEIGHT).ceil() as usize;
            let end_line = (start_line + visible_lines + 1).min(self.line_count);

            for line_idx in start_line..end_line {
                let y = (line_idx as f32 * LINE_HEIGHT) - self.scroll_offset_y;
                let line_num = line_idx + 1;

                frame.fill_text(canvas::Text {
                    content: line_num.to_string(),
                    position: Point::new(GUTTER_WIDTH - 10.0, y + FONT_SIZE),
                    color: editor_tokens::TEXT_SECONDARY,
                    size: FONT_SIZE.into(),
                    font: Font::MONOSPACE,
                    align_x: Alignment::Right,
                    align_y: Vertical::Top,
                    shaping: Shaping::Basic,
                    line_height: Default::default(),
                    max_width: f32::MAX,
                });

                if let Some(line_text) = self.text.lines().nth(line_idx) {
                    frame.fill_text(canvas::Text {
                        content: line_text.to_string(),
                        position: Point::new(GUTTER_WIDTH, y + FONT_SIZE),
                        color: colors.text,
                        size: FONT_SIZE.into(),
                        font: Font::MONOSPACE,
                        align_x: Alignment::Left,
                        align_y: Vertical::Top,
                        shaping: Shaping::Basic,
                        line_height: Default::default(),
                        max_width: f32::MAX,
                    });
                }
            }

            if self.cursor_state.visible {
                let y = (self.cursor_line as f32 * LINE_HEIGHT) - self.scroll_offset_y;
                let x = GUTTER_WIDTH + (self.cursor_column as f32 * CHAR_WIDTH);
                frame.fill_rectangle(Point::new(x, y), Size::new(2.0, LINE_HEIGHT), colors.accent);
            }
        });

        vec![geometry]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cortex_editor::EditorBuffer;

    #[test]
    fn test_editor_renderer_creation() {
        let buffer = EditorBuffer::from_text("Hello World");
        let renderer = EditorRenderer::new(buffer, CortexTheme::Dark);
        assert_eq!(renderer.text, "Hello World");
    }

    #[test]
    fn test_visible_line_range() {
        let buffer = EditorBuffer::from_text("Line 1\nLine 2\nLine 3\nLine 4\nLine 5");
        let renderer = EditorRenderer::new(buffer, CortexTheme::Dark);
        let (start, end) = renderer.visible_line_range(100.0);
        assert_eq!(start, 0);
        assert!(end >= 5);
    }

    #[test]
    fn test_scroll_offset() {
        let buffer = EditorBuffer::from_text("Hello");
        let mut renderer = EditorRenderer::new(buffer, CortexTheme::Dark);
        renderer.set_scroll_offset(50.0);
        assert_eq!(renderer.scroll_offset(), 50.0);
    }

    #[test]
    fn test_sync_from_buffer() {
        let buffer1 = EditorBuffer::from_text("Hello");
        let buffer2 = EditorBuffer::from_text("World");
        let mut renderer = EditorRenderer::new(buffer1, CortexTheme::Dark);
        renderer.sync_from_buffer(&buffer2);
        assert_eq!(renderer.text, "World");
    }

    #[test]
    fn test_line_length() {
        let buffer = EditorBuffer::from_text("Hello\nWorld");
        let renderer = EditorRenderer::new(buffer, CortexTheme::Dark);
        assert_eq!(renderer.line_length(0), 5);
        assert_eq!(renderer.line_length(1), 5);
    }
}
