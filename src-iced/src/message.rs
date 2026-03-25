use crate::app::{EditorMessage, FileMessage, GitMessage, SystemMessage, TerminalMessage};

#[derive(Debug, Clone)]
pub enum AppMessage {
    File(FileMessage),
    Editor(EditorMessage),
    Terminal(TerminalMessage),
    Git(GitMessage),
    System(SystemMessage),
}

#[cfg(test)]
mod tests {
    use crate::app::Tab;

    use super::*;

    #[test]
    fn test_app_message_variants() {
        let file_msg = AppMessage::File(FileMessage::Open("test.rs".into()));
        assert!(matches!(file_msg, AppMessage::File(_)));

        let editor_msg = AppMessage::Editor(EditorMessage::CursorMove { line: 0, column: 0 });
        assert!(matches!(editor_msg, AppMessage::Editor(_)));

        let terminal_msg = AppMessage::Terminal(TerminalMessage::Input("ls".into()));
        assert!(matches!(terminal_msg, AppMessage::Terminal(_)));

        let git_msg = AppMessage::Git(GitMessage::Commit {
            message: "test".into(),
        });
        assert!(matches!(git_msg, AppMessage::Git(_)));

        let system_msg = AppMessage::System(SystemMessage::SwitchTab(Tab::Editor));
        assert!(matches!(system_msg, AppMessage::System(_)));
    }
}
