//! Debug Panel - Breakpoints, call stack, variables, and watch expressions
//!
//! Design specifications from Figma:
//! - Breakpoint color: #EF4444 (BREAKPOINT_COLOR)
//! - Panel sections with collapsible headers
//! - Variable tree with indentation
//! - Call stack frames with file:line display

use crate::theme::tokens::{
    BG_PRIMARY, BG_SURFACE, BORDER_DEFAULT, BREAKPOINT_COLOR, FONT_SIZE_CODE, RADIUS_8, RADIUS_12,
    SPACE_8, SPACE_12, SPACE_16, TEXT_SECONDARY,
};
use iced::widget::{column, container, row, scrollable, text, toggler};
use iced::{Alignment, Background, Border, Color, Element, Length};

// =============================================================================
// BREAKPOINT TYPES
// =============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BreakpointType {
    Line,
    Conditional,
    Logpoint,
    Exception,
}

#[derive(Debug, Clone)]
pub struct Breakpoint {
    pub id: String,
    pub file: String,
    pub line: u32,
    pub enabled: bool,
    pub bp_type: BreakpointType,
    pub condition: Option<String>,
}

impl Breakpoint {
    pub fn new(id: impl Into<String>, file: impl Into<String>, line: u32) -> Self {
        Self {
            id: id.into(),
            file: file.into(),
            line,
            enabled: true,
            bp_type: BreakpointType::Line,
            condition: None,
        }
    }

    pub fn conditional(mut self, condition: impl Into<String>) -> Self {
        self.bp_type = BreakpointType::Conditional;
        self.condition = Some(condition.into());
        self
    }

    pub fn location(&self) -> String {
        let filename = self.file.rsplit('/').next().unwrap_or(&self.file);
        format!("{}:{}", filename, self.line)
    }

    pub fn toggle(&mut self) {
        self.enabled = !self.enabled;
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
        self.breakpoints.push(bp);
    }

    pub fn toggle(&mut self, id: &str) {
        if let Some(bp) = self.breakpoints.iter_mut().find(|b| b.id == id) {
            bp.toggle();
        }
    }

    pub fn remove(&mut self, id: &str) {
        self.breakpoints.retain(|b| b.id != id);
    }

    pub fn enabled_count(&self) -> usize {
        self.breakpoints.iter().filter(|b| b.enabled).count()
    }
}

// =============================================================================
// CALL STACK TYPES
// =============================================================================

#[derive(Debug, Clone)]
pub struct CallStackFrame {
    pub id: String,
    pub function: String,
    pub file: String,
    pub line: u32,
    pub column: u32,
    pub is_top: bool,
}

impl CallStackFrame {
    pub fn new(id: impl Into<String>, function: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            function: function.into(),
            file: String::new(),
            line: 0,
            column: 0,
            is_top: false,
        }
    }

    pub fn at(mut self, file: impl Into<String>, line: u32) -> Self {
        self.file = file.into();
        self.line = line;
        self
    }

    pub fn location(&self) -> String {
        if self.file.is_empty() {
            return String::new();
        }
        let filename = self.file.rsplit('/').next().unwrap_or(&self.file);
        format!("{}:{}", filename, self.line)
    }
}

#[derive(Debug, Clone, Default)]
pub struct CallStackState {
    pub frames: Vec<CallStackFrame>,
    pub selected_id: Option<String>,
}

impl CallStackState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, frame: CallStackFrame) {
        self.frames.push(frame);
    }

    pub fn select(&mut self, id: &str) {
        self.selected_id = Some(id.to_string());
    }
}

// =============================================================================
// VARIABLES TYPES
// =============================================================================

#[derive(Debug, Clone)]
pub struct Variable {
    pub name: String,
    pub value: String,
    pub var_type: String,
    pub children: Vec<Variable>,
    pub expanded: bool,
}

impl Variable {
    pub fn new(name: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            value: value.into(),
            var_type: String::new(),
            children: Vec::new(),
            expanded: false,
        }
    }

    pub fn typed(mut self, var_type: impl Into<String>) -> Self {
        self.var_type = var_type.into();
        self
    }

    pub fn child(mut self, child: Variable) -> Self {
        self.children.push(child);
        self
    }
}

#[derive(Debug, Clone, Default)]
pub struct VariablesState {
    pub scopes: Vec<(String, Vec<Variable>)>,
}

impl VariablesState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_scope(&mut self, name: impl Into<String>, vars: Vec<Variable>) {
        self.scopes.push((name.into(), vars));
    }
}

// =============================================================================
// WATCH TYPES
// =============================================================================

#[derive(Debug, Clone)]
pub struct WatchExpression {
    pub id: String,
    pub expression: String,
    pub value: Option<String>,
    pub error: Option<String>,
}

impl WatchExpression {
    pub fn new(id: impl Into<String>, expression: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            expression: expression.into(),
            value: None,
            error: None,
        }
    }

    pub fn with_value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self.error = None;
        self
    }

    pub fn with_error(mut self, error: impl Into<String>) -> Self {
        self.error = Some(error.into());
        self.value = None;
        self
    }
}

#[derive(Debug, Clone, Default)]
pub struct WatchState {
    pub expressions: Vec<WatchExpression>,
}

impl WatchState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, expr: WatchExpression) {
        self.expressions.push(expr);
    }

    pub fn remove(&mut self, id: &str) {
        self.expressions.retain(|e| e.id != id);
    }

    pub fn update(&mut self, id: &str, value: impl Into<String>) {
        if let Some(expr) = self.expressions.iter_mut().find(|e| e.id == id) {
            expr.value = Some(value.into());
            expr.error = None;
        }
    }
}

// =============================================================================
// DEBUG PANEL MESSAGE
// =============================================================================

#[derive(Debug, Clone)]
pub enum DebugPanelMessage {
    ToggleBreakpoint(String),
    RemoveBreakpoint(String),
    SelectFrame(String),
    ToggleVariable(String),
    AddWatch(String),
    RemoveWatch(String),
    StepOver,
    StepInto,
    StepOut,
    Continue,
    Pause,
}

// =============================================================================
// DEBUG PANEL
// =============================================================================

pub struct DebugPanel {
    breakpoints: BreakpointsState,
    call_stack: CallStackState,
    variables: VariablesState,
    watch: WatchState,
    is_debugging: bool,
}

impl DebugPanel {
    pub fn new() -> Self {
        Self {
            breakpoints: BreakpointsState::new(),
            call_stack: CallStackState::new(),
            variables: VariablesState::new(),
            watch: WatchState::new(),
            is_debugging: false,
        }
    }

    pub fn with_breakpoints(mut self, bp: BreakpointsState) -> Self {
        self.breakpoints = bp;
        self
    }

    pub fn with_call_stack(mut self, cs: CallStackState) -> Self {
        self.is_debugging = !cs.frames.is_empty();
        self.call_stack = cs;
        self
    }

    pub fn with_variables(mut self, vars: VariablesState) -> Self {
        self.variables = vars;
        self
    }

    pub fn with_watch(mut self, watch: WatchState) -> Self {
        self.watch = watch;
        self
    }

    pub fn update(&mut self, message: DebugPanelMessage) {
        match message {
            DebugPanelMessage::ToggleBreakpoint(id) => self.breakpoints.toggle(&id),
            DebugPanelMessage::RemoveBreakpoint(id) => self.breakpoints.remove(&id),
            DebugPanelMessage::SelectFrame(id) => self.call_stack.select(&id),
            DebugPanelMessage::ToggleVariable(_path) => {}
            DebugPanelMessage::AddWatch(_expr) => {}
            DebugPanelMessage::RemoveWatch(id) => self.watch.remove(&id),
            DebugPanelMessage::StepOver
            | DebugPanelMessage::StepInto
            | DebugPanelMessage::StepOut
            | DebugPanelMessage::Continue
            | DebugPanelMessage::Pause => {}
        }
    }

    fn view_breakpoint_item<'a>(&self, bp: &'a Breakpoint) -> Element<'a, DebugPanelMessage> {
        let breakpoint_color = crate::theme::tokens::parse_color_or(
            BREAKPOINT_COLOR,
            Color::from_rgb8(0xEF, 0x44, 0x44),
        );

        let toggle =
            toggler(bp.enabled).on_toggle(|_| DebugPanelMessage::ToggleBreakpoint(bp.id.clone()));

        let location = text(bp.location()).size(FONT_SIZE_CODE);

        let icon = text("●").size(12).color(if bp.enabled {
            breakpoint_color
        } else {
            crate::theme::tokens::parse_color_or(TEXT_SECONDARY, Color::from_rgb8(0x8C, 0x8D, 0x8F))
        });

        row![toggle, icon, location]
            .spacing(SPACE_8 as f32)
            .align_y(Alignment::Center)
            .padding([SPACE_4 as u16, SPACE_8 as u16])
            .width(Length::Fill)
            .into()
    }

    fn view_breakpoints_section(&self) -> Element<'_, DebugPanelMessage> {
        let header = text("Breakpoints")
            .size(12)
            .color(crate::theme::tokens::parse_color_or(
                TEXT_SECONDARY,
                Color::from_rgb8(0x8C, 0x8D, 0x8F),
            ));

        let mut content = column![container(header).padding([SPACE_4 as u16, SPACE_8 as u16])]
            .spacing(SPACE_4 as f32);

        if self.breakpoints.breakpoints.is_empty() {
            let empty =
                text("No breakpoints")
                    .size(11)
                    .color(crate::theme::tokens::parse_color_or(
                        TEXT_SECONDARY,
                        Color::from_rgb8(0x8C, 0x8D, 0x8F),
                    ));
            content = content.push(container(empty).padding([SPACE_8 as u16, SPACE_16 as u16]));
        } else {
            for bp in &self.breakpoints.breakpoints {
                content = content.push(self.view_breakpoint_item(bp));
            }
        }

        container(content)
            .padding(SPACE_4)
            .width(Length::Fill)
            .style(|_theme| container::Style {
                background: Some(Background::Color(crate::theme::tokens::parse_color_or(
                    BG_SURFACE,
                    Color::from_rgb8(0x1C, 0x1C, 0x1D),
                ))),
                border: Border {
                    radius: RADIUS_8.into(),
                    width: 1.0,
                    color: crate::theme::tokens::parse_color_or(
                        BORDER_DEFAULT,
                        Color::from_rgb8(0x2E, 0x2F, 0x31),
                    ),
                },
                ..Default::default()
            })
            .into()
    }

    fn view_frame_item<'a>(&self, frame: &'a CallStackFrame) -> Element<'a, DebugPanelMessage> {
        let is_selected = self.call_stack.selected_id.as_deref() == Some(&frame.id);

        let func_text = text(&frame.function).size(FONT_SIZE_CODE);
        let loc_text = text(frame.location())
            .size(11)
            .color(crate::theme::tokens::parse_color_or(
                TEXT_SECONDARY,
                Color::from_rgb8(0x8C, 0x8D, 0x8F),
            ));

        let content = row![func_text, loc_text]
            .spacing(SPACE_8 as f32)
            .align_y(Alignment::Center);

        container(content)
            .padding([SPACE_4 as u16, SPACE_8 as u16])
            .width(Length::Fill)
            .style(move |_theme| container::Style {
                background: Some(Background::Color(if is_selected {
                    crate::theme::tokens::parse_color_or(
                        BG_PRIMARY,
                        Color::from_rgb8(0x14, 0x14, 0x15),
                    )
                } else {
                    Color::TRANSPARENT
                })),
                ..Default::default()
            })
            .into()
    }

    fn view_call_stack_section(&self) -> Element<'_, DebugPanelMessage> {
        let header = text("Call Stack")
            .size(12)
            .color(crate::theme::tokens::parse_color_or(
                TEXT_SECONDARY,
                Color::from_rgb8(0x8C, 0x8D, 0x8F),
            ));

        let mut content = column![container(header).padding([SPACE_4 as u16, SPACE_8 as u16])]
            .spacing(SPACE_4 as f32);

        if self.call_stack.frames.is_empty() {
            let empty = text("Not paused")
                .size(11)
                .color(crate::theme::tokens::parse_color_or(
                    TEXT_SECONDARY,
                    Color::from_rgb8(0x8C, 0x8D, 0x8F),
                ));
            content = content.push(container(empty).padding([SPACE_8 as u16, SPACE_16 as u16]));
        } else {
            for frame in &self.call_stack.frames {
                content = content.push(self.view_frame_item(frame));
            }
        }

        container(content)
            .padding(SPACE_4)
            .width(Length::Fill)
            .style(|_theme| container::Style {
                background: Some(Background::Color(crate::theme::tokens::parse_color_or(
                    BG_SURFACE,
                    Color::from_rgb8(0x1C, 0x1C, 0x1D),
                ))),
                border: Border {
                    radius: RADIUS_8.into(),
                    width: 1.0,
                    color: crate::theme::tokens::parse_color_or(
                        BORDER_DEFAULT,
                        Color::from_rgb8(0x2E, 0x2F, 0x31),
                    ),
                },
                ..Default::default()
            })
            .into()
    }

    fn view_variable<'a>(&self, var: &'a Variable, depth: usize) -> Element<'a, DebugPanelMessage> {
        let name = text(&var.name).size(FONT_SIZE_CODE);
        let value = text(format!("= {}", var.value)).size(FONT_SIZE_CODE).color(
            crate::theme::tokens::parse_color_or(
                TEXT_SECONDARY,
                Color::from_rgb8(0x8C, 0x8D, 0x8F),
            ),
        );

        let expand_icon = if !var.children.is_empty() {
            text(if var.expanded { "▼" } else { "▶" }).size(10)
        } else {
            text("").size(10)
        };

        let indent = "  ".repeat(depth);
        let indent_text = text(indent).size(FONT_SIZE_CODE);

        row![indent_text, expand_icon, name, value]
            .spacing(SPACE_4 as f32)
            .align_y(Alignment::Center)
            .padding([SPACE_2 as u16, SPACE_4 as u16])
            .width(Length::Fill)
            .into()
    }

    fn view_variables_section(&self) -> Element<'_, DebugPanelMessage> {
        let header = text("Variables")
            .size(12)
            .color(crate::theme::tokens::parse_color_or(
                TEXT_SECONDARY,
                Color::from_rgb8(0x8C, 0x8D, 0x8F),
            ));

        let mut content = column![container(header).padding([SPACE_4 as u16, SPACE_8 as u16])]
            .spacing(SPACE_4 as f32);

        for (scope_name, vars) in &self.variables.scopes {
            let scope_header =
                text(scope_name)
                    .size(11)
                    .color(crate::theme::tokens::parse_color_or(
                        TEXT_SECONDARY,
                        Color::from_rgb8(0x8C, 0x8D, 0x8F),
                    ));
            content =
                content.push(container(scope_header).padding([SPACE_4 as u16, SPACE_8 as u16]));

            for var in vars {
                content = content.push(self.view_variable(var, 0));
            }
        }

        if self.variables.scopes.is_empty() {
            content = content.push(
                container(text("No variables").size(11).color(
                    crate::theme::tokens::parse_color_or(
                        TEXT_SECONDARY,
                        Color::from_rgb8(0x8C, 0x8D, 0x8F),
                    ),
                ))
                .padding([SPACE_8 as u16, SPACE_16 as u16]),
            );
        }

        container(content)
            .padding(SPACE_4)
            .width(Length::Fill)
            .style(|_theme| container::Style {
                background: Some(Background::Color(crate::theme::tokens::parse_color_or(
                    BG_SURFACE,
                    Color::from_rgb8(0x1C, 0x1C, 0x1D),
                ))),
                border: Border {
                    radius: RADIUS_8.into(),
                    width: 1.0,
                    color: crate::theme::tokens::parse_color_or(
                        BORDER_DEFAULT,
                        Color::from_rgb8(0x2E, 0x2F, 0x31),
                    ),
                },
                ..Default::default()
            })
            .into()
    }

    fn view_watch_section(&self) -> Element<'_, DebugPanelMessage> {
        let header = text("Watch")
            .size(12)
            .color(crate::theme::tokens::parse_color_or(
                TEXT_SECONDARY,
                Color::from_rgb8(0x8C, 0x8D, 0x8F),
            ));

        let mut content = column![container(header).padding([SPACE_4 as u16, SPACE_8 as u16])]
            .spacing(SPACE_4 as f32);

        if self.watch.expressions.is_empty() {
            content = content.push(
                container(text("No watch expressions").size(11).color(
                    crate::theme::tokens::parse_color_or(
                        TEXT_SECONDARY,
                        Color::from_rgb8(0x8C, 0x8D, 0x8F),
                    ),
                ))
                .padding([SPACE_8 as u16, SPACE_16 as u16]),
            );
        } else {
            for expr in &self.watch.expressions {
                let name = text(&expr.expression).size(FONT_SIZE_CODE);
                let value_text = if let Some(ref val) = expr.value {
                    text(format!("= {}", val)).size(FONT_SIZE_CODE).color(
                        crate::theme::tokens::parse_color_or(
                            TEXT_SECONDARY,
                            Color::from_rgb8(0x8C, 0x8D, 0x8F),
                        ),
                    )
                } else if let Some(ref err) = expr.error {
                    text(format!("! {}", err))
                        .size(FONT_SIZE_CODE)
                        .color(Color::from_rgb8(0xEF, 0x44, 0x44))
                } else {
                    text("...")
                        .size(FONT_SIZE_CODE)
                        .color(crate::theme::tokens::parse_color_or(
                            TEXT_SECONDARY,
                            Color::from_rgb8(0x8C, 0x8D, 0x8F),
                        ))
                };

                content = content.push(
                    row![name, value_text]
                        .spacing(SPACE_8 as f32)
                        .align_y(Alignment::Center)
                        .padding([SPACE_4 as u16, SPACE_8 as u16])
                        .width(Length::Fill),
                );
            }
        }

        container(content)
            .padding(SPACE_4)
            .width(Length::Fill)
            .style(|_theme| container::Style {
                background: Some(Background::Color(crate::theme::tokens::parse_color_or(
                    BG_SURFACE,
                    Color::from_rgb8(0x1C, 0x1C, 0x1D),
                ))),
                border: Border {
                    radius: RADIUS_8.into(),
                    width: 1.0,
                    color: crate::theme::tokens::parse_color_or(
                        BORDER_DEFAULT,
                        Color::from_rgb8(0x2E, 0x2F, 0x31),
                    ),
                },
                ..Default::default()
            })
            .into()
    }

    pub fn view(&self) -> Element<'_, DebugPanelMessage> {
        let breakpoints = self.view_breakpoints_section();
        let call_stack = self.view_call_stack_section();
        let variables = self.view_variables_section();
        let watch = self.view_watch_section();

        let content = column![breakpoints, call_stack, variables, watch]
            .spacing(SPACE_12 as f32)
            .padding(SPACE_8);

        container(scrollable(content))
            .padding(SPACE_12)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_theme| container::Style {
                background: Some(Background::Color(crate::theme::tokens::parse_color_or(
                    BG_PRIMARY,
                    Color::from_rgb8(0x14, 0x14, 0x15),
                ))),
                text_color: None,
                border: Border {
                    radius: RADIUS_12.into(),
                    width: 1.0,
                    color: crate::theme::tokens::parse_color_or(
                        BORDER_DEFAULT,
                        Color::from_rgb8(0x2E, 0x2F, 0x31),
                    ),
                },
                shadow: Default::default(),
                snap: true,
            })
            .into()
    }

    pub fn with_mock_data(mut self) -> Self {
        self.breakpoints = BreakpointsState {
            breakpoints: vec![
                Breakpoint::new("bp1", "src/main.rs", 42),
                Breakpoint::new("bp2", "src/lib.rs", 15).conditional("x > 5"),
                Breakpoint::new("bp3", "src/utils.rs", 89),
            ],
            selected_id: Some("bp1".to_string()),
        };

        self.call_stack = CallStackState {
            frames: vec![
                CallStackFrame::new("1", "foo()").at("src/main.rs", 42),
                CallStackFrame::new("2", "bar()").at("src/lib.rs", 15),
                CallStackFrame::new("3", "main()").at("src/main.rs", 10),
            ],
            selected_id: Some("1".to_string()),
        };

        let locals = vec![
            Variable::new("x", "42").typed("i32"),
            Variable::new("name", "\"hello\"").typed("&str"),
        ];
        self.variables.add_scope("Locals", locals);

        self.watch = WatchState {
            expressions: vec![
                WatchExpression::new("w1", "x + 1").with_value("43"),
                WatchExpression::new("w2", "name.len()").with_value("5"),
            ],
        };

        self.is_debugging = true;
        self
    }
}

impl Default for DebugPanel {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breakpoint_color_is_red() {
        assert_eq!(BREAKPOINT_COLOR, "#EF4444");
    }

    #[test]
    fn breakpoint_creation() {
        let bp = Breakpoint::new("1", "src/main.rs", 42);
        assert_eq!(bp.id, "1");
        assert_eq!(bp.line, 42);
        assert!(bp.enabled);
        assert_eq!(bp.bp_type, BreakpointType::Line);
    }

    #[test]
    fn breakpoint_conditional() {
        let bp = Breakpoint::new("1", "src/main.rs", 42).conditional("x > 5");
        assert_eq!(bp.bp_type, BreakpointType::Conditional);
        assert_eq!(bp.condition, Some("x > 5".to_string()));
    }

    #[test]
    fn breakpoint_location() {
        let bp = Breakpoint::new("1", "/home/user/project/src/main.rs", 42);
        assert_eq!(bp.location(), "main.rs:42");
    }

    #[test]
    fn breakpoint_toggle() {
        let mut bp = Breakpoint::new("1", "src/main.rs", 42);
        assert!(bp.enabled);
        bp.toggle();
        assert!(!bp.enabled);
        bp.toggle();
        assert!(bp.enabled);
    }

    #[test]
    fn breakpoints_state_add() {
        let mut state = BreakpointsState::new();
        state.add(Breakpoint::new("1", "a.rs", 10));
        state.add(Breakpoint::new("2", "b.rs", 20));
        assert_eq!(state.breakpoints.len(), 2);
    }

    #[test]
    fn breakpoints_state_toggle() {
        let mut state = BreakpointsState::new();
        state.add(Breakpoint::new("1", "a.rs", 10));
        assert!(state.breakpoints[0].enabled);
        state.toggle("1");
        assert!(!state.breakpoints[0].enabled);
    }

    #[test]
    fn call_stack_frame_creation() {
        let frame = CallStackFrame::new("1", "foo()").at("src/main.rs", 42);
        assert_eq!(frame.function, "foo()");
        assert_eq!(frame.line, 42);
        assert_eq!(frame.location(), "main.rs:42");
    }

    #[test]
    fn variable_creation() {
        let var = Variable::new("x", "42").typed("i32");
        assert_eq!(var.name, "x");
        assert_eq!(var.value, "42");
        assert_eq!(var.var_type, "i32");
    }

    #[test]
    fn watch_expression_creation() {
        let expr = WatchExpression::new("w1", "x + 1").with_value("43");
        assert_eq!(expr.expression, "x + 1");
        assert_eq!(expr.value, Some("43".to_string()));
        assert!(expr.error.is_none());
    }

    #[test]
    fn watch_expression_error() {
        let expr = WatchExpression::new("w1", "invalid").with_error("undefined");
        assert!(expr.value.is_none());
        assert_eq!(expr.error, Some("undefined".to_string()));
    }

    #[test]
    fn debug_panel_creation() {
        let panel = DebugPanel::new();
        assert!(panel.breakpoints.breakpoints.is_empty());
        assert!(panel.call_stack.frames.is_empty());
    }

    #[test]
    fn debug_panel_with_mock_data() {
        let panel = DebugPanel::new().with_mock_data();
        assert_eq!(panel.breakpoints.breakpoints.len(), 3);
        assert_eq!(panel.call_stack.frames.len(), 3);
        assert!(!panel.variables.scopes.is_empty());
        assert_eq!(panel.watch.expressions.len(), 2);
        assert!(panel.is_debugging);
    }

    #[test]
    fn debug_panel_view_renders() {
        let panel = DebugPanel::new().with_mock_data();
        let _view: Element<'_, DebugPanelMessage> = panel.view();
    }

    #[test]
    fn debug_panel_tokens_match_figma() {
        use crate::theme::tokens::TEXT_PRIMARY;
        assert_eq!(BG_PRIMARY, "#141415");
        assert_eq!(BG_SURFACE, "#1C1C1D");
        assert_eq!(BORDER_DEFAULT, "#2E2F31");
        assert_eq!(BREAKPOINT_COLOR, "#EF4444");
        assert_eq!(TEXT_PRIMARY, "#FCFCFC");
        assert_eq!(TEXT_SECONDARY, "#8C8D8F");
    }
}

const SPACE_2: u16 = 2;
const SPACE_4: u16 = 4;
