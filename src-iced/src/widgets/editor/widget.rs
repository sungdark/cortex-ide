use crate::theme::CortexTheme;
use cortex_editor::EditorBuffer;
use iced::widget::canvas;
use iced::widget::container;
use iced::{Element, Length};

use super::renderer::{EditorRenderer, EditorRendererClone};

#[derive(Debug, Clone)]
pub enum EditorMessage {
    InsertChar(char),
    DeleteBack,
    DeleteForward,
    MoveLeft,
    MoveRight,
    MoveUp,
    MoveDown,
    MoveHome,
    MoveEnd,
    NewLine,
    SelectAll,
    Undo,
    Redo,
    MouseClick { line: usize, column: usize },
    MouseDrag { line: usize, column: usize },
    Scroll { delta: f32 },
    CursorBlinkTick,
}

pub struct Editor {
    buffer: EditorBuffer,
    renderer: EditorRenderer,
    viewport_height: f32,
}

impl Editor {
    pub fn new(buffer: EditorBuffer) -> Self {
        let theme = CortexTheme::Dark;
        let renderer = EditorRenderer::new(EditorBuffer::from_text(&buffer.text()), theme);
        Self {
            buffer,
            renderer,
            viewport_height: 400.0,
        }
    }

    pub fn with_theme(mut self, theme: CortexTheme) -> Self {
        self.renderer = EditorRenderer::new(EditorBuffer::from_text(&self.buffer.text()), theme);
        self
    }

    pub fn with_viewport_height(mut self, height: f32) -> Self {
        self.viewport_height = height;
        self
    }

    pub fn buffer(&self) -> &EditorBuffer {
        &self.buffer
    }

    pub fn buffer_mut(&mut self) -> &mut EditorBuffer {
        &mut self.buffer
    }

    pub fn update(&mut self, message: EditorMessage) {
        match message {
            EditorMessage::InsertChar(c) => {
                self.buffer.insert_char(c);
                self.sync_renderer();
            }
            EditorMessage::DeleteBack => {
                self.buffer.backspace();
                self.sync_renderer();
            }
            EditorMessage::DeleteForward => {
                self.buffer.delete_char();
                self.sync_renderer();
            }
            EditorMessage::MoveLeft => {
                self.buffer.move_left();
                self.sync_renderer();
                self.renderer.scroll_to_cursor(self.viewport_height);
            }
            EditorMessage::MoveRight => {
                self.buffer.move_right();
                self.sync_renderer();
                self.renderer.scroll_to_cursor(self.viewport_height);
            }
            EditorMessage::MoveUp => {
                self.buffer.move_up();
                self.sync_renderer();
                self.renderer.scroll_to_cursor(self.viewport_height);
            }
            EditorMessage::MoveDown => {
                self.buffer.move_down();
                self.sync_renderer();
                self.renderer.scroll_to_cursor(self.viewport_height);
            }
            EditorMessage::MoveHome => {
                self.buffer.move_home();
                self.sync_renderer();
            }
            EditorMessage::MoveEnd => {
                self.buffer.move_end();
                self.sync_renderer();
            }
            EditorMessage::NewLine => {
                self.buffer.insert_newline();
                self.sync_renderer();
                self.renderer.scroll_to_cursor(self.viewport_height);
            }
            EditorMessage::SelectAll => {
                self.buffer.select_all();
                self.sync_renderer();
            }
            EditorMessage::Undo => {
                self.buffer.undo();
                self.sync_renderer();
            }
            EditorMessage::Redo => {
                self.buffer.redo();
                self.sync_renderer();
            }
            EditorMessage::MouseClick { line, column } => {
                self.buffer.set_cursor_position(line, column);
                self.buffer.collapse_selection();
                self.sync_renderer();
            }
            EditorMessage::MouseDrag { line, column } => {
                self.buffer.set_cursor_position(line, column);
                self.buffer.extend_selection();
                self.sync_renderer();
            }
            EditorMessage::Scroll { delta } => {
                let new_offset = self.renderer.scroll_offset() + delta * 20.0;
                self.renderer.set_scroll_offset(new_offset.max(0.0));
                self.renderer.invalidate();
            }
            EditorMessage::CursorBlinkTick => {
                self.renderer.update_cursor_blink();
            }
        }
    }

    fn sync_renderer(&mut self) {
        self.renderer.sync_from_buffer(&self.buffer);
        self.renderer.reset_cursor_blink();
    }

    pub fn view(&self) -> Element<'_, EditorMessage> {
        let renderer_view = EditorRendererClone {
            text: self.renderer.text.clone(),
            line_count: self.renderer.line_count,
            cursor_line: self.renderer.cursor_line,
            cursor_column: self.renderer.cursor_column,
            cursor_anchor: self.renderer.cursor_anchor,
            cursor_state: self.renderer.cursor_state.clone(),
            theme: self.renderer.theme,
            scroll_offset_y: self.renderer.scroll_offset_y,
        };

        container(canvas::Canvas::new(renderer_view))
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

impl Default for Editor {
    fn default() -> Self {
        Self::new(EditorBuffer::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_editor_creation() {
        let buffer = EditorBuffer::from_text("Hello World");
        let editor = Editor::new(buffer);
        assert_eq!(editor.buffer().text(), "Hello World");
    }

    #[test]
    fn test_editor_insert_char() {
        let buffer = EditorBuffer::new();
        let mut editor = Editor::new(buffer);
        editor.update(EditorMessage::InsertChar('H'));
        editor.update(EditorMessage::InsertChar('i'));
        assert_eq!(editor.buffer().text(), "Hi");
    }

    #[test]
    fn test_editor_movement() {
        let buffer = EditorBuffer::from_text("Hello\nWorld");
        let mut editor = Editor::new(buffer);

        editor.update(EditorMessage::MoveRight);
        assert_eq!(editor.buffer().cursor().column, 1);

        editor.update(EditorMessage::MoveDown);
        assert_eq!(editor.buffer().cursor().line, 1);

        editor.update(EditorMessage::MoveHome);
        assert_eq!(editor.buffer().cursor().column, 0);
    }

    #[test]
    fn test_editor_delete() {
        let buffer = EditorBuffer::from_text("Hello");
        let mut editor = Editor::new(buffer);

        editor.update(EditorMessage::MoveRight);
        editor.update(EditorMessage::MoveRight);
        editor.update(EditorMessage::DeleteBack);
        assert_eq!(editor.buffer().text(), "Hllo");
    }

    #[test]
    fn test_editor_select_all() {
        let buffer = EditorBuffer::from_text("Hello World");
        let mut editor = Editor::new(buffer);
        editor.update(EditorMessage::SelectAll);
        assert!(editor.buffer().has_selection());
    }

    #[test]
    fn test_editor_undo_redo() {
        let buffer = EditorBuffer::new();
        let mut editor = Editor::new(buffer);

        editor.update(EditorMessage::InsertChar('H'));
        editor.update(EditorMessage::InsertChar('i'));
        assert_eq!(editor.buffer().text(), "Hi");

        editor.update(EditorMessage::Undo);
        assert_eq!(editor.buffer().text(), "H");

        editor.update(EditorMessage::Redo);
        assert_eq!(editor.buffer().text(), "Hi");
    }
}
