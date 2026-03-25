//! Breakpoint list management widget

use crate::theme::{CortexTheme, ThemeColors};
use iced::widget::{button, column, container, row, scrollable, text};
use iced::{Element, Length};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BreakpointType {
    Line,
    Conditional(String),
    Logpoint(String),
    Data(String),
    Exception,
}

impl BreakpointType {
    pub fn icon(&self) -> &'static str {
        match self {
            BreakpointType::Line => "🔴",
            BreakpointType::Conditional(_) => "🔶",
            BreakpointType::Logpoint(_) => "💬",
            BreakpointType::Data(_) => "📦",
            BreakpointType::Exception => "⚠️",
        }
    }

    pub fn is_conditional(&self) -> bool {
        matches!(self, BreakpointType::Conditional(_))
    }

    pub fn is_logpoint(&self) -> bool {
        matches!(self, BreakpointType::Logpoint(_))
    }
}

#[derive(Debug, Clone)]
pub struct Breakpoint {
    pub id: String,
    pub file: String,
    pub line: usize,
    pub enabled: bool,
    pub condition: Option<String>,
    pub hit_count: u32,
    pub bp_type: BreakpointType,
    pub verified: bool,
}

impl Breakpoint {
    pub fn new(id: impl Into<String>, file: impl Into<String>, line: usize) -> Self {
        Self {
            id: id.into(),
            file: file.into(),
            line,
            enabled: true,
            condition: None,
            hit_count: 0,
            bp_type: BreakpointType::Line,
            verified: true,
        }
    }

    pub fn conditional(mut self, condition: impl Into<String>) -> Self {
        let cond = condition.into();
        self.bp_type = BreakpointType::Conditional(cond.clone());
        self.condition = Some(cond);
        self
    }

    pub fn logpoint(mut self, message: impl Into<String>) -> Self {
        let msg = message.into();
        self.bp_type = BreakpointType::Logpoint(msg.clone());
        self.condition = Some(msg);
        self
    }

    pub fn data(mut self, expression: impl Into<String>) -> Self {
        self.bp_type = BreakpointType::Data(expression.into());
        self
    }

    pub fn exception() -> Self {
        Self {
            id: "exception".to_string(),
            file: String::new(),
            line: 0,
            enabled: true,
            condition: None,
            hit_count: 0,
            bp_type: BreakpointType::Exception,
            verified: true,
        }
    }

    pub fn toggle(&mut self) {
        self.enabled = !self.enabled;
    }

    pub fn location(&self) -> String {
        if self.file.is_empty() {
            return String::new();
        }
        let filename = self.file.rsplit('/').next().unwrap_or(&self.file);
        format!("{}:{}", filename, self.line)
    }

    pub fn matches_file_line(&self, file: &str, line: usize) -> bool {
        self.file == file && self.line == line
    }
}

#[derive(Debug, Clone, Default)]
pub struct BreakpointsState {
    pub breakpoints: Vec<Breakpoint>,
    pub selected_id: Option<String>,
}

impl BreakpointsState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, bp: Breakpoint) {
        let id = bp.id.clone();
        if !self.breakpoints.iter().any(|b| b.id == id) {
            self.breakpoints.push(bp);
        }
    }

    pub fn remove(&mut self, id: &str) -> Option<Breakpoint> {
        if let Some(pos) = self.breakpoints.iter().position(|b| b.id == id) {
            Some(self.breakpoints.remove(pos))
        } else {
            None
        }
    }

    pub fn toggle(&mut self, id: &str) {
        if let Some(bp) = self.breakpoints.iter_mut().find(|b| b.id == id) {
            bp.toggle();
        }
    }

    pub fn toggle_all(&mut self) {
        let all_enabled = self.breakpoints.iter().all(|b| b.enabled);
        for bp in &mut self.breakpoints {
            bp.enabled = !all_enabled;
        }
    }

    pub fn enable_all(&mut self) {
        for bp in &mut self.breakpoints {
            bp.enabled = true;
        }
    }

    pub fn disable_all(&mut self) {
        for bp in &mut self.breakpoints {
            bp.enabled = false;
        }
    }

    pub fn clear_all(&mut self) {
        self.breakpoints.clear();
        self.selected_id = None;
    }

    pub fn select(&mut self, id: &str) {
        self.selected_id = Some(id.to_string());
    }

    pub fn enabled_count(&self) -> usize {
        self.breakpoints.iter().filter(|b| b.enabled).count()
    }

    pub fn total_count(&self) -> usize {
        self.breakpoints.len()
    }

    pub fn find_by_location(&self, file: &str, line: usize) -> Option<&Breakpoint> {
        self.breakpoints
            .iter()
            .find(|b| b.matches_file_line(file, line))
    }

    pub fn for_file(&self, file: &str) -> Vec<&Breakpoint> {
        self.breakpoints.iter().filter(|b| b.file == file).collect()
    }
}

#[derive(Debug, Clone)]
pub enum BreakpointsMessage {
    Add(Breakpoint),
    Remove(String),
    Toggle(String),
    ToggleAll,
    EnableAll,
    DisableAll,
    ClearAll,
    Select(String),
    EditCondition(String, String),
}

pub struct Breakpoints {
    state: BreakpointsState,
    theme: CortexTheme,
}

impl Breakpoints {
    pub fn new(state: BreakpointsState) -> Self {
        Self {
            state,
            theme: CortexTheme::default(),
        }
    }

    pub fn with_theme(mut self, theme: CortexTheme) -> Self {
        self.theme = theme;
        self
    }

    pub fn state(&self) -> &BreakpointsState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut BreakpointsState {
        &mut self.state
    }

    pub fn update(&mut self, message: BreakpointsMessage) -> Option<String> {
        match message {
            BreakpointsMessage::Add(bp) => {
                let file = bp.file.clone();
                self.state.add(bp);
                Some(file)
            }
            BreakpointsMessage::Remove(id) => {
                let removed = self.state.remove(&id);
                removed.map(|bp| bp.file)
            }
            BreakpointsMessage::Toggle(id) => {
                self.state.toggle(&id);
                None
            }
            BreakpointsMessage::ToggleAll => {
                self.state.toggle_all();
                None
            }
            BreakpointsMessage::EnableAll => {
                self.state.enable_all();
                None
            }
            BreakpointsMessage::DisableAll => {
                self.state.disable_all();
                None
            }
            BreakpointsMessage::ClearAll => {
                self.state.clear_all();
                None
            }
            BreakpointsMessage::Select(id) => {
                self.state.select(&id);
                None
            }
            BreakpointsMessage::EditCondition(id, condition) => {
                if let Some(bp) = self.state.breakpoints.iter_mut().find(|b| b.id == id) {
                    bp.condition = Some(condition.clone());
                    bp.bp_type = BreakpointType::Conditional(condition);
                }
                None
            }
        }
    }

    pub fn view(&self) -> Element<'_, BreakpointsMessage> {
        let colors = ThemeColors::from_theme(self.theme);

        let mut content = column![].spacing(2);

        if self.state.breakpoints.is_empty() {
            content = content.push(
                container(text("No breakpoints").color(colors.text_muted))
                    .padding(16)
                    .width(Length::Fill)
                    .align_x(iced::alignment::Horizontal::Center),
            );
        } else {
            for bp in &self.state.breakpoints {
                content = content.push(
                    row![
                        text(bp.bp_type.icon()).size(12),
                        text(bp.location()).size(12),
                    ]
                    .spacing(8),
                );
            }
        }

        container(scrollable(content))
            .padding(4)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

impl Default for Breakpoints {
    fn default() -> Self {
        Self::new(BreakpointsState::new())
    }
}

impl From<cortex_dap_ui::BreakpointInfo> for Breakpoint {
    fn from(bp: cortex_dap_ui::BreakpointInfo) -> Self {
        let bp_type = match bp.bp_type {
            cortex_dap_ui::BreakpointType::Source => {
                if let Some(ref cond) = bp.condition {
                    BreakpointType::Conditional(cond.clone())
                } else {
                    BreakpointType::Line
                }
            }
            cortex_dap_ui::BreakpointType::Function => BreakpointType::Line,
            cortex_dap_ui::BreakpointType::Data => {
                // Data breakpoint - use condition as expression if available
                BreakpointType::Data(bp.condition.clone().unwrap_or_default())
            }
            cortex_dap_ui::BreakpointType::Exception => BreakpointType::Exception,
            cortex_dap_ui::BreakpointType::Instruction => BreakpointType::Line,
        };

        Self {
            id: bp.id.to_string(),
            file: bp.path.unwrap_or_default(),
            line: bp.line.unwrap_or(0) as usize,
            enabled: bp.state == cortex_dap_ui::BreakpointState::Enabled,
            condition: bp.condition,
            hit_count: 0,
            bp_type,
            verified: bp.state != cortex_dap_ui::BreakpointState::Pending,
        }
    }
}

impl From<Breakpoint> for cortex_dap_ui::BreakpointInfo {
    fn from(bp: Breakpoint) -> Self {
        let (bp_type, condition) = match bp.bp_type {
            BreakpointType::Line => (cortex_dap_ui::BreakpointType::Source, None),
            BreakpointType::Conditional(cond) => {
                (cortex_dap_ui::BreakpointType::Source, Some(cond))
            }
            BreakpointType::Logpoint(msg) => (cortex_dap_ui::BreakpointType::Source, Some(msg)),
            BreakpointType::Data(expr) => (cortex_dap_ui::BreakpointType::Data, Some(expr)),
            BreakpointType::Exception => (cortex_dap_ui::BreakpointType::Exception, None),
        };

        let state = if bp.enabled {
            cortex_dap_ui::BreakpointState::Enabled
        } else {
            cortex_dap_ui::BreakpointState::Disabled
        };

        cortex_dap_ui::BreakpointInfo {
            id: bp.id.parse().unwrap_or(0),
            bp_type,
            path: if bp.file.is_empty() {
                None
            } else {
                Some(bp.file)
            },
            line: Some(bp.line as u32),
            condition,
            state,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_breakpoint_type_icon() {
        assert_eq!(BreakpointType::Line.icon(), "🔴");
        assert_eq!(BreakpointType::Conditional("x>5".to_string()).icon(), "🔶");
        assert_eq!(BreakpointType::Logpoint("log".to_string()).icon(), "💬");
    }

    #[test]
    fn test_breakpoint_creation() {
        let bp = Breakpoint::new("1", "/src/main.rs", 10);
        assert_eq!(bp.id, "1");
        assert_eq!(bp.line, 10);
        assert!(bp.enabled);
    }

    #[test]
    fn test_breakpoint_conditional() {
        let bp = Breakpoint::new("1", "/src/main.rs", 10).conditional("x > 5");
        assert!(bp.bp_type.is_conditional());
        assert_eq!(bp.condition, Some("x > 5".to_string()));
    }

    #[test]
    fn test_breakpoint_toggle() {
        let mut bp = Breakpoint::new("1", "/src/main.rs", 10);
        assert!(bp.enabled);
        bp.toggle();
        assert!(!bp.enabled);
        bp.toggle();
        assert!(bp.enabled);
    }

    #[test]
    fn test_breakpoint_location() {
        let bp = Breakpoint::new("1", "/src/main.rs", 42);
        assert_eq!(bp.location(), "main.rs:42");
    }

    #[test]
    fn test_breakpoints_state_add() {
        let mut state = BreakpointsState::new();
        state.add(Breakpoint::new("1", "/a.rs", 10));
        state.add(Breakpoint::new("2", "/b.rs", 20));
        assert_eq!(state.total_count(), 2);
    }

    #[test]
    fn test_breakpoints_state_remove() {
        let mut state = BreakpointsState::new();
        state.add(Breakpoint::new("1", "/a.rs", 10));
        let removed = state.remove("1");
        assert!(removed.is_some());
        assert_eq!(state.total_count(), 0);
    }

    #[test]
    fn test_breakpoints_state_toggle_all() {
        let mut state = BreakpointsState::new();
        state.add(Breakpoint::new("1", "/a.rs", 10));
        state.add(Breakpoint::new("2", "/b.rs", 20));
        state.toggle_all();
        assert!(state.breakpoints.iter().all(|b| !b.enabled));
        state.toggle_all();
        assert!(state.breakpoints.iter().all(|b| b.enabled));
    }

    #[test]
    fn test_breakpoints_state_clear_all() {
        let mut state = BreakpointsState::new();
        state.add(Breakpoint::new("1", "/a.rs", 10));
        state.clear_all();
        assert!(state.breakpoints.is_empty());
    }

    #[test]
    fn test_breakpoints_update_add() {
        let mut breakpoints = Breakpoints::default();
        let result = breakpoints.update(BreakpointsMessage::Add(Breakpoint::new("1", "/a.rs", 10)));
        assert_eq!(result, Some("/a.rs".to_string()));
        assert_eq!(breakpoints.state().total_count(), 1);
    }

    #[test]
    fn test_breakpoint_exception() {
        let bp = Breakpoint::exception();
        assert_eq!(bp.bp_type, BreakpointType::Exception);
        assert!(bp.location().is_empty());
    }
}
