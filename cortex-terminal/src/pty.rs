use std::borrow::Cow;
use std::path::PathBuf;

/// Shell type
#[derive(Debug, Clone)]
pub enum ShellType {
    Bash,
    Zsh,
    Fish,
    PowerShell,
    Cmd,
    Sh,
    Custom(String),
}

impl ShellType {
    pub fn detect() -> Self {
        if let Ok(shell) = std::env::var("SHELL") {
            if shell.contains("zsh") {
                return ShellType::Zsh;
            } else if shell.contains("bash") {
                return ShellType::Bash;
            } else if shell.contains("fish") {
                return ShellType::Fish;
            }
        }
        
        if cfg!(windows) {
            ShellType::PowerShell
        } else {
            ShellType::Sh
        }
    }
    
    pub fn executable(&self) -> Cow<'static, str> {
        match self {
            ShellType::Bash => Cow::Borrowed("bash"),
            ShellType::Zsh => Cow::Borrowed("zsh"),
            ShellType::Fish => Cow::Borrowed("fish"),
            ShellType::PowerShell => Cow::Borrowed("pwsh"),
            ShellType::Cmd => Cow::Borrowed("cmd"),
            ShellType::Sh => Cow::Borrowed("sh"),
            ShellType::Custom(path) => Cow::Owned(path.clone()),
        }
    }
}

/// Shell process information
#[derive(Debug, Clone)]
pub struct ShellInfo {
    pub shell_type: ShellType,
    pub working_directory: PathBuf,
    pub environment_vars: Vec<(String, String)>,
}

impl ShellInfo {
    pub fn new(working_directory: PathBuf) -> Self {
        Self {
            shell_type: ShellType::detect(),
            working_directory,
            environment_vars: Vec::new(),
        }
    }
    
    pub fn with_shell(mut self, shell: ShellType) -> Self {
        self.shell_type = shell;
        self
    }
    
    pub fn with_env(mut self, key: &str, value: &str) -> Self {
        self.environment_vars.push((key.to_string(), value.to_string()));
        self
    }
}

/// PTY process state
#[derive(Debug, Clone)]
pub struct PtyState {
    pub process_id: Option<u32>,
    pub running: bool,
    pub exit_code: Option<i32>,
    pub shell_info: ShellInfo,
}

impl PtyState {
    pub fn new(shell_info: ShellInfo) -> Self {
        Self {
            process_id: None,
            running: false,
            exit_code: None,
            shell_info,
        }
    }
    
    pub fn set_running(&mut self, pid: u32) {
        self.process_id = Some(pid);
        self.running = true;
        self.exit_code = None;
    }
    
    pub fn set_exited(&mut self, code: i32) {
        self.running = false;
        self.exit_code = Some(code);
    }
    
    pub fn is_running(&self) -> bool {
        self.running
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_shell_info_new() {
        let info = ShellInfo::new(PathBuf::from("/home/user"));
        assert!(!info.working_directory.to_str().unwrap().is_empty());
    }
    
    #[test]
    fn test_shell_info_with_env() {
        let info = ShellInfo::new(PathBuf::from("/home/user"))
            .with_env("TERM", "xterm-256color")
            .with_env("COLORTERM", "truecolor");
        
        assert_eq!(info.environment_vars.len(), 2);
    }
    
    #[test]
    fn test_pty_state_lifecycle() {
        let info = ShellInfo::new(PathBuf::from("/home/user"));
        let mut pty = PtyState::new(info);
        
        assert!(!pty.is_running());
        
        pty.set_running(12345);
        assert!(pty.is_running());
        assert_eq!(pty.process_id, Some(12345));
        
        pty.set_exited(0);
        assert!(!pty.is_running());
        assert_eq!(pty.exit_code, Some(0));
    }
}
