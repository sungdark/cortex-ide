//! VibeScreenVariant - Alternative Vibe screen layout
//!
//! Implements the "Vibe" screen variant from Figma node 406:5190.
//! This variant features:
//! - Left sidebar with workspace/project navigation (326px)
//! - Main content area with agent status, messages, and terminal (1181px)
//! - Header with Vibe/IDE toggle
//! - Footer with action controls
//!
//! # Design Specs (from Figma)
//! - Panel: 1543x929px, bg=#141415, border=#2E2F31, radius=24px
//! - Sidebar: 326x831px, bg=#141415
//! - Content: 1181x831px, bg=#1c1c1d
//! - Terminal: 419x186px
//!
//! # Animations
//! - Smart animate transitions: 50-100ms ease-out (EASE_OUT)
//! - Hover states on all interactive elements

use iced::widget::{Space, column, container, mouse_area, row, scrollable, text};
use iced::{Border, Color, Element, Length, Shadow, alignment};
use std::time::Instant;

use crate::theme::tokens::{
    ACCENT_BLUE, BG_ELEVATED, BG_PRIMARY, BG_SURFACE, BORDER_DEFAULT, HEADER_HEIGHT, RADIUS_4,
    RADIUS_6, RADIUS_10, RADIUS_24, SPACE_4, SPACE_8, SPACE_12, SPACE_16, SPACE_24, SPACE_40,
    SPACE_44, TEXT_INPUT, TEXT_PRIMARY, TEXT_SECONDARY,
};

fn parse_color(hex: &str) -> Color {
    let hex = hex.strip_prefix('#').unwrap_or(hex);
    if hex.len() >= 6 {
        let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0xFF);
        let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0xFF);
        let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0xFF);
        Color::from_rgb8(r, g, b)
    } else {
        Color::WHITE
    }
}

fn parse_color_or(hex: &str, fallback: Color) -> Color {
    let hex = hex.strip_prefix('#').unwrap_or(hex);
    if hex.len() >= 6 {
        let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0xFF);
        let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0xFF);
        let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0xFF);
        Color::from_rgb8(r, g, b)
    } else {
        fallback
    }
}

// =============================================================================
// DIMENSIONS (exact from Figma 406:5190)
// =============================================================================

pub const PANEL_WIDTH: f32 = 1543.0;
pub const PANEL_HEIGHT: f32 = 929.0;
pub const SIDEBAR_WIDTH: f32 = 326.0;
pub const CONTENT_HEIGHT: f32 = 831.0;
pub const MAIN_CONTENT_WIDTH: f32 = 738.0;
pub const RIGHT_PANEL_WIDTH: f32 = 443.0;
pub const TERMINAL_WIDTH: f32 = 419.0;
pub const TERMINAL_HEIGHT: f32 = 186.0;
pub const FOOTER_HEIGHT: f32 = 42.0;

// =============================================================================
// COLORS (from Figma design)
// =============================================================================

pub fn accent_lime() -> Color {
    Color::from_rgba8(0xB2, 0xFF, 0x22, 1.0)
}

pub fn status_purple() -> Color {
    Color::from_rgba8(0x94, 0x91, 0xFF, 1.0)
}

pub fn branch_bg() -> Color {
    Color::from_rgba8(0x8C, 0x5E, 0x2A, 1.0)
}

pub fn branch_text() -> Color {
    Color::from_rgba8(0xD1, 0x8A, 0x39, 1.0)
}

pub fn code_bg() -> Color {
    Color::from_rgba8(0x2E, 0x2E, 0x31, 1.0)
}

pub fn code_highlight() -> Color {
    Color::from_rgba8(0x14, 0x14, 0x15, 1.0)
}

pub fn success_green() -> Color {
    Color::from_rgba8(0x22, 0xC5, 0x5E, 1.0)
}

// =============================================================================
// ANIMATION CONSTANTS
// =============================================================================

pub const HOVER_DURATION_MS: u64 = 50;
pub const BUTTON_DURATION_MS: u64 = 100;

// =============================================================================
// MESSAGES
// =============================================================================

#[derive(Debug, Clone)]
pub enum VibeVariantMessage {
    SelectWorkspace(usize),
    ToggleSidebar,
    ToggleTerminal,
    ToggleAgentExecution,
    NewWorkspace,
    HoverChanged(HoverTarget, bool),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HoverTarget {
    HeaderToggle,
    SidebarItem(usize),
    TerminalPanel,
    NewWorkspace,
    ActionButton,
    HelpLink,
}

// =============================================================================
// STATE
// =============================================================================

#[derive(Debug, Clone)]
pub struct WorkspaceItem {
    pub title: String,
    pub count: u32,
    pub is_selected: bool,
    pub is_hovered: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentStatus {
    Idle,
    InProgress,
    Completed,
    Error,
}

impl AgentStatus {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Idle => "Ready",
            Self::InProgress => "In Progress",
            Self::Completed => "Completed",
            Self::Error => "Error",
        }
    }

    pub fn color(&self) -> Color {
        match self {
            Self::Idle => parse_color(TEXT_SECONDARY),
            Self::InProgress => status_purple(),
            Self::Completed => success_green(),
            Self::Error => Color::from_rgba8(0xEF, 0x44, 0x44, 1.0),
        }
    }
}

#[derive(Debug, Clone)]
pub struct TerminalLine {
    pub text: String,
    pub is_command: bool,
    pub is_success: bool,
}

#[derive(Debug, Clone)]
pub struct CodeBlock {
    pub language: String,
    pub code: String,
}

#[derive(Debug, Clone)]
pub struct ExplanationSection {
    pub title: String,
    pub highlights: Vec<TextHighlight>,
}

#[derive(Debug, Clone)]
pub struct TextHighlight {
    pub text: String,
    pub is_code: bool,
}

#[derive(Debug)]
pub struct VibeScreenVariant {
    workspaces: Vec<WorkspaceItem>,
    selected_workspace: Option<usize>,
    agent_status: AgentStatus,
    agent_name: String,
    branch: String,
    prompt: String,
    response: String,
    code_block: CodeBlock,
    explanations: Vec<ExplanationSection>,
    validations: Vec<String>,
    terminal_lines: Vec<TerminalLine>,
    terminal_placeholder: String,
    sidebar_visible: bool,
    terminal_visible: bool,
    hover_states: std::collections::HashMap<HoverTarget, bool>,
    hover_animations: std::collections::HashMap<HoverTarget, Instant>,
}

impl Default for VibeScreenVariant {
    fn default() -> Self {
        Self::new()
    }
}

impl VibeScreenVariant {
    pub fn new() -> Self {
        Self {
            workspaces: vec![
                WorkspaceItem {
                    title: "feat: implement navbar".to_string(),
                    count: 5,
                    is_selected: true,
                    is_hovered: false,
                },
                WorkspaceItem {
                    title: "fix: tab styling".to_string(),
                    count: 2,
                    is_selected: false,
                    is_hovered: false,
                },
            ],
            selected_workspace: Some(0),
            agent_status: AgentStatus::InProgress,
            agent_name: "Main agent".to_string(),
            branch: "master".to_string(),
            prompt: "The modal closes immediately after opening when clicking the backdrop. It seems like the click event is bubbling from inside the modal content. Please fix the issue without breaking keyboard accessibility.".to_string(),
            response: "The issue occurs because the click event on the modal content is bubbling up to the backdrop container, which triggers the close handler. The solution is to stop event propagation inside the modal content wrapper.".to_string(),
            code_block: CodeBlock {
                language: "tsx".to_string(),
                code: r#"<div className="modal-backdrop" onClick={handleClose}>
  <div className="modal-content"
    role="dialog"
    aria-modal="true"
    onClick={(e) => e.stopPropagation()}
  >
    {children}
  </div>
</div>"#.to_string(),
            },
            explanations: vec![
                ExplanationSection {
                    title: "What I changed in".to_string(),
                    highlights: vec![TextHighlight { text: "ModalBackdrop.tsx".to_string(), is_code: true }],
                },
            ],
            validations: vec![
                "Clicking inside modal content does not close it.".to_string(),
                "Clicking outside closes the modal.".to_string(),
                "Keyboard accessibility remains intact.".to_string(),
                "No change to Escape key handling.".to_string(),
            ],
            terminal_lines: vec![
                TerminalLine { text: "cortex-app git:(master)".to_string(), is_command: false, is_success: false },
                TerminalLine { text: "$ npm run dev".to_string(), is_command: true, is_success: false },
                TerminalLine { text: "ready in 245ms".to_string(), is_command: false, is_success: true },
            ],
            terminal_placeholder: "$ enter command...".to_string(),
            sidebar_visible: true,
            terminal_visible: true,
            hover_states: std::collections::HashMap::new(),
            hover_animations: std::collections::HashMap::new(),
        }
    }

    pub const fn width() -> f32 {
        PANEL_WIDTH
    }

    pub const fn height() -> f32 {
        PANEL_HEIGHT
    }

    fn set_hover(&mut self, target: HoverTarget, is_hovered: bool) {
        self.hover_states.insert(target, is_hovered);
        if is_hovered {
            self.hover_animations.insert(target, Instant::now());
        } else {
            self.hover_animations.remove(&target);
        }
    }

    fn hover_progress(&self, target: HoverTarget) -> f32 {
        if let Some(start) = self.hover_animations.get(&target) {
            let elapsed = start.elapsed().as_millis() as f32;
            let duration = HOVER_DURATION_MS as f32;
            (elapsed / duration).min(1.0)
        } else {
            0.0
        }
    }

    pub fn update(&mut self, message: VibeVariantMessage) {
        match message {
            VibeVariantMessage::SelectWorkspace(idx) => {
                if idx < self.workspaces.len() {
                    for (i, ws) in self.workspaces.iter_mut().enumerate() {
                        ws.is_selected = i == idx;
                    }
                    self.selected_workspace = Some(idx);
                }
            }
            VibeVariantMessage::ToggleSidebar => {
                self.sidebar_visible = !self.sidebar_visible;
            }
            VibeVariantMessage::ToggleTerminal => {
                self.terminal_visible = !self.terminal_visible;
            }
            VibeVariantMessage::ToggleAgentExecution => {
                self.agent_status = match self.agent_status {
                    AgentStatus::InProgress => AgentStatus::Idle,
                    _ => AgentStatus::InProgress,
                };
            }
            VibeVariantMessage::NewWorkspace => {}
            VibeVariantMessage::HoverChanged(target, is_hovered) => {
                self.set_hover(target, is_hovered);
            }
        }
    }

    pub fn view(&self) -> Element<'_, VibeVariantMessage> {
        let header = self.view_header();
        let content = self.view_content();
        let footer = self.view_footer();

        let body = column![header, content, footer]
            .spacing(0)
            .width(Length::Fill)
            .height(Length::Fill);

        container(body)
            .width(Length::Fixed(PANEL_WIDTH))
            .height(Length::Fixed(PANEL_HEIGHT))
            .style(|_theme| container::Style {
                background: Some(iced::Background::Color(parse_color(BG_PRIMARY))),
                border: Border {
                    radius: RADIUS_24.into(),
                    width: 1.0,
                    color: parse_color_or(BORDER_DEFAULT, Color::from_rgba8(0x2E, 0x2F, 0x31, 1.0)),
                },
                shadow: Shadow {
                    color: Color::from_rgba8(0x26, 0x24, 0x25, 0.38),
                    offset: iced::Vector::new(0.0, 4.0),
                    blur_radius: 26.0,
                },
                snap: true,
                ..Default::default()
            })
            .into()
    }

    fn view_header(&self) -> Element<'_, VibeVariantMessage> {
        let text_primary = parse_color(TEXT_PRIMARY);
        let logo = container(text("C").size(20).color(text_primary))
            .width(Length::Fixed(40.0))
            .height(Length::Fixed(40.0))
            .align_x(alignment::Horizontal::Center)
            .align_y(alignment::Vertical::Center);

        let toggle_active = self.agent_status == AgentStatus::InProgress;
        let vibe_btn = self.view_toggle_segment("Vibe", true, toggle_active);
        let ide_btn = self.view_toggle_segment("IDE", false, !toggle_active);

        let toggle = row![vibe_btn, ide_btn]
            .spacing(0)
            .width(Length::Fixed(92.0))
            .height(Length::Fixed(32.0));

        let left_section = row![logo, toggle]
            .spacing(SPACE_8 as f32)
            .align_y(iced::Alignment::Center);

        let right_section = row![].spacing(0).width(Length::Shrink);

        row![left_section, right_section]
            .spacing(SPACE_44 as f32)
            .align_y(iced::Alignment::Center)
            .padding([0.0, SPACE_8])
            .height(Length::Fixed(HEADER_HEIGHT as f32))
            .width(Length::Fill)
            .into()
    }

    fn view_toggle_segment(
        &self,
        label: &'static str,
        is_left: bool,
        is_active: bool,
    ) -> Element<'_, VibeVariantMessage> {
        let text_primary = parse_color(TEXT_PRIMARY);
        let text_secondary =
            parse_color_or(TEXT_SECONDARY, Color::from_rgba8(0x8C, 0x8D, 0x8F, 1.0));
        let text_widget = text(label).size(13.0).color(if is_active {
            text_primary
        } else {
            text_secondary
        });

        container(text_widget)
            .width(Length::Fixed(42.0))
            .height(Length::Fixed(28.0))
            .style(move |_theme| container::Style {
                background: if is_active {
                    Some(iced::Background::Color(parse_color(ACCENT_BLUE)))
                } else {
                    None
                },
                border: Border {
                    radius: if is_left {
                        RADIUS_10.into()
                    } else {
                        RADIUS_10.into()
                    },
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                snap: true,
                ..Default::default()
            })
            .align_x(alignment::Horizontal::Center)
            .align_y(alignment::Vertical::Center)
            .into()
    }

    fn view_content(&self) -> Element<'_, VibeVariantMessage> {
        let sidebar = if self.sidebar_visible {
            self.view_sidebar()
        } else {
            container(Space::new().height(Length::Fill))
                .width(Length::Fixed(0.0))
                .into()
        };

        let main_area = self.view_main_area();

        row![sidebar, main_area]
            .spacing(0)
            .width(Length::Fill)
            .height(Length::Fixed(CONTENT_HEIGHT))
            .into()
    }

    fn view_sidebar(&self) -> Element<'_, VibeVariantMessage> {
        let text_primary = parse_color(TEXT_PRIMARY);
        let text_secondary = parse_color(TEXT_SECONDARY);
        let project_header = row![text("cortex-app").size(16.0).color(text_primary),]
            .spacing(SPACE_4 as f32)
            .padding([SPACE_12, SPACE_12]);

        let agent_info = row![
            text(&self.agent_name).size(14.0).color(text_primary),
            container(text(&self.branch).size(12.0).color(branch_text()))
                .padding([2.0, 8.0])
                .style(|_theme| container::Style {
                    background: Some(iced::Background::Color(branch_bg())),
                    border: Border {
                        radius: RADIUS_4.into(),
                        width: 0.0,
                        color: Color::TRANSPARENT,
                    },
                    snap: true,
                    ..Default::default()
                })
        ]
        .spacing(SPACE_8 as f32)
        .padding([SPACE_8, SPACE_12]);

        let workspace_items: Vec<Element<'_, VibeVariantMessage>> = self
            .workspaces
            .iter()
            .enumerate()
            .map(|(idx, ws)| self.view_workspace_item(idx, ws))
            .collect();

        let workspace_list = column(workspace_items).spacing(SPACE_4 as f32);

        let new_workspace_btn = row![
            text("+").size(16.0).color(text_secondary),
            text("New workspace").size(14.0).color(text_secondary),
        ]
        .spacing(SPACE_8 as f32)
        .padding([SPACE_12, SPACE_12]);

        let content = column![
            project_header,
            agent_info,
            workspace_list,
            container(new_workspace_btn).padding(SPACE_8),
        ]
        .spacing(SPACE_12 as f32);

        container(content)
            .width(Length::Fixed(SIDEBAR_WIDTH))
            .height(Length::Fill)
            .style(|_theme| container::Style {
                background: Some(iced::Background::Color(parse_color(BG_PRIMARY))),
                border: Border {
                    radius: 0.0.into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                snap: true,
                ..Default::default()
            })
            .into()
    }

    fn view_workspace_item<'a>(
        &self,
        idx: usize,
        workspace: &'a WorkspaceItem,
    ) -> Element<'a, VibeVariantMessage> {
        let text_primary = parse_color(TEXT_PRIMARY);
        let text_secondary = parse_color(TEXT_SECONDARY);
        let title = text(&workspace.title)
            .size(14.0)
            .color(if workspace.is_selected {
                text_primary
            } else {
                text_secondary
            });

        let count_badge = container(
            text(workspace.count.to_string())
                .size(12.0)
                .color(text_primary),
        )
        .padding([2.0, 6.0])
        .style(|_theme| container::Style {
            background: Some(iced::Background::Color(parse_color_or(
                BG_ELEVATED,
                Color::from_rgba8(0x25, 0x26, 0x28, 1.0),
            ))),
            border: Border {
                radius: RADIUS_4.into(),
                width: 0.0,
                color: Color::TRANSPARENT,
            },
            snap: true,
            ..Default::default()
        });

        let row_content = row![title, count_badge]
            .spacing(SPACE_8 as f32)
            .align_y(iced::Alignment::Center)
            .padding([SPACE_8, SPACE_12]);

        let hover_progress = self.hover_progress(HoverTarget::SidebarItem(idx));

        mouse_area(
            container(row_content)
                .width(Length::Fill)
                .style(move |_theme| container::Style {
                    background: if workspace.is_selected {
                        Some(iced::Background::Color(parse_color_or(
                            BG_ELEVATED,
                            Color::from_rgba8(0x25, 0x26, 0x28, 1.0),
                        )))
                    } else if hover_progress > 0.0 {
                        Some(iced::Background::Color(Color::from_rgba8(
                            0x25,
                            0x26,
                            0x28,
                            hover_progress * 0.5,
                        )))
                    } else {
                        None
                    },
                    border: Border {
                        radius: RADIUS_6.into(),
                        width: 0.0,
                        color: Color::TRANSPARENT,
                    },
                    snap: true,
                    ..Default::default()
                }),
        )
        .on_enter(VibeVariantMessage::HoverChanged(
            HoverTarget::SidebarItem(idx),
            true,
        ))
        .on_exit(VibeVariantMessage::HoverChanged(
            HoverTarget::SidebarItem(idx),
            false,
        ))
        .into()
    }

    fn view_main_area(&self) -> Element<'_, VibeVariantMessage> {
        let center_content = self.view_center_content();
        let right_panel = self.view_right_panel();

        row![center_content, right_panel]
            .spacing(0)
            .width(Length::Fill)
            .into()
    }

    fn view_center_content(&self) -> Element<'_, VibeVariantMessage> {
        let text_primary = parse_color(TEXT_PRIMARY);
        let text_secondary = parse_color(TEXT_SECONDARY);
        let text_input = parse_color(TEXT_INPUT);

        let status_badge = container(
            text(self.agent_status.label())
                .size(12.0)
                .color(self.agent_status.color()),
        )
        .padding([4.0, 12.0])
        .style(|_theme| container::Style {
            background: Some(iced::Background::Color(Color::from_rgba8(
                0x25, 0x25, 0x28, 1.0,
            ))),
            border: Border {
                radius: RADIUS_6.into(),
                width: 0.0,
                color: Color::TRANSPARENT,
            },
            snap: true,
            ..Default::default()
        });

        let status_bar = row![
            container(Space::new().width(Length::Fixed(387.0))).height(Length::Fixed(48.0)),
            status_badge,
        ]
        .spacing(8.0)
        .padding(SPACE_12);

        let prompt_box = container(text(&self.prompt).size(14.0).color(text_input))
            .padding(SPACE_12)
            .width(Length::Fixed(482.0))
            .style(|_theme| container::Style {
                background: Some(iced::Background::Color(code_highlight())),
                border: Border {
                    radius: RADIUS_10.into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                snap: true,
                ..Default::default()
            });

        let response_text = text(&self.response).size(14.0).color(text_primary);

        let code_block = container(text(&self.code_block.code).size(12.0).color(text_input))
            .padding(SPACE_12)
            .width(Length::Fill)
            .style(|_theme| container::Style {
                background: Some(iced::Background::Color(code_bg())),
                border: Border {
                    radius: RADIUS_6.into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                snap: true,
                ..Default::default()
            });

        let validation_items: Vec<Element<'_, VibeVariantMessage>> = self
            .validations
            .iter()
            .map(|v| {
                row![
                    text("✓").size(14.0).color(success_green()),
                    text(v).size(14.0).color(text_primary),
                ]
                .spacing(SPACE_8 as f32)
                .into()
            })
            .collect();

        let validations = column(validation_items).spacing(SPACE_4 as f32);

        let content = column![
            status_bar,
            prompt_box,
            container(Space::new().height(Length::Fixed(8.0))),
            container(code_block).padding(SPACE_8),
            container(response_text).padding([SPACE_16, 0.0]),
            text("Validation").size(12.0).color(text_secondary),
            validations,
        ]
        .spacing(SPACE_12 as f32)
        .padding(SPACE_12);

        scrollable(content)
            .width(Length::Fixed(MAIN_CONTENT_WIDTH))
            .height(Length::Fill)
            .into()
    }

    fn view_right_panel(&self) -> Element<'_, VibeVariantMessage> {
        let terminal = if self.terminal_visible {
            self.view_terminal()
        } else {
            container(Space::new().height(Length::Fixed(0.0)))
                .width(Length::Fill)
                .into()
        };

        let content = column![
            container(Space::new().height(Length::Fixed(139.0)))
                .width(Length::Fixed(3.0))
                .style(|_theme| container::Style {
                    background: Some(iced::Background::Color(accent_lime())),
                    snap: true,
                    ..Default::default()
                }),
            terminal,
        ]
        .spacing(SPACE_12 as f32);

        container(content)
            .width(Length::Fixed(RIGHT_PANEL_WIDTH))
            .height(Length::Fill)
            .style(|_theme| container::Style {
                background: Some(iced::Background::Color(parse_color_or(
                    BG_SURFACE,
                    Color::from_rgba8(0x1C, 0x1C, 0x1D, 1.0),
                ))),
                snap: true,
                ..Default::default()
            })
            .into()
    }

    fn view_terminal(&self) -> Element<'_, VibeVariantMessage> {
        let text_primary = parse_color(TEXT_PRIMARY);
        let text_secondary = parse_color(TEXT_SECONDARY);
        let text_input = parse_color(TEXT_INPUT);

        let lines: Vec<Element<'_, VibeVariantMessage>> = self
            .terminal_lines
            .iter()
            .map(|line| {
                text(&line.text)
                    .size(13.0)
                    .color(if line.is_success {
                        success_green()
                    } else if line.is_command {
                        text_input
                    } else {
                        text_secondary
                    })
                    .into()
            })
            .collect();

        let output = column(lines).spacing(0);

        let input_placeholder = text(&self.terminal_placeholder)
            .size(13.0)
            .color(text_secondary);

        let terminal_content = column![
            row![
                text("Terminal").size(14.0).color(text_primary),
                container(Space::new().width(Length::Fill)),
            ]
            .spacing(8.0)
            .padding([SPACE_12, SPACE_12]),
            container(output).padding([0.0, SPACE_12]),
            container(input_placeholder).padding([SPACE_12, SPACE_12]),
        ]
        .spacing(0);

        container(terminal_content)
            .width(Length::Fixed(TERMINAL_WIDTH))
            .height(Length::Fixed(TERMINAL_HEIGHT))
            .style(|_theme| container::Style {
                background: Some(iced::Background::Color(code_bg())),
                border: Border {
                    radius: RADIUS_6.into(),
                    width: 1.0,
                    color: parse_color_or(BORDER_DEFAULT, code_bg()),
                },
                snap: true,
                ..Default::default()
            })
            .into()
    }

    fn view_footer(&self) -> Element<'_, VibeVariantMessage> {
        let text_secondary = parse_color(TEXT_SECONDARY);
        let left_section = row![text("Actions").size(12.0).color(text_secondary),]
            .spacing(SPACE_8 as f32)
            .padding([0.0, SPACE_24]);

        let right_section = row![
            text("Code Navigation Help")
                .size(12.0)
                .color(text_secondary),
        ]
        .padding([0.0, SPACE_24]);

        row![left_section, right_section]
            .spacing(SPACE_40 as f32)
            .align_y(iced::Alignment::Center)
            .width(Length::Fill)
            .height(Length::Fixed(FOOTER_HEIGHT))
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_width_matches_figma() {
        assert_eq!(PANEL_WIDTH, 1543.0);
    }

    #[test]
    fn panel_height_matches_figma() {
        assert_eq!(PANEL_HEIGHT, 929.0);
    }

    #[test]
    fn sidebar_width_matches_figma() {
        assert_eq!(SIDEBAR_WIDTH, 326.0);
    }

    #[test]
    fn content_height_matches_figma() {
        assert_eq!(CONTENT_HEIGHT, 831.0);
    }

    #[test]
    fn terminal_dimensions_match_figma() {
        assert_eq!(TERMINAL_WIDTH, 419.0);
        assert_eq!(TERMINAL_HEIGHT, 186.0);
    }

    #[test]
    fn vibe_variant_new_creates_workspaces() {
        let variant = VibeScreenVariant::new();
        assert!(!variant.workspaces.is_empty());
        assert_eq!(variant.agent_status, AgentStatus::InProgress);
    }

    #[test]
    fn vibe_variant_width_height_constants() {
        assert_eq!(VibeScreenVariant::width(), 1543.0);
        assert_eq!(VibeScreenVariant::height(), 929.0);
    }

    #[test]
    fn agent_status_label() {
        assert_eq!(AgentStatus::InProgress.label(), "In Progress");
        assert_eq!(AgentStatus::Idle.label(), "Ready");
        assert_eq!(AgentStatus::Completed.label(), "Completed");
        assert_eq!(AgentStatus::Error.label(), "Error");
    }

    #[test]
    fn vibe_variant_view_produces_element() {
        let variant = VibeScreenVariant::new();
        let _view: Element<'_, VibeVariantMessage> = variant.view();
    }

    #[test]
    fn vibe_variant_update_select_workspace() {
        let mut variant = VibeScreenVariant::new();
        variant.update(VibeVariantMessage::SelectWorkspace(1));
        assert!(variant.workspaces[1].is_selected);
        assert!(!variant.workspaces[0].is_selected);
    }

    #[test]
    fn vibe_variant_update_toggle_sidebar() {
        let mut variant = VibeScreenVariant::new();
        let initial = variant.sidebar_visible;
        variant.update(VibeVariantMessage::ToggleSidebar);
        assert_eq!(variant.sidebar_visible, !initial);
    }

    #[test]
    fn vibe_variant_update_toggle_terminal() {
        let mut variant = VibeScreenVariant::new();
        let initial = variant.terminal_visible;
        variant.update(VibeVariantMessage::ToggleTerminal);
        assert_eq!(variant.terminal_visible, !initial);
    }

    #[test]
    fn hover_animation_durations() {
        assert_eq!(HOVER_DURATION_MS, 50);
        assert_eq!(BUTTON_DURATION_MS, 100);
    }

    #[test]
    fn footer_height_matches_figma() {
        assert_eq!(FOOTER_HEIGHT, 42.0);
    }

    #[test]
    fn right_panel_width_matches_figma() {
        assert_eq!(RIGHT_PANEL_WIDTH, 443.0);
    }

    #[test]
    fn main_content_width_matches_figma() {
        assert_eq!(MAIN_CONTENT_WIDTH, 738.0);
    }
}
