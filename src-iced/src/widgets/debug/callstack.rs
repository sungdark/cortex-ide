//! Call stack frames widget

use crate::theme::tokens::{SPACE_4, SPACE_8};
use crate::theme::{CortexTheme, ThemeColors};
use crate::widgets::shared::button::{ButtonStyle, ButtonStyleFn};
use iced::widget::{button, column, container, row, scrollable, text};
use iced::{Element, Length};

#[derive(Debug, Clone)]
pub struct StackFrame {
    pub id: usize,
    pub name: String,
    pub source: Option<SourceLocation>,
    pub line: Option<usize>,
    pub column: Option<usize>,
    pub module: Option<String>,
    pub instruction_pointer: Option<u64>,
}

impl StackFrame {
    pub fn new(id: usize, name: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
            source: None,
            line: None,
            column: None,
            module: None,
            instruction_pointer: None,
        }
    }

    pub fn with_source(mut self, path: impl Into<String>, line: usize) -> Self {
        self.source = Some(SourceLocation {
            path: path.into(),
            name: String::new(),
        });
        self.line = Some(line);
        self
    }

    pub fn with_column(mut self, column: usize) -> Self {
        self.column = Some(column);
        self
    }

    pub fn with_module(mut self, module: impl Into<String>) -> Self {
        self.module = Some(module.into());
        self
    }

    pub fn with_instruction_pointer(mut self, ip: u64) -> Self {
        self.instruction_pointer = Some(ip);
        self
    }

    pub fn display_location(&self) -> String {
        if let Some(ref source) = self.source {
            let name = if source.name.is_empty() {
                source.path.rsplit('/').next().unwrap_or(&source.path)
            } else {
                &source.name
            };
            if let Some(line) = self.line {
                format!("{}:{}", name, line)
            } else {
                name.to_string()
            }
        } else {
            "[unknown]".to_string()
        }
    }

    pub fn is_user_code(&self) -> bool {
        self.source.is_some()
    }
}

#[derive(Debug, Clone)]
pub struct SourceLocation {
    pub path: String,
    pub name: String,
}

#[derive(Debug, Clone, Default)]
pub struct CallStackState {
    pub frames: Vec<StackFrame>,
    pub selected_frame_id: Option<usize>,
    pub thread_id: Option<u64>,
    pub thread_name: Option<String>,
}

impl CallStackState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_thread(mut self, id: u64, name: Option<String>) -> Self {
        self.thread_id = Some(id);
        self.thread_name = name;
        self
    }

    pub fn set_frames(&mut self, frames: Vec<StackFrame>) {
        self.frames = frames;
        self.selected_frame_id = self.frames.first().map(|f| f.id);
    }

    pub fn clear(&mut self) {
        self.frames.clear();
        self.selected_frame_id = None;
    }

    pub fn select(&mut self, id: usize) {
        if self.frames.iter().any(|f| f.id == id) {
            self.selected_frame_id = Some(id);
        }
    }

    pub fn selected_frame(&self) -> Option<&StackFrame> {
        self.selected_frame_id
            .and_then(|id| self.frames.iter().find(|f| f.id == id))
    }

    pub fn frame_count(&self) -> usize {
        self.frames.len()
    }

    pub fn has_frames(&self) -> bool {
        !self.frames.is_empty()
    }

    pub fn top_frame(&self) -> Option<&StackFrame> {
        self.frames.first()
    }

    pub fn get_frame(&self, id: usize) -> Option<&StackFrame> {
        self.frames.iter().find(|f| f.id == id)
    }
}

#[derive(Debug, Clone)]
pub enum CallStackMessage {
    SelectFrame(usize),
    StepInto,
    StepOver,
    StepOut,
    Continue,
    Pause,
    Restart,
    Stop,
}

pub struct CallStack {
    state: CallStackState,
    theme: CortexTheme,
}

impl CallStack {
    pub fn new(state: CallStackState) -> Self {
        Self {
            state,
            theme: CortexTheme::default(),
        }
    }

    pub fn with_theme(mut self, theme: CortexTheme) -> Self {
        self.theme = theme;
        self
    }

    pub fn state(&self) -> &CallStackState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut CallStackState {
        &mut self.state
    }

    pub fn update(&mut self, message: CallStackMessage) -> Option<usize> {
        match message {
            CallStackMessage::SelectFrame(id) => {
                self.state.select(id);
                Some(id)
            }
            CallStackMessage::StepInto => None,
            CallStackMessage::StepOver => None,
            CallStackMessage::StepOut => None,
            CallStackMessage::Continue => None,
            CallStackMessage::Pause => None,
            CallStackMessage::Restart => None,
            CallStackMessage::Stop => None,
        }
    }

    pub fn view(&self) -> Element<'_, CallStackMessage> {
        let colors = ThemeColors::from_theme(self.theme);

        let mut content = column![].spacing(1);

        if let Some(name) = &self.state.thread_name {
            content = content.push(
                container(
                    text(format!("Thread: {}", name))
                        .size(11)
                        .color(colors.text_muted),
                )
                .padding([SPACE_4, SPACE_8])
                .width(Length::Fill),
            );
        }

        if self.state.frames.is_empty() {
            content = content.push(
                container(text("No call stack").color(colors.text_muted))
                    .padding(16)
                    .width(Length::Fill)
                    .align_x(iced::alignment::Horizontal::Center),
            );
        } else {
            for frame in &self.state.frames {
                let is_selected = self.state.selected_frame_id == Some(frame.id);

                let frame_row = row![
                    text(&frame.name).size(12),
                    text(frame.display_location())
                        .size(11)
                        .color(colors.text_muted),
                ]
                .spacing(8)
                .align_y(iced::Alignment::Center);

                let frame_btn = button(frame_row)
                    .on_press(CallStackMessage::SelectFrame(frame.id))
                    .padding([SPACE_4, SPACE_8])
                    .width(Length::Fill)
                    .style(move |_theme, status: button::Status| {
                        let base_style = ButtonStyleFn::appearance(ButtonStyle::Ghost, status);
                        let bg_color = if is_selected {
                            colors.elevated
                        } else {
                            match status {
                                button::Status::Hovered => {
                                    iced::Color::from_rgba8(0xFF, 0xFF, 0xFF, 0.05)
                                }
                                button::Status::Pressed => {
                                    iced::Color::from_rgba8(0xFF, 0xFF, 0xFF, 0.08)
                                }
                                _ => colors.surface,
                            }
                        };
                        button::Style {
                            background: Some(iced::Background::Color(bg_color)),
                            border: iced::Border {
                                radius: 2.0.into(),
                                width: 0.0,
                                color: iced::Color::TRANSPARENT,
                            },
                            text_color: base_style.text_color,
                            ..Default::default()
                        }
                    });

                content = content.push(frame_btn);
            }
        }

        container(scrollable(content))
            .padding(SPACE_4)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

impl Default for CallStack {
    fn default() -> Self {
        Self::new(CallStackState::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stack_frame_creation() {
        let frame = StackFrame::new(0, "main");
        assert_eq!(frame.id, 0);
        assert_eq!(frame.name, "main");
        assert!(frame.source.is_none());
    }

    #[test]
    fn test_stack_frame_with_source() {
        let frame = StackFrame::new(0, "main").with_source("/src/main.rs", 42);
        assert!(frame.source.is_some());
        assert_eq!(frame.line, Some(42));
    }

    #[test]
    fn test_stack_frame_with_column() {
        let frame = StackFrame::new(0, "main").with_column(10);
        assert_eq!(frame.column, Some(10));
    }

    #[test]
    fn test_stack_frame_with_module() {
        let frame = StackFrame::new(0, "main").with_module("myapp");
        assert_eq!(frame.module, Some("myapp".to_string()));
    }

    #[test]
    fn test_stack_frame_with_instruction_pointer() {
        let frame = StackFrame::new(0, "main").with_instruction_pointer(0x1000);
        assert_eq!(frame.instruction_pointer, Some(0x1000));
    }

    #[test]
    fn test_stack_frame_display_location() {
        let frame = StackFrame::new(0, "main").with_source("/src/main.rs", 42);
        assert_eq!(frame.display_location(), "main.rs:42");

        let frame_no_line = StackFrame::new(0, "main").with_source("/src/main.rs", 0);
        assert_eq!(frame_no_line.display_location(), "main.rs:0");
    }

    #[test]
    fn test_stack_frame_display_location_unknown() {
        let frame = StackFrame::new(0, "main");
        assert_eq!(frame.display_location(), "[unknown]");
    }

    #[test]
    fn test_stack_frame_is_user_code() {
        let user_frame = StackFrame::new(0, "main").with_source("/src/main.rs", 10);
        assert!(user_frame.is_user_code());

        let lib_frame = StackFrame::new(1, "libc_start_main");
        assert!(!lib_frame.is_user_code());
    }

    #[test]
    fn test_call_stack_state_new() {
        let state = CallStackState::new();
        assert!(state.frames.is_empty());
        assert!(state.selected_frame_id.is_none());
    }

    #[test]
    fn test_call_stack_state_with_thread() {
        let state = CallStackState::new().with_thread(1, Some("main".to_string()));
        assert_eq!(state.thread_id, Some(1));
        assert_eq!(state.thread_name, Some("main".to_string()));
    }

    #[test]
    fn test_call_stack_state_set_frames() {
        let mut state = CallStackState::new();
        state.set_frames(vec![StackFrame::new(0, "main"), StackFrame::new(1, "foo")]);

        assert_eq!(state.frame_count(), 2);
        assert_eq!(state.selected_frame_id, Some(0));
    }

    #[test]
    fn test_call_stack_state_clear() {
        let mut state = CallStackState::new();
        state.set_frames(vec![StackFrame::new(0, "main")]);
        state.clear();

        assert!(state.frames.is_empty());
        assert!(state.selected_frame_id.is_none());
    }

    #[test]
    fn test_call_stack_state_select() {
        let mut state = CallStackState::new();
        state.set_frames(vec![StackFrame::new(0, "main"), StackFrame::new(1, "foo")]);

        state.select(1);
        assert_eq!(state.selected_frame_id, Some(1));

        state.select(999);
        assert_eq!(state.selected_frame_id, Some(1));
    }

    #[test]
    fn test_call_stack_state_selected_frame() {
        let mut state = CallStackState::new();
        state.set_frames(vec![StackFrame::new(0, "main"), StackFrame::new(1, "foo")]);

        let frame = state.selected_frame();
        assert!(frame.is_some());
        assert_eq!(frame.unwrap().name, "main");

        state.select(1);
        let frame = state.selected_frame();
        assert_eq!(frame.unwrap().name, "foo");
    }

    #[test]
    fn test_call_stack_state_top_frame() {
        let mut state = CallStackState::new();
        state.set_frames(vec![StackFrame::new(0, "main"), StackFrame::new(1, "foo")]);

        let top = state.top_frame();
        assert!(top.is_some());
        assert_eq!(top.unwrap().name, "main");
    }

    #[test]
    fn test_call_stack_state_get_frame() {
        let mut state = CallStackState::new();
        state.set_frames(vec![StackFrame::new(0, "main"), StackFrame::new(1, "foo")]);

        let frame = state.get_frame(1);
        assert!(frame.is_some());
        assert_eq!(frame.unwrap().name, "foo");

        let frame = state.get_frame(999);
        assert!(frame.is_none());
    }

    #[test]
    fn test_call_stack_update_select() {
        let mut callstack = CallStack::default();
        callstack
            .state_mut()
            .set_frames(vec![StackFrame::new(0, "main"), StackFrame::new(1, "foo")]);

        let result = callstack.update(CallStackMessage::SelectFrame(1));
        assert_eq!(result, Some(1));
        assert_eq!(callstack.state().selected_frame_id, Some(1));
    }

    #[test]
    fn test_call_stack_view_empty() {
        let callstack = CallStack::default();
        let _view = callstack.view();
    }

    #[test]
    fn test_call_stack_view_with_frames() {
        let mut callstack = CallStack::default();
        callstack
            .state_mut()
            .set_frames(vec![StackFrame::new(0, "main"), StackFrame::new(1, "foo")]);
        let _view = callstack.view();
    }

    #[test]
    fn test_call_stack_has_frames() {
        let mut state = CallStackState::new();
        assert!(!state.has_frames());

        state.set_frames(vec![StackFrame::new(0, "main")]);
        assert!(state.has_frames());
    }

    #[test]
    fn test_call_stack_message_variants() {
        let _msg = CallStackMessage::SelectFrame(0);
        let _msg = CallStackMessage::StepInto;
        let _msg = CallStackMessage::StepOver;
        let _msg = CallStackMessage::StepOut;
        let _msg = CallStackMessage::Continue;
        let _msg = CallStackMessage::Pause;
        let _msg = CallStackMessage::Restart;
        let _msg = CallStackMessage::Stop;
    }
}
