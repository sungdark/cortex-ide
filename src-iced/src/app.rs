use crate::message::AppMessage;
use crate::theme::CortexTheme;
use cortex_app::design::tokens;
use iced::widget::{button, column, container, row, text};
use iced::{Alignment, Color, Element, Length, Task, Theme};

pub struct CortexApp {
    theme: CortexTheme,
    workspace: Option<String>,
    active_tab: Tab,
    editor_states: Vec<EditorState>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Editor,
    Terminal,
    Git,
    Debug,
    Extensions,
}

#[derive(Debug, Clone)]
pub struct EditorState {
    pub path: String,
    pub language: String,
    pub modified: bool,
}

impl Default for CortexApp {
    fn default() -> Self {
        Self {
            theme: CortexTheme::default(),
            workspace: None,
            active_tab: Tab::default(),
            editor_states: Vec::new(),
        }
    }
}

impl CortexApp {
    pub fn update(&mut self, message: AppMessage) -> Task<AppMessage> {
        match message {
            AppMessage::File(msg) => self.handle_file_message(msg),
            AppMessage::Editor(msg) => self.handle_editor_message(msg),
            AppMessage::Terminal(msg) => self.handle_terminal_message(msg),
            AppMessage::Git(msg) => self.handle_git_message(msg),
            AppMessage::System(msg) => self.handle_system_message(msg),
        }
    }

    fn handle_file_message(&mut self, msg: FileMessage) -> Task<AppMessage> {
        match msg {
            FileMessage::Open(path) => {
                self.editor_states.push(EditorState {
                    path: path.clone(),
                    language: detect_language(&path),
                    modified: false,
                });
                self.active_tab = Tab::Editor;
            }
            FileMessage::Close(path) => {
                self.editor_states.retain(|e| e.path != path);
            }
            FileMessage::Save(path) => {
                if let Some(editor) = self.editor_states.iter_mut().find(|e| e.path == path) {
                    editor.modified = false;
                }
            }
            FileMessage::SaveAll => {
                for editor in &mut self.editor_states {
                    editor.modified = false;
                }
            }
        }
        Task::none()
    }

    fn handle_editor_message(&mut self, _msg: EditorMessage) -> Task<AppMessage> {
        Task::none()
    }

    fn handle_terminal_message(&mut self, _msg: TerminalMessage) -> Task<AppMessage> {
        Task::none()
    }

    fn handle_git_message(&mut self, _msg: GitMessage) -> Task<AppMessage> {
        Task::none()
    }

    fn handle_system_message(&mut self, msg: SystemMessage) -> Task<AppMessage> {
        match msg {
            SystemMessage::SwitchTab(tab) => {
                self.active_tab = tab;
            }
            SystemMessage::ToggleTheme => {
                self.theme.toggle();
            }
            SystemMessage::OpenWorkspace(path) => {
                self.workspace = Some(path);
            }
            SystemMessage::CloseWorkspace => {
                self.workspace = None;
                self.editor_states.clear();
            }
        }
        Task::none()
    }

    pub fn view(&self) -> Element<'_, AppMessage> {
        let toks = tokens::tokens();

        let titlebar = self.view_titlebar(&toks);
        let sidebar = self.view_sidebar(&toks);
        let main_content = self.view_main_content(&toks);
        let statusbar = self.view_statusbar(&toks);

        let body = row![sidebar, main_content].spacing(0).height(Length::Fill);

        column![titlebar, body, statusbar]
            .spacing(0)
            .height(Length::Fill)
            .into()
    }

    fn view_titlebar(&self, toks: &tokens::Tokens) -> Element<'_, AppMessage> {
        let title = text("Cortex IDE").size(14);

        let tabs = row![
            self.tab_button("Editor", Tab::Editor, toks),
            self.tab_button("Terminal", Tab::Terminal, toks),
            self.tab_button("Git", Tab::Git, toks),
            self.tab_button("Debug", Tab::Debug, toks),
            self.tab_button("Extensions", Tab::Extensions, toks),
        ]
        .spacing(4);

        container(row![title, tabs].spacing(16).align_y(Alignment::Center))
            .padding([0, 16])
            .height(Length::Fixed(toks.dimensions.titlebar))
            .width(Length::Fill)
            .into()
    }

    fn tab_button(
        &self,
        label: &'static str,
        tab: Tab,
        toks: &tokens::Tokens,
    ) -> Element<'static, AppMessage> {
        let is_active = self.active_tab == tab;
        let btn = button(text(label).size(12)).on_press_maybe(if is_active {
            None
        } else {
            Some(AppMessage::System(SystemMessage::SwitchTab(tab)))
        });

        let radius = toks.radius.xs;
        let accent_hex = toks.colors.accent;

        container(btn)
            .padding([4, 12])
            .style(move |_theme: &Theme| {
                let accent = parse_color_static(accent_hex);
                iced::widget::container::Style {
                    background: if is_active {
                        Some(iced::Background::Color(accent.scale_alpha(0.15)))
                    } else {
                        None
                    },
                    border: iced::Border {
                        radius: radius.into(),
                        width: 0.0,
                        color: Color::TRANSPARENT,
                    },
                    ..Default::default()
                }
            })
            .into()
    }

    fn view_sidebar(&self, toks: &tokens::Tokens) -> Element<'_, AppMessage> {
        let bg_hex = toks.colors.background_secondary;
        container(text("Sidebar"))
            .padding(toks.spacing.three)
            .width(Length::Fixed(toks.dimensions.sidebar_sm))
            .height(Length::Fill)
            .style(move |_theme: &Theme| iced::widget::container::Style {
                background: Some(iced::Background::Color(parse_color_static(bg_hex))),
                border: iced::Border {
                    radius: iced::border::Radius::default(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..Default::default()
            })
            .into()
    }

    fn view_main_content(&self, toks: &tokens::Tokens) -> Element<'_, AppMessage> {
        let content = match self.active_tab {
            Tab::Editor => self.view_editor_panel(toks),
            Tab::Terminal => self.view_terminal_panel(toks),
            Tab::Git => self.view_git_panel(toks),
            Tab::Debug => self.view_debug_panel(toks),
            Tab::Extensions => self.view_extensions_panel(toks),
        };

        container(content)
            .padding(0)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    fn view_editor_panel(&self, toks: &tokens::Tokens) -> Element<'_, AppMessage> {
        if self.editor_states.is_empty() {
            return container(
                column![
                    text("No files open").size(16),
                    text("Open a file to start editing").size(12),
                ]
                .spacing(8)
                .align_x(Alignment::Center),
            )
            .center(Length::Fill)
            .into();
        }

        let mut tabs_col = column![].spacing(2);
        for editor in &self.editor_states {
            let label = if editor.modified {
                format!("* {}", editor.path)
            } else {
                editor.path.clone()
            };
            tabs_col = tabs_col.push(text(label).size(12));
        }

        container(column![tabs_col, text("Editor content...").size(14)].spacing(8))
            .padding(toks.spacing.three)
            .into()
    }

    fn view_terminal_panel(&self, toks: &tokens::Tokens) -> Element<'_, AppMessage> {
        container(
            column![
                text("Terminal").size(14),
                text("PTY output would render here").size(12),
            ]
            .spacing(8),
        )
        .padding(toks.spacing.three)
        .into()
    }

    fn view_git_panel(&self, toks: &tokens::Tokens) -> Element<'_, AppMessage> {
        container(column![text("Git").size(14), text("Source control panel").size(12),].spacing(8))
            .padding(toks.spacing.three)
            .into()
    }

    fn view_debug_panel(&self, toks: &tokens::Tokens) -> Element<'_, AppMessage> {
        container(column![text("Debug").size(14), text("Debugger panel").size(12),].spacing(8))
            .padding(toks.spacing.three)
            .into()
    }

    fn view_extensions_panel(&self, toks: &tokens::Tokens) -> Element<'_, AppMessage> {
        container(
            column![
                text("Extensions").size(14),
                text("Extension marketplace").size(12),
            ]
            .spacing(8),
        )
        .padding(toks.spacing.three)
        .into()
    }

    fn view_statusbar(&self, toks: &tokens::Tokens) -> Element<'_, AppMessage> {
        let workspace_text = self
            .workspace
            .as_ref()
            .map(|p| p.as_str())
            .unwrap_or("No workspace");

        let bg_hex = toks.colors.background_secondary;
        let status_text = format!(
            "{} | Tabs: {} | Theme: {}",
            workspace_text,
            self.editor_states.len(),
            self.theme.name()
        );

        container(text(status_text).size(11))
            .padding([0, 8])
            .height(Length::Fixed(toks.dimensions.statusbar))
            .width(Length::Fill)
            .style(move |_theme: &Theme| iced::widget::container::Style {
                background: Some(iced::Background::Color(parse_color_static(bg_hex))),
                border: iced::Border {
                    radius: iced::border::Radius::default(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..Default::default()
            })
            .into()
    }
}

fn detect_language(path: &str) -> String {
    let ext = path.rsplit('.').next().unwrap_or("");
    match ext {
        "rs" => "Rust",
        "ts" => "TypeScript",
        "tsx" => "TypeScript React",
        "js" => "JavaScript",
        "jsx" => "JavaScript React",
        "py" => "Python",
        "go" => "Go",
        "java" => "Java",
        "c" => "C",
        "cpp" => "C++",
        "h" => "C Header",
        "hpp" => "C++ Header",
        "json" => "JSON",
        "yaml" | "yml" => "YAML",
        "toml" => "TOML",
        "md" => "Markdown",
        "css" => "CSS",
        "scss" => "SCSS",
        "html" => "HTML",
        "sql" => "SQL",
        _ => "Plain Text",
    }
    .to_string()
}

fn parse_color_static(hex: &str) -> Color {
    let hex = hex.strip_prefix('#').unwrap_or(hex);
    let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0);
    let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0);
    let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0);
    Color::from_rgb8(r, g, b)
}

trait ColorExt {
    fn scale_alpha(self, factor: f32) -> Self;
}

impl ColorExt for Color {
    fn scale_alpha(self, factor: f32) -> Self {
        Self {
            a: (self.a * factor).min(1.0),
            ..self
        }
    }
}

#[derive(Debug, Clone)]
pub enum FileMessage {
    Open(String),
    Close(String),
    Save(String),
    SaveAll,
}

#[derive(Debug, Clone)]
pub enum EditorMessage {
    CursorMove { line: usize, column: usize },
    InsertText { text: String },
    DeleteText { start: usize, end: usize },
    FoldToggle { line: usize },
}

#[derive(Debug, Clone)]
pub enum TerminalMessage {
    Input(String),
    Resize { width: usize, height: usize },
    Scroll { lines: isize },
}

#[derive(Debug, Clone)]
pub enum GitMessage {
    Commit { message: String },
    Stage { path: String },
    Unstage { path: String },
    Pull,
    Push,
}

#[derive(Debug, Clone)]
pub enum SystemMessage {
    SwitchTab(Tab),
    ToggleTheme,
    OpenWorkspace(String),
    CloseWorkspace,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cortex_app_default() {
        let app = CortexApp::default();
        assert!(app.workspace.is_none());
        assert!(app.editor_states.is_empty());
        assert!(matches!(app.active_tab, Tab::Editor));
    }

    #[test]
    fn test_detect_language() {
        assert_eq!(detect_language("main.rs"), "Rust");
        assert_eq!(detect_language("app.tsx"), "TypeScript React");
        assert_eq!(detect_language("index.js"), "JavaScript");
        assert_eq!(detect_language("script.py"), "Python");
        assert_eq!(detect_language("Cargo.toml"), "TOML");
        assert_eq!(detect_language("README.md"), "Markdown");
    }

    #[test]
    fn test_file_message_handling() {
        let mut app = CortexApp::default();
        app.update(AppMessage::File(FileMessage::Open("test.rs".into())));
        assert_eq!(app.editor_states.len(), 1);
        assert_eq!(app.editor_states[0].path, "test.rs");
        assert!(!app.editor_states[0].modified);

        app.update(AppMessage::File(FileMessage::Close("test.rs".into())));
        assert!(app.editor_states.is_empty());
    }

    #[test]
    fn test_switch_tab() {
        let mut app = CortexApp::default();
        app.update(AppMessage::System(SystemMessage::SwitchTab(Tab::Git)));
        assert!(matches!(app.active_tab, Tab::Git));

        app.update(AppMessage::System(SystemMessage::SwitchTab(Tab::Terminal)));
        assert!(matches!(app.active_tab, Tab::Terminal));
    }

    #[test]
    fn test_toggle_theme() {
        let mut app = CortexApp::default();
        let initial_is_dark = app.theme.is_dark();
        app.update(AppMessage::System(SystemMessage::ToggleTheme));
        assert_ne!(app.theme.is_dark(), initial_is_dark);
    }

    #[test]
    fn test_open_workspace() {
        let mut app = CortexApp::default();
        app.update(AppMessage::System(SystemMessage::OpenWorkspace(
            "/home/user/project".into(),
        )));
        assert_eq!(app.workspace, Some("/home/user/project".to_string()));
    }

    #[test]
    fn test_close_workspace() {
        let mut app = CortexApp::default();
        app.workspace = Some("/test/workspace".into());
        app.editor_states.push(EditorState {
            path: "test.rs".into(),
            language: "Rust".into(),
            modified: true,
        });
        app.update(AppMessage::System(SystemMessage::CloseWorkspace));
        assert!(app.workspace.is_none());
        assert!(app.editor_states.is_empty());
    }

    #[test]
    fn test_parse_color_static() {
        let color = parse_color_static("#B2FF22");
        assert!((color.r * 255.0 - 178.0).abs() < 1.0);
        assert!((color.g * 255.0 - 255.0).abs() < 1.0);
        assert!((color.b * 255.0 - 34.0).abs() < 1.0);
    }
}
