//! Extension display card widget

use crate::theme::{CortexTheme, ThemeColors};
use iced::widget::{button, column, container, row, text};
use iced::{Element, Length};

use super::marketplace::{ExtensionInfo, ExtensionStatus, MarketplaceMessage};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtensionCardStyle {
    Normal,
    Compact,
    Featured,
    Minimal,
}

impl ExtensionCardStyle {
    pub fn shows_icon(&self) -> bool {
        matches!(
            self,
            ExtensionCardStyle::Normal | ExtensionCardStyle::Featured
        )
    }

    pub fn shows_description(&self) -> bool {
        matches!(
            self,
            ExtensionCardStyle::Normal | ExtensionCardStyle::Featured
        )
    }

    pub fn shows_stats(&self) -> bool {
        matches!(
            self,
            ExtensionCardStyle::Normal | ExtensionCardStyle::Featured
        )
    }
}

#[derive(Debug, Clone)]
pub struct ExtensionCard {
    extension: ExtensionInfo,
    style: ExtensionCardStyle,
    theme: CortexTheme,
}

impl ExtensionCard {
    pub fn new(extension: ExtensionInfo) -> Self {
        Self {
            extension,
            style: ExtensionCardStyle::Normal,
            theme: CortexTheme::default(),
        }
    }

    pub fn with_style(mut self, style: ExtensionCardStyle) -> Self {
        self.style = style;
        self
    }

    pub fn with_theme(mut self, theme: CortexTheme) -> Self {
        self.theme = theme;
        self
    }

    pub fn extension(&self) -> &ExtensionInfo {
        &self.extension
    }

    pub fn view(&self) -> Element<'_, MarketplaceMessage> {
        let colors = ThemeColors::from_theme(self.theme);

        let title = text(&self.extension.name).size(14);
        let publisher = text(&self.extension.publisher)
            .size(11)
            .color(colors.text_muted);

        let action_btn = match self.extension.status {
            ExtensionStatus::NotInstalled => {
                button("Install").on_press(MarketplaceMessage::Install(self.extension.id.clone()))
            }
            ExtensionStatus::Installed => button("Uninstall")
                .on_press(MarketplaceMessage::Uninstall(self.extension.id.clone())),
            ExtensionStatus::UpdateAvailable => {
                button("Update").on_press(MarketplaceMessage::Update(self.extension.id.clone()))
            }
            ExtensionStatus::Disabled => {
                button("Enable").on_press(MarketplaceMessage::Enable(self.extension.id.clone()))
            }
        };

        let content = row![title, publisher]
            .spacing(8)
            .align_y(iced::Alignment::Center);

        container(column![content, action_btn].spacing(8))
            .padding(12)
            .width(Length::Fill)
            .style(move |_theme| container::Style {
                background: Some(iced::Background::Color(colors.surface)),
                border: iced::Border {
                    radius: 8.0.into(),
                    width: 1.0,
                    color: colors.border,
                },
                ..Default::default()
            })
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extension_card_style_flags() {
        assert!(ExtensionCardStyle::Normal.shows_icon());
        assert!(ExtensionCardStyle::Featured.shows_icon());
        assert!(!ExtensionCardStyle::Compact.shows_icon());

        assert!(ExtensionCardStyle::Normal.shows_description());
        assert!(!ExtensionCardStyle::Compact.shows_description());

        assert!(ExtensionCardStyle::Normal.shows_stats());
        assert!(!ExtensionCardStyle::Minimal.shows_stats());
    }

    #[test]
    fn test_extension_card_creation() {
        let ext = ExtensionInfo::new("test", "Test Ext", "Publisher");
        let card = ExtensionCard::new(ext);
        assert_eq!(card.extension().id, "test");
    }

    #[test]
    fn test_extension_card_with_style() {
        let ext = ExtensionInfo::new("test", "Test", "Pub");
        let card = ExtensionCard::new(ext).with_style(ExtensionCardStyle::Compact);
        assert_eq!(card.style, ExtensionCardStyle::Compact);
    }

    #[test]
    fn test_extension_card_view() {
        let ext = ExtensionInfo::new("test", "Test Ext", "Publisher");
        let card = ExtensionCard::new(ext);
        let _view = card.view();
    }

    #[test]
    fn test_extension_card_installed_state() {
        let ext = ExtensionInfo::new("test", "Test", "Pub").with_status(ExtensionStatus::Installed);
        let card = ExtensionCard::new(ext);
        assert_eq!(card.extension().status, ExtensionStatus::Installed);
    }

    #[test]
    fn test_extension_card_with_icon() {
        let ext = ExtensionInfo::new("test", "Test", "Pub").with_icon("🦀");
        let card = ExtensionCard::new(ext);
        assert!(card.extension().icon.is_some());
    }
}
