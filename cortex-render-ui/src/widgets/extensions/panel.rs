//! Extensions Panel - Marketplace and extension management
//!
//! Design specifications from Figma:
//! - Extension card background: #1C1C1D (BG_SURFACE)
//! - Extension card border radius: 12px (RADIUS_12)
//! - Install button: ACCENT_BLUE (#2A7CE6)
//! - Search bar with filter controls

use crate::theme::tokens::{
    parse_color_or, ACCENT_BLUE, BG_PRIMARY, BG_SURFACE, BORDER_DEFAULT, FONT_SIZE_BODY, RADIUS_12,
    RADIUS_8, SPACE_12, SPACE_16, SPACE_4, SPACE_8, TEXT_PRIMARY, TEXT_SECONDARY,
};
use iced::widget::{button, column, container, row, scrollable, text, text_input};
use iced::{Alignment, Background, Border, Color, Element, Length, Theme};

// =============================================================================
// EXTENSION STATUS
// =============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtensionStatus {
    NotInstalled,
    Installed,
    UpdateAvailable,
    Disabled,
}

impl ExtensionStatus {
    pub fn button_label(&self) -> &'static str {
        match self {
            ExtensionStatus::NotInstalled => "Install",
            ExtensionStatus::Installed => "Disable",
            ExtensionStatus::UpdateAvailable => "Update",
            ExtensionStatus::Disabled => "Enable",
        }
    }

    pub fn is_installed(&self) -> bool {
        matches!(
            self,
            ExtensionStatus::Installed | ExtensionStatus::UpdateAvailable
        )
    }
}

// =============================================================================
// EXTENSION INFO
// =============================================================================

#[derive(Debug, Clone)]
pub struct ExtensionInfo {
    pub id: String,
    pub name: String,
    pub publisher: String,
    pub version: String,
    pub description: String,
    pub downloads: u64,
    pub rating: f32,
    pub status: ExtensionStatus,
    pub icon: Option<String>,
}

impl ExtensionInfo {
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        publisher: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            publisher: publisher.into(),
            version: "1.0.0".to_string(),
            description: String::new(),
            downloads: 0,
            rating: 0.0,
            status: ExtensionStatus::NotInstalled,
            icon: None,
        }
    }

    pub fn with_description(mut self, desc: impl Into<String>) -> Self {
        self.description = desc.into();
        self
    }

    pub fn with_downloads(mut self, count: u64) -> Self {
        self.downloads = count;
        self
    }

    pub fn with_rating(mut self, rating: f32) -> Self {
        self.rating = rating.clamp(0.0, 5.0);
        self
    }

    pub fn with_status(mut self, status: ExtensionStatus) -> Self {
        self.status = status;
        self
    }

    pub fn with_icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn display_downloads(&self) -> String {
        if self.downloads >= 1_000_000 {
            format!("{:.1}M", self.downloads as f64 / 1_000_000.0)
        } else if self.downloads >= 1_000 {
            format!("{:.1}K", self.downloads as f64 / 1_000.0)
        } else {
            self.downloads.to_string()
        }
    }

    pub fn match_query(&self, query: &str) -> bool {
        let query_lower = query.to_lowercase();
        self.name.to_lowercase().contains(&query_lower)
            || self.publisher.to_lowercase().contains(&query_lower)
            || self.description.to_lowercase().contains(&query_lower)
    }
}

// =============================================================================
// EXTENSION CARD
// =============================================================================

pub struct ExtensionCard {
    extension: ExtensionInfo,
}

impl ExtensionCard {
    pub fn new(extension: ExtensionInfo) -> Self {
        Self { extension }
    }

    pub fn extension(&self) -> &ExtensionInfo {
        &self.extension
    }

    pub fn view(&self) -> Element<'_, ExtensionsPanelMessage> {
        let name = text(&self.extension.name).size(FONT_SIZE_BODY);
        let publisher =
            text(&self.extension.publisher)
                .size(11)
                .color(crate::theme::tokens::parse_color_or(
                    TEXT_SECONDARY,
                    Color::from_rgb8(0x8C, 0x8D, 0x8F),
                ));

        let action_btn = button(text(self.extension.status.button_label()).size(12))
            .on_press(ExtensionsPanelMessage::ToggleExtension(
                self.extension.id.clone(),
            ))
            .padding([SPACE_8, SPACE_12])
            .style(|_theme: &Theme, status: button::Status| {
                let accent = crate::theme::tokens::parse_color_or(
                    ACCENT_BLUE,
                    Color::from_rgb8(0x26, 0x6F, 0xCF),
                );
                let text_color = crate::theme::tokens::parse_color_or(TEXT_PRIMARY, Color::WHITE);

                let bg = match status {
                    button::Status::Hovered => {
                        Color::from_rgb(accent.r * 0.92, accent.g * 0.92, accent.b * 0.92)
                    }
                    button::Status::Pressed => {
                        Color::from_rgb(accent.r * 0.85, accent.g * 0.85, accent.b * 0.85)
                    }
                    _ => accent,
                };

                button::Style {
                    background: Some(Background::Color(bg)),
                    text_color,
                    border: Border {
                        radius: RADIUS_8.into(),
                        width: 0.0,
                        color: Color::TRANSPARENT,
                    },
                    ..Default::default()
                }
            });

        let header = row![name, publisher]
            .spacing(SPACE_8)
            .align_y(Alignment::Center);

        let stats_row = row![
            text(self.extension.display_downloads())
                .size(11)
                .color(parse_color_or(
                    TEXT_SECONDARY,
                    Color::from_rgb8(0x8C, 0x8D, 0x8F)
                )),
            text("★".repeat(self.extension.rating as usize))
                .size(11)
                .color(Color::from_rgb8(0xFB, 0xBF, 0x24)),
        ]
        .spacing(SPACE_8);

        let content = column![header, stats_row].spacing(SPACE_4);

        row![container(content).width(Length::Fill), action_btn]
            .spacing(SPACE_12)
            .align_y(Alignment::Center)
            .padding(SPACE_12)
            .into()
    }
}

// =============================================================================
// MARKETPLACE STATE
// =============================================================================

#[derive(Debug, Clone, Default)]
pub struct MarketplaceState {
    pub extensions: Vec<ExtensionInfo>,
    pub search_query: String,
    pub installed_only: bool,
}

impl MarketplaceState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, ext: ExtensionInfo) {
        self.extensions.push(ext);
    }

    pub fn install(&mut self, id: &str) {
        if let Some(ext) = self.extensions.iter_mut().find(|e| e.id == id) {
            ext.status = ExtensionStatus::Installed;
        }
    }

    pub fn uninstall(&mut self, id: &str) {
        if let Some(ext) = self.extensions.iter_mut().find(|e| e.id == id) {
            ext.status = ExtensionStatus::NotInstalled;
        }
    }

    pub fn toggle(&mut self, id: &str) {
        if let Some(ext) = self.extensions.iter_mut().find(|e| e.id == id) {
            ext.status = match ext.status {
                ExtensionStatus::NotInstalled => ExtensionStatus::Installed,
                ExtensionStatus::Installed => ExtensionStatus::Disabled,
                ExtensionStatus::UpdateAvailable => ExtensionStatus::Installed,
                ExtensionStatus::Disabled => ExtensionStatus::Installed,
            };
        }
    }

    pub fn filtered_extensions(&self) -> Vec<&ExtensionInfo> {
        self.extensions
            .iter()
            .filter(|e| {
                let matches_search =
                    self.search_query.is_empty() || e.match_query(&self.search_query);
                let matches_installed = !self.installed_only || e.status.is_installed();
                matches_search && matches_installed
            })
            .collect()
    }

    pub fn installed_count(&self) -> usize {
        self.extensions
            .iter()
            .filter(|e| e.status.is_installed())
            .count()
    }
}

// =============================================================================
// EXTENSIONS PANEL MESSAGE
// =============================================================================

#[derive(Debug, Clone)]
pub enum ExtensionsPanelMessage {
    Search(String),
    ToggleExtension(String),
    ToggleInstalledOnly,
    Refresh,
}

// =============================================================================
// EXTENSIONS PANEL
// =============================================================================

pub struct ExtensionsPanel {
    state: MarketplaceState,
}

impl ExtensionsPanel {
    pub fn new() -> Self {
        Self {
            state: MarketplaceState::new(),
        }
    }

    pub fn with_state(mut self, state: MarketplaceState) -> Self {
        self.state = state;
        self
    }

    pub fn state(&self) -> &MarketplaceState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut MarketplaceState {
        &mut self.state
    }

    pub fn update(&mut self, message: ExtensionsPanelMessage) {
        match message {
            ExtensionsPanelMessage::Search(query) => {
                self.state.search_query = query;
            }
            ExtensionsPanelMessage::ToggleExtension(id) => {
                self.state.toggle(&id);
            }
            ExtensionsPanelMessage::ToggleInstalledOnly => {
                self.state.installed_only = !self.state.installed_only;
            }
            ExtensionsPanelMessage::Refresh => {}
        }
    }

    fn view_search_bar(&self) -> Element<'_, ExtensionsPanelMessage> {
        let search_input = text_input("Search extensions...", &self.state.search_query)
            .on_input(ExtensionsPanelMessage::Search)
            .padding([SPACE_8, SPACE_12])
            .width(Length::Fill);

        let toggle_label = if self.state.installed_only {
            "Show All".to_string()
        } else {
            format!("Installed ({})", self.state.installed_count())
        };

        let installed_toggle = button(text(toggle_label).size(12))
            .on_press(ExtensionsPanelMessage::ToggleInstalledOnly)
            .padding([SPACE_8, SPACE_12])
            .style(|_theme: &Theme, _status: button::Status| button::Style {
                background: Some(Background::Color(crate::theme::tokens::parse_color_or(
                    BG_SURFACE,
                    Color::from_rgb8(0x1C, 0x1C, 0x1D),
                ))),
                text_color: crate::theme::tokens::parse_color_or(TEXT_PRIMARY, Color::WHITE),
                border: Border {
                    radius: RADIUS_8.into(),
                    width: 1.0,
                    color: crate::theme::tokens::parse_color_or(
                        BORDER_DEFAULT,
                        Color::from_rgb8(0x2E, 0x2F, 0x31),
                    ),
                },
                ..Default::default()
            });

        row![search_input, installed_toggle]
            .spacing(SPACE_8)
            .align_y(Alignment::Center)
            .into()
    }

    fn view_extension_card(ext: &ExtensionInfo) -> Element<'_, ExtensionsPanelMessage> {
        let name = text(&ext.name).size(FONT_SIZE_BODY);
        let publisher = text(&ext.publisher)
            .size(11)
            .color(crate::theme::tokens::parse_color_or(
                TEXT_SECONDARY,
                Color::from_rgb8(0x8C, 0x8D, 0x8F),
            ));

        let action_btn = button(text(ext.status.button_label()).size(12))
            .on_press(ExtensionsPanelMessage::ToggleExtension(ext.id.clone()))
            .padding([SPACE_8, SPACE_12])
            .style(|_theme: &Theme, status: button::Status| {
                let accent = crate::theme::tokens::parse_color_or(
                    ACCENT_BLUE,
                    Color::from_rgb8(0x26, 0x6F, 0xCF),
                );
                let text_color = crate::theme::tokens::parse_color_or(TEXT_PRIMARY, Color::WHITE);

                let bg = match status {
                    button::Status::Hovered => {
                        Color::from_rgb(accent.r * 0.92, accent.g * 0.92, accent.b * 0.92)
                    }
                    button::Status::Pressed => {
                        Color::from_rgb(accent.r * 0.85, accent.g * 0.85, accent.b * 0.85)
                    }
                    _ => accent,
                };

                button::Style {
                    background: Some(Background::Color(bg)),
                    text_color,
                    border: Border {
                        radius: RADIUS_8.into(),
                        width: 0.0,
                        color: Color::TRANSPARENT,
                    },
                    ..Default::default()
                }
            });

        let header = row![name, publisher]
            .spacing(SPACE_8)
            .align_y(Alignment::Center);

        let stats_row = row![
            text(ext.display_downloads()).size(11).color(parse_color_or(
                TEXT_SECONDARY,
                Color::from_rgb8(0x8C, 0x8D, 0x8F)
            )),
            text("★".repeat(ext.rating as usize))
                .size(11)
                .color(Color::from_rgb8(0xFB, 0xBF, 0x24)),
        ]
        .spacing(SPACE_8);

        let content = column![header, stats_row].spacing(SPACE_4);

        let card_content = row![container(content).width(Length::Fill), action_btn]
            .spacing(SPACE_12)
            .align_y(Alignment::Center)
            .padding(SPACE_12);

        container(card_content)
            .width(Length::Fill)
            .style(|_theme| container::Style {
                background: Some(Background::Color(crate::theme::tokens::parse_color_or(
                    BG_SURFACE,
                    Color::from_rgb8(0x1C, 0x1C, 0x1D),
                ))),
                border: Border {
                    radius: RADIUS_12.into(),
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

    pub fn view(&self) -> Element<'_, ExtensionsPanelMessage> {
        let search = self.view_search_bar();

        let mut ext_list = column![].spacing(SPACE_8);

        for ext in self.state.filtered_extensions() {
            ext_list = ext_list.push(Self::view_extension_card(ext));
        }

        if self.state.filtered_extensions().is_empty() {
            let empty_text = if self.state.search_query.is_empty() {
                "No extensions found"
            } else {
                "No matching extensions"
            };
            ext_list =
                ext_list.push(
                    container(text(empty_text).size(13).color(
                        crate::theme::tokens::parse_color_or(
                            TEXT_SECONDARY,
                            Color::from_rgb8(0x8C, 0x8D, 0x8F),
                        ),
                    ))
                    .padding(SPACE_16)
                    .width(Length::Fill)
                    .align_x(iced::alignment::Horizontal::Center),
                );
        }

        let content = column![search, scrollable(ext_list)]
            .spacing(SPACE_12)
            .padding(SPACE_8);

        container(content)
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
        self.state = MarketplaceState {
            extensions: vec![
                ExtensionInfo::new("rust-analyzer", "rust-analyzer", "rust-analyzer")
                    .with_description("Rust language support")
                    .with_downloads(2_500_000)
                    .with_rating(5.0)
                    .with_status(ExtensionStatus::Installed)
                    .with_icon("🦀"),
                ExtensionInfo::new("python", "Python", "Microsoft")
                    .with_description("Python language support")
                    .with_downloads(50_000_000)
                    .with_rating(4.5)
                    .with_status(ExtensionStatus::NotInstalled)
                    .with_icon("🐍"),
                ExtensionInfo::new("prettier", "Prettier", "Prettier")
                    .with_description("Code formatter")
                    .with_downloads(25_000_000)
                    .with_rating(4.8)
                    .with_status(ExtensionStatus::UpdateAvailable),
                ExtensionInfo::new("eslint", "ESLint", "Microsoft")
                    .with_description("JavaScript linter")
                    .with_downloads(15_000_000)
                    .with_rating(4.2)
                    .with_status(ExtensionStatus::Disabled),
            ],
            search_query: String::new(),
            installed_only: false,
        };
        self
    }
}

impl Default for ExtensionsPanel {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extension_card_bg_is_surface() {
        assert_eq!(BG_SURFACE, "#1C1C1D");
    }

    #[test]
    fn extension_card_radius_is_12() {
        assert_eq!(RADIUS_12, 12.0);
    }

    #[test]
    fn install_button_uses_accent_blue() {
        assert_eq!(ACCENT_BLUE, "#2A7CE6");
    }

    #[test]
    fn extension_status_button_labels() {
        assert_eq!(ExtensionStatus::NotInstalled.button_label(), "Install");
        assert_eq!(ExtensionStatus::Installed.button_label(), "Disable");
        assert_eq!(ExtensionStatus::UpdateAvailable.button_label(), "Update");
        assert_eq!(ExtensionStatus::Disabled.button_label(), "Enable");
    }

    #[test]
    fn extension_status_is_installed() {
        assert!(ExtensionStatus::Installed.is_installed());
        assert!(ExtensionStatus::UpdateAvailable.is_installed());
        assert!(!ExtensionStatus::NotInstalled.is_installed());
        assert!(!ExtensionStatus::Disabled.is_installed());
    }

    #[test]
    fn extension_info_creation() {
        let ext = ExtensionInfo::new("test.ext", "Test Extension", "TestPublisher");
        assert_eq!(ext.id, "test.ext");
        assert_eq!(ext.name, "Test Extension");
        assert_eq!(ext.publisher, "TestPublisher");
    }

    #[test]
    fn extension_info_with_methods() {
        let ext = ExtensionInfo::new("test", "Test", "Pub")
            .with_description("A test extension")
            .with_downloads(5000)
            .with_rating(4.5)
            .with_status(ExtensionStatus::Installed);

        assert_eq!(ext.description, "A test extension");
        assert_eq!(ext.downloads, 5000);
        assert_eq!(ext.rating, 4.5);
        assert_eq!(ext.status, ExtensionStatus::Installed);
    }

    #[test]
    fn extension_info_display_downloads() {
        let ext = ExtensionInfo::new("test", "Test", "Pub").with_downloads(1_500_000);
        assert_eq!(ext.display_downloads(), "1.5M");

        let ext = ExtensionInfo::new("test", "Test", "Pub").with_downloads(5_500);
        assert_eq!(ext.display_downloads(), "5.5K");

        let ext = ExtensionInfo::new("test", "Test", "Pub").with_downloads(500);
        assert_eq!(ext.display_downloads(), "500");
    }

    #[test]
    fn extension_info_match_query() {
        let ext = ExtensionInfo::new("py", "Python", "Microsoft")
            .with_description("Python language support");

        assert!(ext.match_query("python"));
        assert!(ext.match_query("microsoft"));
        assert!(ext.match_query("language"));
        assert!(!ext.match_query("rust"));
    }

    #[test]
    fn marketplace_state_new() {
        let state = MarketplaceState::new();
        assert!(state.extensions.is_empty());
        assert!(state.search_query.is_empty());
    }

    #[test]
    fn marketplace_add() {
        let mut state = MarketplaceState::new();
        state.add(ExtensionInfo::new("test", "Test", "Pub"));
        assert_eq!(state.extensions.len(), 1);
    }

    #[test]
    fn marketplace_install_uninstall() {
        let mut state = MarketplaceState::new();
        state.add(ExtensionInfo::new("test", "Test", "Pub"));

        state.install("test");
        assert_eq!(state.extensions[0].status, ExtensionStatus::Installed);

        state.uninstall("test");
        assert_eq!(state.extensions[0].status, ExtensionStatus::NotInstalled);
    }

    #[test]
    fn marketplace_filtered() {
        let mut state = MarketplaceState::new();
        state.add(ExtensionInfo::new("py", "Python", "A"));
        state.add(ExtensionInfo::new("rs", "Rust", "B"));

        state.search_query = "Python".to_string();
        let filtered = state.filtered_extensions();
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].id, "py");
    }

    #[test]
    fn marketplace_installed_only() {
        let mut state = MarketplaceState::new();
        state.add(ExtensionInfo::new("py", "Python", "A").with_status(ExtensionStatus::Installed));
        state.add(ExtensionInfo::new("rs", "Rust", "B"));

        state.installed_only = true;
        let filtered = state.filtered_extensions();
        assert_eq!(filtered.len(), 1);
    }

    #[test]
    fn extensions_panel_creation() {
        let panel = ExtensionsPanel::new();
        assert!(panel.state.extensions.is_empty());
    }

    #[test]
    fn extensions_panel_with_mock_data() {
        let panel = ExtensionsPanel::new().with_mock_data();
        assert_eq!(panel.state.extensions.len(), 4);
    }

    #[test]
    fn extensions_panel_view_renders() {
        let panel = ExtensionsPanel::new().with_mock_data();
        let _view: Element<'_, ExtensionsPanelMessage> = panel.view();
    }

    #[test]
    fn extensions_panel_tokens_match_figma() {
        assert_eq!(BG_PRIMARY, "#141415");
        assert_eq!(BG_SURFACE, "#1C1C1D");
        assert_eq!(ACCENT_BLUE, "#2A7CE6");
        assert_eq!(BORDER_DEFAULT, "#2E2F31");
        assert_eq!(TEXT_PRIMARY, "#FCFCFC");
        assert_eq!(TEXT_SECONDARY, "#8C8D8F");
    }
}
