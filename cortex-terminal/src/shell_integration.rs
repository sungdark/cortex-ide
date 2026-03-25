//! Shell integration state for tracking command prompts, working directory,
//! and command history. Actual OSC sequence parsing happens in src-tauri.

use std::path::PathBuf;

/// Shell integration markers (OSC sequences state)
#[derive(Debug, Clone)]
pub struct ShellMarkers {
    pub prompt_start: bool,
    pub prompt_end: bool,
    pub command_start: bool,
    pub command_end: bool,
}

/// A command that was executed
#[derive(Debug, Clone)]
pub struct ExecutedCommand {
    pub command: String,
    pub exit_code: Option<i32>,
    pub start_time: u64,
    pub end_time: Option<u64>,
    pub working_directory: PathBuf,
}

/// Shell integration state
pub struct ShellIntegrationState {
    pub current_directory: PathBuf,
    pub prompt_text: String,
    pub current_command: Option<String>,
    pub command_history: Vec<ExecutedCommand>,
    pub max_history: usize,
    pub markers: ShellMarkers,
}

impl ShellIntegrationState {
    pub fn new() -> Self {
        Self {
            current_directory: PathBuf::new(),
            prompt_text: String::new(),
            current_command: None,
            command_history: Vec::new(),
            max_history: 1000,
            markers: ShellMarkers {
                prompt_start: false,
                prompt_end: false,
                command_start: false,
                command_end: false,
            },
        }
    }

    pub fn set_directory(&mut self, path: PathBuf) {
        self.current_directory = path;
    }

    pub fn begin_prompt(&mut self) {
        self.markers.prompt_start = true;
        self.markers.prompt_end = false;
        self.prompt_text.clear();
    }

    pub fn end_prompt(&mut self, text: &str) {
        self.prompt_text = text.to_string();
        self.markers.prompt_end = true;
    }

    pub fn begin_command(&mut self, command: &str) {
        self.markers.command_start = true;
        self.markers.command_end = false;
        self.current_command = Some(command.to_string());
    }

    pub fn end_command(&mut self, exit_code: i32) {
        self.markers.command_end = true;

        if let Some(cmd) = self.current_command.take() {
            let current_time = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);

            self.command_history.push(ExecutedCommand {
                command: cmd,
                exit_code: Some(exit_code),
                start_time: current_time.saturating_sub(1),
                end_time: Some(current_time),
                working_directory: self.current_directory.clone(),
            });

            if self.command_history.len() > self.max_history {
                self.command_history.remove(0);
            }
        }
    }

    pub fn last_command(&self) -> Option<&ExecutedCommand> {
        self.command_history.last()
    }

    pub fn is_at_prompt(&self) -> bool {
        self.markers.prompt_end && !self.markers.command_start
    }

    pub fn get_recent_commands(&self, count: usize) -> Vec<&str> {
        self.command_history
            .iter()
            .rev()
            .take(count)
            .map(|c| c.command.as_str())
            .collect()
    }
}

impl Default for ShellIntegrationState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_command_lifecycle() {
        let mut state = ShellIntegrationState::new();
        state.set_directory(PathBuf::from("/home/user"));

        state.begin_prompt();
        state.end_prompt("$ ");

        assert!(state.is_at_prompt());
        assert_eq!(state.prompt_text, "$ ");

        state.begin_command("ls -la");
        state.end_command(0);

        assert!(state.last_command().is_some());
        assert_eq!(state.last_command().unwrap().command, "ls -la");
        assert_eq!(state.last_command().unwrap().exit_code, Some(0));
    }

    #[test]
    fn test_command_history() {
        let mut state = ShellIntegrationState::new();

        state.begin_command("cmd1");
        state.end_command(0);
        state.begin_command("cmd2");
        state.end_command(1);

        let recent = state.get_recent_commands(5);
        assert_eq!(recent.len(), 2);
        assert_eq!(recent[0], "cmd2");
        assert_eq!(recent[1], "cmd1");
    }

    #[test]
    fn test_history_limit() {
        let mut state = ShellIntegrationState::new();
        state.max_history = 3;

        for i in 0..5 {
            state.begin_command(&format!("cmd{}", i));
            state.end_command(0);
        }

        assert_eq!(state.command_history.len(), 3);
    }
}
