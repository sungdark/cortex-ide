use std::sync::Arc;

use iced::widget::{button, column, container, row, text, Row};
use iced::{Alignment, Element, Length, Padding};

use crate::theme::tokens::{
    ACCENT_BLUE, BG_ELEVATED, BG_SURFACE, BORDER_DEFAULT, BORDER_HOVER, FONT_SIZE_BODY,
    MODEL_SELECTOR_ITEM_HEIGHT, MODEL_SELECTOR_SLIDER_WIDTH, MODEL_SELECTOR_TAB_HEIGHT,
    MODEL_SELECTOR_WIDTH, RADIUS_6, RADIUS_8, TEXT_PRIMARY, TEXT_SECONDARY,
};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ModelId(pub String);

impl ModelId {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Default for ModelId {
    fn default() -> Self {
        Self::new("default")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ModelCategory {
    #[default]
    Auto,
    Fast,
    Versatile,
    Powerful,
}

impl ModelCategory {
    pub fn label(&self) -> &'static str {
        match self {
            ModelCategory::Auto => "Auto",
            ModelCategory::Fast => "Fast",
            ModelCategory::Versatile => "Versatile",
            ModelCategory::Powerful => "Powerful",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            ModelCategory::Auto => "Automatic selection",
            ModelCategory::Fast => "Fast and cost-efficient",
            ModelCategory::Versatile => "Versatile and highly intelligent",
            ModelCategory::Powerful => "Most powerful at complex tasks",
        }
    }

    pub const fn all() -> &'static [ModelCategory; 4] {
        &[
            ModelCategory::Auto,
            ModelCategory::Fast,
            ModelCategory::Versatile,
            ModelCategory::Powerful,
        ]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ReasoningLevel {
    #[default]
    Low,
    Medium,
    High,
}

impl ReasoningLevel {
    pub fn label(&self) -> &'static str {
        match self {
            ReasoningLevel::Low => "Lite",
            ReasoningLevel::Medium => "Autonomous",
            ReasoningLevel::High => "Max",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            ReasoningLevel::Low => "Create a lightweight app fast",
            ReasoningLevel::Medium => "Tap into the agent's full capabilities",
            ReasoningLevel::High => "Set it up and let it build",
        }
    }

    pub fn multiplier(&self) -> f32 {
        match self {
            ReasoningLevel::Low => 1.0,
            ReasoningLevel::Medium => 2.0,
            ReasoningLevel::High => 4.0,
        }
    }

    pub const fn all() -> &'static [ReasoningLevel; 3] {
        &[
            ReasoningLevel::Low,
            ReasoningLevel::Medium,
            ReasoningLevel::High,
        ]
    }
}

#[derive(Debug, Clone)]
pub struct ModelInfo {
    pub id: ModelId,
    pub name: String,
    pub provider: String,
    pub description: Option<String>,
    pub max_tokens: u32,
    pub category: ModelCategory,
}

impl ModelInfo {
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        provider: impl Into<String>,
        category: ModelCategory,
    ) -> Self {
        Self {
            id: ModelId::new(id),
            name: name.into(),
            provider: provider.into(),
            description: None,
            max_tokens: 4096,
            category,
        }
    }

    pub fn with_description(mut self, desc: impl Into<String>) -> Self {
        self.description = Some(desc.into());
        self
    }

    pub fn with_max_tokens(mut self, tokens: u32) -> Self {
        self.max_tokens = tokens;
        self
    }
}

#[derive(Debug, Clone)]
pub enum ModelSelectorMessage {
    CategorySelected(ModelCategory),
    ReasoningLevelSelected(ReasoningLevel),
    ModelSelected(ModelId),
    ToggleDropdown,
}

pub struct ModelSelector {
    models: Vec<Arc<ModelInfo>>,
    selected_category: ModelCategory,
    selected_model: Option<ModelId>,
    reasoning_level: ReasoningLevel,
    dropdown_open: bool,
}

impl ModelSelector {
    pub fn new() -> Self {
        let models = Self::default_models();
        Self {
            models,
            selected_category: ModelCategory::default(),
            selected_model: None,
            reasoning_level: ReasoningLevel::default(),
            dropdown_open: false,
        }
    }

    pub fn with_models(models: Vec<ModelInfo>) -> Self {
        Self {
            models: models.into_iter().map(Arc::new).collect(),
            selected_category: ModelCategory::default(),
            selected_model: None,
            reasoning_level: ReasoningLevel::default(),
            dropdown_open: false,
        }
    }

    fn default_models() -> Vec<Arc<ModelInfo>> {
        vec![
            Arc::new(
                ModelInfo::new("gpt-4", "GPT-4", "OpenAI", ModelCategory::Powerful)
                    .with_max_tokens(8192),
            ),
            Arc::new(
                ModelInfo::new(
                    "gpt-3.5-turbo",
                    "GPT-3.5 Turbo",
                    "OpenAI",
                    ModelCategory::Fast,
                )
                .with_max_tokens(4096),
            ),
            Arc::new(
                ModelInfo::new(
                    "claude-3",
                    "Claude 3",
                    "Anthropic",
                    ModelCategory::Versatile,
                )
                .with_max_tokens(100000),
            ),
            Arc::new(
                ModelInfo::new(
                    "claude-instant",
                    "Claude Instant",
                    "Anthropic",
                    ModelCategory::Fast,
                )
                .with_max_tokens(100000),
            ),
            Arc::new(
                ModelInfo::new(
                    "gemini-pro",
                    "Gemini Pro",
                    "Google",
                    ModelCategory::Versatile,
                )
                .with_max_tokens(32768),
            ),
            Arc::new(
                ModelInfo::new(
                    "gemini-flash",
                    "Gemini Flash",
                    "Google",
                    ModelCategory::Fast,
                )
                .with_max_tokens(32768),
            ),
            Arc::new(
                ModelInfo::new(
                    "mistral-large",
                    "Mistral Large",
                    "Mistral",
                    ModelCategory::Powerful,
                )
                .with_max_tokens(32768),
            ),
            Arc::new(
                ModelInfo::new(
                    "mistral-small",
                    "Mistral Small",
                    "Mistral",
                    ModelCategory::Fast,
                )
                .with_max_tokens(8192),
            ),
            Arc::new(
                ModelInfo::new(
                    "groq-mixtral",
                    "Mixtral (Groq)",
                    "Groq",
                    ModelCategory::Fast,
                )
                .with_max_tokens(4096),
            ),
        ]
    }

    pub fn selected_category(&self) -> ModelCategory {
        self.selected_category
    }

    pub fn selected_model(&self) -> Option<&ModelId> {
        self.selected_model.as_ref()
    }

    pub fn reasoning_level(&self) -> ReasoningLevel {
        self.reasoning_level
    }

    pub fn set_category(&mut self, category: ModelCategory) {
        self.selected_category = category;
    }

    pub fn set_reasoning_level(&mut self, level: ReasoningLevel) {
        self.reasoning_level = level;
    }

    pub fn set_model(&mut self, model_id: ModelId) {
        self.selected_model = Some(model_id);
    }

    pub fn models_for_category(&self, category: ModelCategory) -> Vec<&Arc<ModelInfo>> {
        self.models
            .iter()
            .filter(|m| m.category == category || category == ModelCategory::Auto)
            .collect()
    }

    pub fn selected_model_info(&self) -> Option<&ModelInfo> {
        self.selected_model.as_ref().and_then(|id| {
            self.models
                .iter()
                .find(|m| &m.id == id)
                .map(|arc| arc.as_ref())
        })
    }

    pub fn update(&mut self, message: ModelSelectorMessage) {
        match message {
            ModelSelectorMessage::CategorySelected(category) => {
                self.selected_category = category;
            }
            ModelSelectorMessage::ReasoningLevelSelected(level) => {
                self.reasoning_level = level;
            }
            ModelSelectorMessage::ModelSelected(model_id) => {
                self.selected_model = Some(model_id);
                self.dropdown_open = false;
            }
            ModelSelectorMessage::ToggleDropdown => {
                self.dropdown_open = !self.dropdown_open;
            }
        }
    }

    pub fn view<Message: Clone + 'static>(&self) -> Element<'_, ModelSelectorMessage> {
        let category_tabs = self.view_category_tabs();
        let model_list = self.view_model_list();
        let reasoning_section = self.view_reasoning_section();

        let content = column![category_tabs, model_list, reasoning_section,]
            .spacing(8)
            .align_x(Alignment::Start);

        container(content)
            .width(Length::Fixed(MODEL_SELECTOR_WIDTH as f32))
            .height(Length::Shrink)
            .padding(8)
            .style(|_theme| container::Style {
                background: Some(iced::Background::Color(
                    iced::Color::parse(BG_SURFACE)
                        .unwrap_or_else(|| iced::Color::from_rgb8(0x1C, 0x1C, 0x1D)),
                )),
                border: iced::Border {
                    radius: RADIUS_8.into(),
                    width: 1.0,
                    color: iced::Color::parse(BORDER_DEFAULT)
                        .unwrap_or_else(|| iced::Color::from_rgb8(0x2E, 0x2F, 0x31)),
                },
                ..Default::default()
            })
            .into()
    }

    fn view_category_tabs(&self) -> Element<'_, ModelSelectorMessage> {
        let tabs: Vec<Element<'_, ModelSelectorMessage>> = ModelCategory::all()
            .iter()
            .map(|category| {
                let is_selected = *category == self.selected_category;
                let label = text(category.label())
                    .size(FONT_SIZE_BODY)
                    .color(if is_selected {
                        iced::Color::parse(TEXT_PRIMARY)
                            .unwrap_or_else(|| iced::Color::from_rgb8(0xFC, 0xFC, 0xFC))
                    } else {
                        iced::Color::parse(TEXT_SECONDARY)
                            .unwrap_or_else(|| iced::Color::from_rgb8(0x8C, 0x8D, 0x8F))
                    });

                let btn = button(label)
                    .padding(Padding::new(8.0))
                    .height(Length::Fixed(MODEL_SELECTOR_TAB_HEIGHT as f32))
                    .style(move |_theme, _status| {
                        let bg = if is_selected {
                            iced::Color::parse(BG_ELEVATED)
                                .unwrap_or_else(|| iced::Color::from_rgb8(0x25, 0x26, 0x28))
                        } else {
                            iced::Color::TRANSPARENT
                        };
                        button::Style {
                            background: Some(iced::Background::Color(bg)),
                            border: iced::Border {
                                radius: RADIUS_6.into(),
                                width: 0.0,
                                color: iced::Color::TRANSPARENT,
                            },
                            ..Default::default()
                        }
                    });

                btn.on_press(ModelSelectorMessage::CategorySelected(*category))
                    .into()
            })
            .collect();

        Row::with_children(tabs)
            .spacing(4)
            .width(Length::Fill)
            .into()
    }

    fn view_model_list(&self) -> Element<'_, ModelSelectorMessage> {
        let models = self.models_for_category(self.selected_category);

        if models.is_empty() {
            return text("No models available")
                .size(FONT_SIZE_BODY)
                .color(
                    iced::Color::parse(TEXT_SECONDARY)
                        .unwrap_or_else(|| iced::Color::from_rgb8(0x8C, 0x8D, 0x8F)),
                )
                .into();
        }

        let model_items: Vec<Element<'_, ModelSelectorMessage>> = models
            .iter()
            .map(|model| {
                let is_selected = self
                    .selected_model
                    .as_ref()
                    .map(|id| id == &model.id)
                    .unwrap_or(false);

                let model_name = text(&model.name).size(FONT_SIZE_BODY).color(
                    iced::Color::parse(TEXT_PRIMARY)
                        .unwrap_or_else(|| iced::Color::from_rgb8(0xFC, 0xFC, 0xFC)),
                );

                let provider_text = text(&model.provider).size(12.0).color(
                    iced::Color::parse(TEXT_SECONDARY)
                        .unwrap_or_else(|| iced::Color::from_rgb8(0x8C, 0x8D, 0x8F)),
                );

                let content = row![model_name, provider_text]
                    .spacing(8)
                    .align_y(Alignment::Center);

                button(content)
                    .padding(Padding::new(8.0))
                    .height(Length::Fixed(MODEL_SELECTOR_ITEM_HEIGHT as f32))
                    .width(Length::Fill)
                    .style(move |_theme, _status| {
                        let bg = if is_selected {
                            iced::Color::parse(ACCENT_BLUE)
                                .unwrap_or_else(|| iced::Color::from_rgb8(0x26, 0x6F, 0xCF))
                        } else {
                            iced::Color::TRANSPARENT
                        };
                        button::Style {
                            background: Some(iced::Background::Color(bg)),
                            border: iced::Border {
                                radius: RADIUS_6.into(),
                                width: if is_selected { 1.0 } else { 0.0 },
                                color: iced::Color::parse(BORDER_HOVER)
                                    .unwrap_or_else(|| iced::Color::from_rgb8(0x3C, 0x3D, 0x40)),
                            },
                            ..Default::default()
                        }
                    })
                    .on_press(ModelSelectorMessage::ModelSelected(model.id.clone()))
                    .into()
            })
            .collect();

        column(model_items).spacing(4).width(Length::Fill).into()
    }

    fn view_reasoning_section(&self) -> Element<'_, ModelSelectorMessage> {
        let title = text("Reasoning Level").size(FONT_SIZE_BODY).color(
            iced::Color::parse(TEXT_PRIMARY)
                .unwrap_or_else(|| iced::Color::from_rgb8(0xFC, 0xFC, 0xFC)),
        );

        let levels: Vec<Element<'_, ModelSelectorMessage>> = ReasoningLevel::all()
            .iter()
            .map(|level| {
                let is_selected = *level == self.reasoning_level;
                let level_label = text(level.label())
                    .size(FONT_SIZE_BODY)
                    .color(if is_selected {
                        iced::Color::parse(TEXT_PRIMARY)
                            .unwrap_or_else(|| iced::Color::from_rgb8(0xFC, 0xFC, 0xFC))
                    } else {
                        iced::Color::parse(TEXT_SECONDARY)
                            .unwrap_or_else(|| iced::Color::from_rgb8(0x8C, 0x8D, 0x8F))
                    });

                let desc = text(level.description()).size(12.0).color(
                    iced::Color::parse(TEXT_SECONDARY)
                        .unwrap_or_else(|| iced::Color::from_rgb8(0x8C, 0x8D, 0x8F)),
                );

                let content = column![level_label, desc].spacing(2);

                button(content)
                    .padding(Padding::new(8.0))
                    .width(Length::Fixed(MODEL_SELECTOR_SLIDER_WIDTH as f32 / 3.0))
                    .style(move |_theme, _status| {
                        let bg = if is_selected {
                            iced::Color::parse(BG_ELEVATED)
                                .unwrap_or_else(|| iced::Color::from_rgb8(0x25, 0x26, 0x28))
                        } else {
                            iced::Color::TRANSPARENT
                        };
                        button::Style {
                            background: Some(iced::Background::Color(bg)),
                            border: iced::Border {
                                radius: RADIUS_6.into(),
                                width: if is_selected { 1.0 } else { 0.0 },
                                color: iced::Color::parse(ACCENT_BLUE)
                                    .unwrap_or_else(|| iced::Color::from_rgb8(0x26, 0x6F, 0xCF)),
                            },
                            ..Default::default()
                        }
                    })
                    .on_press(ModelSelectorMessage::ReasoningLevelSelected(*level))
                    .into()
            })
            .collect();

        let level_row = Row::with_children(levels)
            .spacing(4)
            .width(Length::Fixed(MODEL_SELECTOR_SLIDER_WIDTH as f32));

        column![title, level_row].spacing(8).into()
    }
}

impl Default for ModelSelector {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_model_id_creation() {
        let id = ModelId::new("test-model");
        assert_eq!(id.as_str(), "test-model");
    }

    #[test]
    fn test_model_category_labels() {
        assert_eq!(ModelCategory::Auto.label(), "Auto");
        assert_eq!(ModelCategory::Fast.label(), "Fast");
        assert_eq!(ModelCategory::Versatile.label(), "Versatile");
        assert_eq!(ModelCategory::Powerful.label(), "Powerful");
    }

    #[test]
    fn test_model_category_all() {
        let all = ModelCategory::all();
        assert_eq!(all.len(), 4);
        assert_eq!(all[0], ModelCategory::Auto);
    }

    #[test]
    fn test_reasoning_level_labels() {
        assert_eq!(ReasoningLevel::Low.label(), "Lite");
        assert_eq!(ReasoningLevel::Medium.label(), "Autonomous");
        assert_eq!(ReasoningLevel::High.label(), "Max");
    }

    #[test]
    fn test_reasoning_level_multipliers() {
        assert_eq!(ReasoningLevel::Low.multiplier(), 1.0);
        assert_eq!(ReasoningLevel::Medium.multiplier(), 2.0);
        assert_eq!(ReasoningLevel::High.multiplier(), 4.0);
    }

    #[test]
    fn test_model_selector_new() {
        let selector = ModelSelector::new();
        assert_eq!(selector.selected_category(), ModelCategory::Auto);
        assert_eq!(selector.reasoning_level(), ReasoningLevel::Low);
        assert!(selector.selected_model().is_none());
    }

    #[test]
    fn test_model_selector_set_category() {
        let mut selector = ModelSelector::new();
        selector.set_category(ModelCategory::Powerful);
        assert_eq!(selector.selected_category(), ModelCategory::Powerful);
    }

    #[test]
    fn test_model_selector_set_reasoning_level() {
        let mut selector = ModelSelector::new();
        selector.set_reasoning_level(ReasoningLevel::High);
        assert_eq!(selector.reasoning_level(), ReasoningLevel::High);
    }

    #[test]
    fn test_model_selector_set_model() {
        let mut selector = ModelSelector::new();
        selector.set_model(ModelId::new("test-model"));
        assert!(selector.selected_model().is_some());
        assert_eq!(selector.selected_model().unwrap().as_str(), "test-model");
    }

    #[test]
    fn test_model_selector_update_category() {
        let mut selector = ModelSelector::new();
        selector.update(ModelSelectorMessage::CategorySelected(
            ModelCategory::Versatile,
        ));
        assert_eq!(selector.selected_category(), ModelCategory::Versatile);
    }

    #[test]
    fn test_model_selector_update_reasoning() {
        let mut selector = ModelSelector::new();
        selector.update(ModelSelectorMessage::ReasoningLevelSelected(
            ReasoningLevel::Medium,
        ));
        assert_eq!(selector.reasoning_level(), ReasoningLevel::Medium);
    }

    #[test]
    fn test_model_selector_update_model() {
        let mut selector = ModelSelector::new();
        selector.update(ModelSelectorMessage::ModelSelected(ModelId::new("gpt-4")));
        assert!(selector.selected_model().is_some());
        assert_eq!(selector.selected_model().unwrap().as_str(), "gpt-4");
        assert!(!selector.dropdown_open);
    }

    #[test]
    fn test_model_selector_toggle_dropdown() {
        let mut selector = ModelSelector::new();
        assert!(!selector.dropdown_open);
        selector.update(ModelSelectorMessage::ToggleDropdown);
        assert!(selector.dropdown_open);
        selector.update(ModelSelectorMessage::ToggleDropdown);
        assert!(!selector.dropdown_open);
    }

    #[test]
    fn test_model_selector_models_for_category() {
        let selector = ModelSelector::new();
        let fast_models = selector.models_for_category(ModelCategory::Fast);
        assert!(!fast_models.is_empty());
        for model in fast_models {
            assert!(model.category == ModelCategory::Fast || model.category == ModelCategory::Auto);
        }
    }

    #[test]
    fn test_model_info_builder() {
        let model = ModelInfo::new("test", "Test Model", "Test Provider", ModelCategory::Fast)
            .with_description("A test model")
            .with_max_tokens(8192);

        assert_eq!(model.name, "Test Model");
        assert_eq!(model.provider, "Test Provider");
        assert!(model.description.is_some());
        assert_eq!(model.max_tokens, 8192);
    }

    #[test]
    fn test_dimensions_match_spec() {
        assert_eq!(MODEL_SELECTOR_WIDTH, 280, "Container width must be 280px");
        assert_eq!(MODEL_SELECTOR_TAB_HEIGHT, 32, "Tab height must be 32px");
        assert_eq!(
            MODEL_SELECTOR_SLIDER_WIDTH, 200,
            "Slider width must be 200px"
        );
    }
}
