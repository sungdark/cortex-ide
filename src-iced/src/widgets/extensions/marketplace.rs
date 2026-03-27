//! Extension marketplace widget

use crate::theme::{CortexTheme, ThemeColors};
use crate::widgets::shared::{elevated_container_style, surface_container_style};
use iced::widget::{button, column, container, row, scrollable, text, text_input};
use iced::{Element, Length};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ExtensionStatus {
    NotInstalled,
    Installed,
    UpdateAvailable,
    Disabled,
}

impl ExtensionStatus {
    pub fn label(&self) -> &'static str {
        match self {
            ExtensionStatus::NotInstalled => "Install",
            ExtensionStatus::Installed => "Installed",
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

#[derive(Debug, Clone)]
pub struct ExtensionInfo {
    pub id: String,
    pub name: String,
    pub publisher: String,
    pub version: String,
    pub description: String,
    pub icon: Option<String>,
    pub downloads: u64,
    pub rating: f32,
    pub status: ExtensionStatus,
    pub categories: Vec<String>,
    pub tags: Vec<String>,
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
            icon: None,
            downloads: 0,
            rating: 0.0,
            status: ExtensionStatus::NotInstalled,
            categories: Vec::new(),
            tags: Vec::new(),
        }
    }

    pub fn with_description(mut self, desc: impl Into<String>) -> Self {
        self.description = desc.into();
        self
    }

    pub fn with_version(mut self, version: impl Into<String>) -> Self {
        self.version = version.into();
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

    pub fn with_categories(mut self, cats: Vec<String>) -> Self {
        self.categories = cats;
        self
    }

    pub fn match_query(&self, query: &str) -> bool {
        let query_lower = query.to_lowercase();
        self.name.to_lowercase().contains(&query_lower)
            || self.publisher.to_lowercase().contains(&query_lower)
            || self.description.to_lowercase().contains(&query_lower)
            || self
                .categories
                .iter()
                .any(|c| c.to_lowercase().contains(&query_lower))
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

    pub fn stars_display(&self) -> String {
        "★".repeat(self.rating as usize / 1)
    }
}

#[derive(Debug, Clone, Default)]
pub struct MarketplaceState {
    pub extensions: Vec<ExtensionInfo>,
    pub search_query: String,
    pub selected_extension: Option<String>,
    pub category_filter: Option<String>,
    pub installed_only: bool,
    pub loading: bool,
}

impl MarketplaceState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, ext: ExtensionInfo) {
        self.extensions.push(ext);
    }

    pub fn set_search(&mut self, query: String) {
        self.search_query = query;
    }

    pub fn select(&mut self, id: &str) {
        self.selected_extension = Some(id.to_string());
    }

    pub fn set_category_filter(&mut self, category: Option<String>) {
        self.category_filter = category;
    }

    pub fn toggle_installed_only(&mut self) {
        self.installed_only = !self.installed_only;
    }

    pub fn get(&self, id: &str) -> Option<&ExtensionInfo> {
        self.extensions.iter().find(|e| e.id == id)
    }

    pub fn get_mut(&mut self, id: &str) -> Option<&mut ExtensionInfo> {
        self.extensions.iter_mut().find(|e| e.id == id)
    }

    pub fn filtered_extensions(&self) -> Vec<&ExtensionInfo> {
        self.extensions
            .iter()
            .filter(|e| {
                let matches_search =
                    self.search_query.is_empty() || e.match_query(&self.search_query);
                let matches_category = self
                    .category_filter
                    .as_ref()
                    .map_or(true, |cat| e.categories.contains(cat));
                let matches_installed = !self.installed_only || e.status.is_installed();

                matches_search && matches_category && matches_installed
            })
            .collect()
    }

    pub fn install(&mut self, id: &str) {
        if let Some(ext) = self.get_mut(id) {
            ext.status = ExtensionStatus::Installed;
        }
    }

    pub fn uninstall(&mut self, id: &str) {
        if let Some(ext) = self.get_mut(id) {
            ext.status = ExtensionStatus::NotInstalled;
        }
    }

    pub fn disable(&mut self, id: &str) {
        if let Some(ext) = self.get_mut(id) {
            ext.status = ExtensionStatus::Disabled;
        }
    }

    pub fn enable(&mut self, id: &str) {
        if let Some(ext) = self.get_mut(id) {
            ext.status = ExtensionStatus::Installed;
        }
    }

    pub fn update(&mut self, id: &str) {
        if let Some(ext) = self.get_mut(id) {
            ext.status = ExtensionStatus::Installed;
        }
    }

    pub fn categories(&self) -> Vec<&str> {
        let mut cats: Vec<&str> = self
            .extensions
            .iter()
            .flat_map(|e| e.categories.iter().map(String::as_str))
            .collect();
        cats.sort();
        cats.dedup();
        cats
    }

    pub fn installed_count(&self) -> usize {
        self.extensions
            .iter()
            .filter(|e| e.status.is_installed())
            .count()
    }

    pub fn total_count(&self) -> usize {
        self.extensions.len()
    }
}

#[derive(Debug, Clone)]
pub enum MarketplaceMessage {
    Search(String),
    SelectExtension(String),
    Install(String),
    Uninstall(String),
    Enable(String),
    Disable(String),
    Update(String),
    SetCategory(Option<String>),
    ToggleInstalledOnly,
    Refresh,
    OpenExtensionPage(String),
}

pub struct Marketplace {
    state: MarketplaceState,
    theme: CortexTheme,
}

impl Marketplace {
    pub fn new(state: MarketplaceState) -> Self {
        Self {
            state,
            theme: CortexTheme::default(),
        }
    }

    pub fn with_theme(mut self, theme: CortexTheme) -> Self {
        self.theme = theme;
        self
    }

    pub fn state(&self) -> &MarketplaceState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut MarketplaceState {
        &mut self.state
    }

    pub fn update(&mut self, message: MarketplaceMessage) -> Option<String> {
        match message {
            MarketplaceMessage::Search(query) => {
                self.state.set_search(query);
                None
            }
            MarketplaceMessage::SelectExtension(id) => {
                self.state.select(&id);
                Some(id)
            }
            MarketplaceMessage::Install(id) => {
                self.state.install(&id);
                Some(id)
            }
            MarketplaceMessage::Uninstall(id) => {
                self.state.uninstall(&id);
                Some(id)
            }
            MarketplaceMessage::Enable(id) => {
                self.state.enable(&id);
                Some(id)
            }
            MarketplaceMessage::Disable(id) => {
                self.state.disable(&id);
                Some(id)
            }
            MarketplaceMessage::Update(id) => {
                self.state.update(&id);
                Some(id)
            }
            MarketplaceMessage::SetCategory(cat) => {
                self.state.set_category_filter(cat);
                None
            }
            MarketplaceMessage::ToggleInstalledOnly => {
                self.state.toggle_installed_only();
                None
            }
            MarketplaceMessage::Refresh => Some("refresh".to_string()),
            MarketplaceMessage::OpenExtensionPage(id) => Some(format!("open:{}", id)),
        }
    }

    pub fn view(&self) -> Element<'_, MarketplaceMessage> {
        let colors = ThemeColors::from_theme(self.theme);

        let search = text_input("Search extensions...", &self.state.search_query)
            .on_input(MarketplaceMessage::Search)
            .padding(8)
            .width(Length::Fill);

        let categories = self.state.categories();
        let mut cat_row = row![].spacing(4);
        for cat in categories {
            let is_selected = self.state.category_filter.as_deref() == Some(cat);
            cat_row = cat_row.push(
                button(text(cat).size(11))
                    .on_press(MarketplaceMessage::SetCategory(if is_selected {
                        None
                    } else {
                        Some(cat.to_string())
                    }))
                    .padding([4, 8])
                    .style(move |_, _| button::Style {
                        background: Some(iced::Background::Color(if is_selected {
                            colors.accent
                        } else {
                            colors.surface
                        })),
                        ..Default::default()
                    }),
            );
        }

        let installed_toggle = button(
            text(if self.state.installed_only {
                "Show All"
            } else {
                "Installed Only"
            })
            .size(11),
        )
        .on_press(MarketplaceMessage::ToggleInstalledOnly)
        .padding([4, 8]);

        let filter_row = row![cat_row, Space::new().width(Length::Fill), installed_toggle]
            .spacing(8.0)
            .align_y(iced::Alignment::Center);

        let mut ext_list = column![].spacing(4);

        for ext in self.state.filtered_extensions() {
            let is_selected = self.state.selected_extension.as_deref() == Some(&ext.id);

            let action_btn = match ext.status {
                ExtensionStatus::NotInstalled => {
                    button("Install").on_press(MarketplaceMessage::Install(ext.id.clone()))
                }
                ExtensionStatus::Installed => {
                    button("Uninstall").on_press(MarketplaceMessage::Uninstall(ext.id.clone()))
                }
                ExtensionStatus::UpdateAvailable => {
                    button("Update").on_press(MarketplaceMessage::Update(ext.id.clone()))
                }
                ExtensionStatus::Disabled => {
                    button("Enable").on_press(MarketplaceMessage::Enable(ext.id.clone()))
                }
            };

            let ext_row = row![
                text(&ext.name).size(13),
                text(&ext.publisher).size(11).color(colors.text_muted),
                Space::new().width(Length::Fill),
                action_btn.padding([2, 6]),
            ]
            .spacing(8.0)
            .align_y(iced::Alignment::Center);

            ext_list = ext_list.push(container(ext_row).padding(8).width(Length::Fill).style(
                move |_theme| {
                    if is_selected {
                        elevated_container_style(0.0)
                    } else {
                        surface_container_style(0.0)
                    }
                },
            ));
        }

        use iced::widget::Space;

        let content = column![search, filter_row, scrollable(ext_list)]
            .spacing(8)
            .width(Length::Fill);

        container(content)
            .padding(12)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

impl Default for Marketplace {
    fn default() -> Self {
        Self::new(MarketplaceState::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extension_status_label() {
        assert_eq!(ExtensionStatus::NotInstalled.label(), "Install");
        assert_eq!(ExtensionStatus::Installed.label(), "Installed");
        assert_eq!(ExtensionStatus::UpdateAvailable.label(), "Update");
    }

    #[test]
    fn test_extension_status_is_installed() {
        assert!(ExtensionStatus::Installed.is_installed());
        assert!(ExtensionStatus::UpdateAvailable.is_installed());
        assert!(!ExtensionStatus::NotInstalled.is_installed());
    }

    #[test]
    fn test_extension_info_creation() {
        let ext = ExtensionInfo::new("test.ext", "Test Extension", "TestPublisher");
        assert_eq!(ext.id, "test.ext");
        assert_eq!(ext.name, "Test Extension");
    }

    #[test]
    fn test_extension_info_with_methods() {
        let ext = ExtensionInfo::new("test", "Test", "Pub")
            .with_description("A test extension")
            .with_version("2.0.0")
            .with_downloads(5000)
            .with_rating(4.5)
            .with_status(ExtensionStatus::Installed);

        assert_eq!(ext.description, "A test extension");
        assert_eq!(ext.version, "2.0.0");
        assert_eq!(ext.downloads, 5000);
        assert_eq!(ext.rating, 4.5);
        assert_eq!(ext.status, ExtensionStatus::Installed);
    }

    #[test]
    fn test_extension_info_match_query() {
        let ext = ExtensionInfo::new("test", "Python Extension", "Microsoft")
            .with_description("Python language support");

        assert!(ext.match_query("python"));
        assert!(ext.match_query("microsoft"));
        assert!(ext.match_query("language"));
        assert!(!ext.match_query("rust"));
    }

    #[test]
    fn test_extension_info_display_downloads() {
        let ext = ExtensionInfo::new("test", "Test", "Pub").with_downloads(1_500_000);
        assert_eq!(ext.display_downloads(), "1.5M");

        let ext = ExtensionInfo::new("test", "Test", "Pub").with_downloads(5_500);
        assert_eq!(ext.display_downloads(), "5.5K");

        let ext = ExtensionInfo::new("test", "Test", "Pub").with_downloads(500);
        assert_eq!(ext.display_downloads(), "500");
    }

    #[test]
    fn test_marketplace_state_new() {
        let state = MarketplaceState::new();
        assert!(state.extensions.is_empty());
        assert!(state.search_query.is_empty());
    }

    #[test]
    fn test_marketplace_add() {
        let mut state = MarketplaceState::new();
        state.add(ExtensionInfo::new("test", "Test", "Pub"));
        assert_eq!(state.total_count(), 1);
    }

    #[test]
    fn test_marketplace_install_uninstall() {
        let mut state = MarketplaceState::new();
        state.add(ExtensionInfo::new("test", "Test", "Pub"));
        state.install("test");

        let ext = state.get("test").unwrap();
        assert_eq!(ext.status, ExtensionStatus::Installed);

        state.uninstall("test");
        assert_eq!(
            state.get("test").unwrap().status,
            ExtensionStatus::NotInstalled
        );
    }

    #[test]
    fn test_marketplace_filtered() {
        let mut state = MarketplaceState::new();
        state.add(ExtensionInfo::new("py", "Python", "A"));
        state.add(ExtensionInfo::new("rs", "Rust", "B"));

        state.set_search("Python".to_string());
        let filtered = state.filtered_extensions();
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].id, "py");
    }

    #[test]
    fn test_marketplace_installed_only() {
        let mut state = MarketplaceState::new();
        state.add(ExtensionInfo::new("py", "Python", "A").with_status(ExtensionStatus::Installed));
        state.add(ExtensionInfo::new("rs", "Rust", "B"));

        state.toggle_installed_only();
        let filtered = state.filtered_extensions();
        assert_eq!(filtered.len(), 1);
    }

    #[test]
    fn test_marketplace_categories() {
        let mut state = MarketplaceState::new();
        state.add(
            ExtensionInfo::new("py", "Python", "A").with_categories(vec!["Language".to_string()]),
        );
        state.add(
            ExtensionInfo::new("rs", "Rust", "B")
                .with_categories(vec!["Language".to_string(), "Tools".to_string()]),
        );

        let cats = state.categories();
        assert!(cats.contains(&"Language"));
        assert!(cats.contains(&"Tools"));
    }

    #[test]
    fn test_marketplace_installed_count() {
        let mut state = MarketplaceState::new();
        state.add(ExtensionInfo::new("py", "Python", "A").with_status(ExtensionStatus::Installed));
        state.add(ExtensionInfo::new("rs", "Rust", "B"));

        assert_eq!(state.installed_count(), 1);
    }

    #[test]
    fn test_marketplace_update() {
        let mut state = MarketplaceState::new();
        state
            .add(ExtensionInfo::new("test", "Test", "Pub").with_status(ExtensionStatus::Installed));

        if let Some(ext) = state.get_mut("test") {
            ext.status = ExtensionStatus::UpdateAvailable;
        }
        assert_eq!(
            state.get("test").unwrap().status,
            ExtensionStatus::UpdateAvailable
        );

        state.update("test");
        assert_eq!(
            state.get("test").unwrap().status,
            ExtensionStatus::Installed
        );
    }

    #[test]
    fn test_marketplace_update_messages() {
        let mut mp = Marketplace::default();
        mp.state_mut()
            .add(ExtensionInfo::new("test", "Test", "Pub"));

        mp.update(MarketplaceMessage::Install("test".to_string()));
        assert_eq!(
            mp.state().get("test").unwrap().status,
            ExtensionStatus::Installed
        );

        mp.update(MarketplaceMessage::Uninstall("test".to_string()));
        assert_eq!(
            mp.state().get("test").unwrap().status,
            ExtensionStatus::NotInstalled
        );
    }

    #[test]
    fn test_marketplace_view() {
        let mut mp = Marketplace::default();
        mp.state_mut()
            .add(ExtensionInfo::new("test", "Test", "Pub"));
        let _view = mp.view();
    }

    #[test]
    fn test_marketplace_message_variants() {
        let _msg = MarketplaceMessage::Search("test".to_string());
        let _msg = MarketplaceMessage::SelectExtension("test".to_string());
        let _msg = MarketplaceMessage::Install("test".to_string());
        let _msg = MarketplaceMessage::Uninstall("test".to_string());
        let _msg = MarketplaceMessage::Enable("test".to_string());
        let _msg = MarketplaceMessage::Disable("test".to_string());
        let _msg = MarketplaceMessage::Update("test".to_string());
        let _msg = MarketplaceMessage::SetCategory(Some("Test".to_string()));
        let _msg = MarketplaceMessage::ToggleInstalledOnly;
        let _msg = MarketplaceMessage::Refresh;
        let _msg = MarketplaceMessage::OpenExtensionPage("test".to_string());
    }

    #[test]
    fn test_extension_stars_display() {
        let ext = ExtensionInfo::new("test", "Test", "Pub").with_rating(4.0);
        assert_eq!(ext.stars_display(), "★★★★");
    }
}
