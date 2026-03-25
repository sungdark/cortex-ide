use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use uuid::Uuid;

pub type SessionId = String;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SessionState {
    Initializing,
    Initialized,
    Launching,
    Running,
    Stopped,
    Stepping,
    Exited,
    Terminated,
    Disconnected,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionConfig {
    pub adapter_path: String,
    pub adapter_args: Vec<String>,
    pub program: PathBuf,
    pub cwd: Option<PathBuf>,
    pub env: HashMap<String, String>,
    pub stop_on_entry: bool,
    pub console: ConsoleMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConsoleMode {
    InternalConsole,
    IntegratedTerminal,
    ExternalTerminal,
}

impl Default for SessionConfig {
    fn default() -> Self {
        Self {
            adapter_path: String::new(),
            adapter_args: vec![],
            program: PathBuf::new(),
            cwd: None,
            env: HashMap::new(),
            stop_on_entry: false,
            console: ConsoleMode::IntegratedTerminal,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DebugSession {
    pub id: SessionId,
    pub name: String,
    pub state: SessionState,
    pub config: SessionConfig,
    pub active_thread_id: Option<u32>,
    pub thread_states: HashMap<u32, ThreadState>,
    pub breakpoints: HashMap<PathBuf, Vec<BreakpointInfo>>,
    pub call_stack: Vec<StackFrameInfo>,
    pub watch_expressions: Vec<WatchExpressionInfo>,
    pub output: Vec<OutputEvent>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThreadState {
    pub id: u32,
    pub name: String,
    pub running: bool,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BreakpointInfo {
    pub id: Option<u32>,
    pub path: PathBuf,
    pub line: u32,
    pub column: Option<u32>,
    pub condition: Option<String>,
    pub hit_condition: Option<String>,
    pub log_message: Option<String>,
    pub verified: bool,
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StackFrameInfo {
    pub id: u32,
    pub name: String,
    pub path: Option<PathBuf>,
    pub line: u32,
    pub column: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WatchExpressionInfo {
    pub id: String,
    pub expression: String,
    pub result: Option<String>,
    pub variables_reference: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutputEvent {
    pub category: OutputCategory,
    pub output: String,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OutputCategory {
    Console,
    Stdout,
    Stderr,
    Telemetry,
}

impl DebugSession {
    pub fn new(config: SessionConfig) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name: config
                .program
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("debug")
                .to_string(),
            state: SessionState::Initializing,
            config,
            active_thread_id: None,
            thread_states: HashMap::new(),
            breakpoints: HashMap::new(),
            call_stack: vec![],
            watch_expressions: vec![],
            output: vec![],
        }
    }

    pub fn set_state(&mut self, state: SessionState) {
        self.state = state;
    }

    pub fn add_breakpoint(&mut self, bp: BreakpointInfo) {
        self.breakpoints
            .entry(bp.path.clone())
            .or_default()
            .push(bp);
    }

    pub fn remove_breakpoint(&mut self, path: &PathBuf, line: u32) {
        if let Some(bps) = self.breakpoints.get_mut(path) {
            bps.retain(|bp| bp.line != line);
        }
    }

    pub fn update_breakpoint_verification(
        &mut self,
        path: &PathBuf,
        id: u32,
        verified: bool,
        actual_line: Option<u32>,
    ) {
        if let Some(bps) = self.breakpoints.get_mut(path) {
            for bp in bps.iter_mut() {
                if bp.id == Some(id) {
                    bp.verified = verified;
                    if let Some(line) = actual_line {
                        bp.line = line;
                    }
                    break;
                }
            }
        }
    }

    pub fn set_thread_state(&mut self, thread_id: u32, running: bool, reason: Option<String>) {
        let state = self.thread_states.entry(thread_id).or_insert(ThreadState {
            id: thread_id,
            name: format!("Thread {}", thread_id),
            running: false,
            reason: None,
        });
        state.running = running;
        state.reason = reason;
    }

    pub fn set_active_thread(&mut self, thread_id: u32) {
        self.active_thread_id = Some(thread_id);
    }

    pub fn set_call_stack(&mut self, frames: Vec<StackFrameInfo>) {
        self.call_stack = frames;
    }

    pub fn add_watch_expression(&mut self, expression: String) -> String {
        let id = Uuid::new_v4().to_string();
        self.watch_expressions.push(WatchExpressionInfo {
            id: id.clone(),
            expression,
            result: None,
            variables_reference: None,
        });
        id
    }

    pub fn update_watch_result(
        &mut self,
        id: &str,
        result: String,
        variables_reference: Option<u32>,
    ) {
        if let Some(watch) = self.watch_expressions.iter_mut().find(|w| w.id == id) {
            watch.result = Some(result);
            watch.variables_reference = variables_reference;
        }
    }

    pub fn remove_watch_expression(&mut self, id: &str) {
        self.watch_expressions.retain(|w| w.id != id);
    }

    pub fn add_output(&mut self, category: OutputCategory, output: String) {
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;

        self.output.push(OutputEvent {
            category,
            output,
            timestamp,
        });
    }

    pub fn clear_output(&mut self) {
        self.output.clear();
    }

    pub fn get_breakpoints_for_file(&self, path: &PathBuf) -> Option<&Vec<BreakpointInfo>> {
        self.breakpoints.get(path)
    }

    pub fn get_thread_state(&self, thread_id: u32) -> Option<&ThreadState> {
        self.thread_states.get(&thread_id)
    }

    pub fn is_running(&self) -> bool {
        matches!(self.state, SessionState::Running)
    }

    pub fn is_stopped(&self) -> bool {
        matches!(self.state, SessionState::Stopped | SessionState::Stepping)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_config() -> SessionConfig {
        SessionConfig {
            adapter_path: "test-adapter".to_string(),
            program: PathBuf::from("/test/program"),
            ..Default::default()
        }
    }

    #[test]
    fn test_session_creation() {
        let config = create_test_config();
        let session = DebugSession::new(config);
        assert_eq!(session.state, SessionState::Initializing);
        assert!(session.breakpoints.is_empty());
    }

    #[test]
    fn test_state_transitions() {
        let config = create_test_config();
        let mut session = DebugSession::new(config);

        session.set_state(SessionState::Initialized);
        assert_eq!(session.state, SessionState::Initialized);

        session.set_state(SessionState::Running);
        assert!(session.is_running());

        session.set_state(SessionState::Stopped);
        assert!(session.is_stopped());
    }

    #[test]
    fn test_breakpoint_management() {
        let config = create_test_config();
        let mut session = DebugSession::new(config);

        let path = PathBuf::from("/test/file.rs");
        let bp = BreakpointInfo {
            id: Some(1),
            path: path.clone(),
            line: 10,
            column: None,
            condition: None,
            hit_condition: None,
            log_message: None,
            verified: true,
            message: None,
        };

        session.add_breakpoint(bp);
        assert!(session.get_breakpoints_for_file(&path).is_some());
        assert_eq!(session.get_breakpoints_for_file(&path).unwrap().len(), 1);

        session.remove_breakpoint(&path, 10);
        assert!(session.get_breakpoints_for_file(&path).unwrap().is_empty());
    }

    #[test]
    fn test_thread_management() {
        let config = create_test_config();
        let mut session = DebugSession::new(config);

        session.set_thread_state(1, false, Some("breakpoint".to_string()));
        assert!(session.get_thread_state(1).is_some());
        assert!(!session.get_thread_state(1).unwrap().running);

        session.set_active_thread(1);
        assert_eq!(session.active_thread_id, Some(1));
    }

    #[test]
    fn test_watch_expressions() {
        let config = create_test_config();
        let mut session = DebugSession::new(config);

        let id = session.add_watch_expression("x + y".to_string());
        assert_eq!(session.watch_expressions.len(), 1);

        session.update_watch_result(&id, "42".to_string(), None);
        let watch = session
            .watch_expressions
            .iter()
            .find(|w| w.id == id)
            .unwrap();
        assert_eq!(watch.result, Some("42".to_string()));

        session.remove_watch_expression(&id);
        assert!(session.watch_expressions.is_empty());
    }

    #[test]
    fn test_output() {
        let config = create_test_config();
        let mut session = DebugSession::new(config);

        session.add_output(OutputCategory::Stdout, "Hello".to_string());
        session.add_output(OutputCategory::Stderr, "Error".to_string());

        assert_eq!(session.output.len(), 2);
        assert_eq!(session.output[0].category, OutputCategory::Stdout);

        session.clear_output();
        assert!(session.output.is_empty());
    }

    #[test]
    fn test_default_config() {
        let config = SessionConfig::default();
        assert!(config.adapter_path.is_empty());
        assert!(config.adapter_args.is_empty());
        assert!(config.program.as_os_str().is_empty());
        assert!(!config.stop_on_entry);
    }
}
