//! Scrollback buffer for terminal

use crate::theme::{CortexTheme, ThemeColors};
use iced::widget::{container, text, vertical_slider};
use iced::{Element, Length};

use super::grid::TerminalLine;

#[derive(Debug, Clone)]
pub struct ScrollbackBuffer {
    pub lines: Vec<TerminalLine>,
    pub max_lines: usize,
    pub current_pos: usize,
}

impl Default for ScrollbackBuffer {
    fn default() -> Self {
        Self {
            lines: Vec::new(),
            max_lines: 10000,
            current_pos: 0,
        }
    }
}

impl ScrollbackBuffer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_max_lines(mut self, max: usize) -> Self {
        self.max_lines = max;
        self
    }

    pub fn add_line(&mut self, line: TerminalLine) {
        self.lines.push(line);
        if self.lines.len() > self.max_lines {
            let remove = self.lines.len() - self.max_lines;
            self.lines.drain(0..remove);
            self.current_pos = self.current_pos.saturating_sub(remove);
        }
    }

    pub fn add_lines(&mut self, lines: Vec<TerminalLine>) {
        for line in lines {
            self.add_line(line);
        }
    }

    pub fn clear(&mut self) {
        self.lines.clear();
        self.current_pos = 0;
    }

    pub fn len(&self) -> usize {
        self.lines.len()
    }

    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    pub fn scroll_to(&mut self, pos: usize) {
        self.current_pos = pos.min(self.lines.len().saturating_sub(1));
    }

    pub fn scroll_up(&mut self, lines: usize) {
        self.current_pos = self
            .current_pos
            .saturating_add(lines)
            .min(self.lines.len().saturating_sub(1));
    }

    pub fn scroll_down(&mut self, lines: usize) {
        self.current_pos = self.current_pos.saturating_sub(lines);
    }

    pub fn scroll_to_top(&mut self) {
        self.current_pos = self.lines.len().saturating_sub(1);
    }

    pub fn scroll_to_bottom(&mut self) {
        self.current_pos = 0;
    }

    pub fn is_at_bottom(&self) -> bool {
        self.current_pos == 0
    }

    pub fn get_visible_range(&self, viewport_lines: usize) -> (usize, usize) {
        let total = self.lines.len();
        if total <= viewport_lines {
            (0, total)
        } else {
            let start = self.current_pos;
            let end = (start + viewport_lines).min(total);
            (start, end)
        }
    }

    pub fn search(&self, query: &str) -> Vec<usize> {
        let query_lower = query.to_lowercase();
        self.lines
            .iter()
            .enumerate()
            .filter(|(_, line)| line.text().to_lowercase().contains(&query_lower))
            .map(|(idx, _)| idx)
            .collect()
    }
}

#[derive(Debug, Clone)]
pub struct ScrollState {
    pub buffer: ScrollbackBuffer,
    pub viewport_lines: usize,
    pub auto_scroll: bool,
    pub visible: bool,
}

impl Default for ScrollState {
    fn default() -> Self {
        Self {
            buffer: ScrollbackBuffer::new(),
            viewport_lines: 24,
            auto_scroll: true,
            visible: true,
        }
    }
}

impl ScrollState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_viewport(mut self, lines: usize) -> Self {
        self.viewport_lines = lines;
        self
    }

    pub fn add_output(&mut self, line: TerminalLine) {
        self.buffer.add_line(line);
        if self.auto_scroll {
            self.buffer.scroll_to_bottom();
        }
    }

    pub fn scroll_to(&mut self, pos: usize) {
        self.buffer.scroll_to(pos);
        self.auto_scroll = false;
    }

    pub fn scroll_up(&mut self, lines: usize) {
        self.buffer.scroll_up(lines);
        self.auto_scroll = false;
    }

    pub fn scroll_down(&mut self, lines: usize) {
        self.buffer.scroll_down(lines);
        if self.buffer.is_at_bottom() {
            self.auto_scroll = true;
        }
    }

    pub fn toggle_auto_scroll(&mut self) {
        self.auto_scroll = !self.auto_scroll;
        if self.auto_scroll {
            self.buffer.scroll_to_bottom();
        }
    }

    pub fn clear(&mut self) {
        self.buffer.clear();
    }

    pub fn scroll_progress(&self) -> f32 {
        if self.buffer.is_empty() {
            0.0
        } else {
            1.0 - (self.buffer.current_pos as f32 / self.buffer.len().max(1) as f32)
        }
    }
}

#[derive(Debug, Clone)]
pub enum ScrollMessage {
    ScrollUp(usize),
    ScrollDown(usize),
    ScrollTo(usize),
    ScrollToTop,
    ScrollToBottom,
    ToggleAutoScroll,
    Clear,
    AddLine(TerminalLine),
    SetViewportLines(usize),
}

pub struct TerminalScroll {
    state: ScrollState,
    theme: CortexTheme,
}

impl TerminalScroll {
    pub fn new(state: ScrollState) -> Self {
        Self {
            state,
            theme: CortexTheme::default(),
        }
    }

    pub fn with_theme(mut self, theme: CortexTheme) -> Self {
        self.theme = theme;
        self
    }

    pub fn state(&self) -> &ScrollState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut ScrollState {
        &mut self.state
    }

    pub fn update(&mut self, message: ScrollMessage) {
        match message {
            ScrollMessage::ScrollUp(lines) => {
                self.state.scroll_up(lines);
            }
            ScrollMessage::ScrollDown(lines) => {
                self.state.scroll_down(lines);
            }
            ScrollMessage::ScrollTo(pos) => {
                self.state.scroll_to(pos);
            }
            ScrollMessage::ScrollToTop => {
                self.state.buffer.scroll_to_top();
                self.state.auto_scroll = false;
            }
            ScrollMessage::ScrollToBottom => {
                self.state.buffer.scroll_to_bottom();
                self.state.auto_scroll = true;
            }
            ScrollMessage::ToggleAutoScroll => {
                self.state.toggle_auto_scroll();
            }
            ScrollMessage::Clear => {
                self.state.clear();
            }
            ScrollMessage::AddLine(line) => {
                self.state.add_output(line);
            }
            ScrollMessage::SetViewportLines(lines) => {
                self.state.viewport_lines = lines;
            }
        }
    }

    pub fn view(&self) -> Element<'_, ScrollMessage> {
        let _colors = ThemeColors::from_theme(self.theme);

        if !self.state.visible || self.state.buffer.is_empty() {
            return container(text(""))
                .width(Length::Shrink)
                .height(Length::Fill)
                .into();
        }

        let scroll_position = 1.0 - self.state.scroll_progress();

        container(
            vertical_slider(0.0..=1.0, scroll_position, |v| {
                let pos = ((1.0 - v) * self.state.buffer.len() as f32) as usize;
                ScrollMessage::ScrollTo(pos)
            })
            .step(0.01)
            .height(Length::Fill),
        )
        .width(Length::Fixed(16.0))
        .height(Length::Fill)
        .padding([4, 2])
        .into()
    }
}

impl Default for TerminalScroll {
    fn default() -> Self {
        Self::new(ScrollState::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scrollback_buffer_default() {
        let buffer = ScrollbackBuffer::default();
        assert!(buffer.is_empty());
        assert_eq!(buffer.max_lines, 10000);
    }

    #[test]
    fn test_scrollback_buffer_add_line() {
        let mut buffer = ScrollbackBuffer::new();
        buffer.add_line(TerminalLine::from_text("hello"));
        assert_eq!(buffer.len(), 1);
        assert_eq!(buffer.lines[0].text(), "hello");
    }

    #[test]
    fn test_scrollback_buffer_max_lines() {
        let mut buffer = ScrollbackBuffer::new().with_max_lines(3);
        buffer.add_line(TerminalLine::from_text("line1"));
        buffer.add_line(TerminalLine::from_text("line2"));
        buffer.add_line(TerminalLine::from_text("line3"));
        buffer.add_line(TerminalLine::from_text("line4"));
        assert_eq!(buffer.len(), 3);
        assert_eq!(buffer.lines[0].text(), "line2");
    }

    #[test]
    fn test_scrollback_buffer_clear() {
        let mut buffer = ScrollbackBuffer::new();
        buffer.add_line(TerminalLine::from_text("test"));
        buffer.clear();
        assert!(buffer.is_empty());
    }

    #[test]
    fn test_scrollback_buffer_scroll() {
        let mut buffer = ScrollbackBuffer::new();
        for i in 0..10 {
            buffer.add_line(TerminalLine::from_text(&format!("line{}", i)));
        }
        buffer.scroll_to(5);
        assert_eq!(buffer.current_pos, 5);

        buffer.scroll_up(2);
        assert_eq!(buffer.current_pos, 7);

        buffer.scroll_down(3);
        assert_eq!(buffer.current_pos, 4);

        buffer.scroll_to_bottom();
        assert!(buffer.is_at_bottom());
    }

    #[test]
    fn test_scrollback_buffer_search() {
        let mut buffer = ScrollbackBuffer::new();
        buffer.add_line(TerminalLine::from_text("hello world"));
        buffer.add_line(TerminalLine::from_text("foo bar"));
        buffer.add_line(TerminalLine::from_text("hello again"));

        let results = buffer.search("hello");
        assert_eq!(results.len(), 2);
        assert_eq!(results, vec![0, 2]);
    }

    #[test]
    fn test_scroll_state_default() {
        let state = ScrollState::default();
        assert!(state.auto_scroll);
        assert!(state.visible);
    }

    #[test]
    fn test_scroll_state_add_output() {
        let mut state = ScrollState::new();
        state.add_output(TerminalLine::from_text("test"));
        assert_eq!(state.buffer.len(), 1);
    }

    #[test]
    fn test_scroll_state_toggle_auto_scroll() {
        let mut state = ScrollState::new();
        assert!(state.auto_scroll);
        state.toggle_auto_scroll();
        assert!(!state.auto_scroll);
        state.toggle_auto_scroll();
        assert!(state.auto_scroll);
    }

    #[test]
    fn test_terminal_scroll_creation() {
        let scroll = TerminalScroll::new(ScrollState::new());
        assert!(scroll.state().buffer.is_empty());
    }

    #[test]
    fn test_terminal_scroll_update_clear() {
        let mut scroll = TerminalScroll::new(ScrollState::new());
        scroll
            .state_mut()
            .add_output(TerminalLine::from_text("test"));
        scroll.update(ScrollMessage::Clear);
        assert!(scroll.state().buffer.is_empty());
    }
}
