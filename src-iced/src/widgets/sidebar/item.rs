//! Sidebar item widget - individual icon buttons.
//!
//! Implements the sidebar item from Figma specs:
//! - Size: 32×32px fixed (SIDEBAR_ITEM_SIZE)
//! - Border radius: 8px (RADIUS_8)
//! - States: Default (transparent), Hover (#252528), Selected (#252528)
//! - Icon: 20×20px centered (ICON_SIZE)
//! - Icon color: #8C8D8F (default/hover), #FCFCFC (selected)

use std::sync::LazyLock;

use crate::icons::sidebar;
use crate::theme::tokens::{
    BG_ELEVATED, ICON_SIZE, RADIUS_8, SIDEBAR_ITEM_SIZE, TEXT_PRIMARY, TEXT_SECONDARY,
};
use iced::widget::{button, svg, Button};
use iced::{Element, Length, Theme};

static HOME_HANDLE: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(sidebar::HOME.as_bytes().to_vec()));
static FOLDER_HANDLE: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(sidebar::FOLDER.as_bytes().to_vec()));
static SEARCH_HANDLE: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(sidebar::SEARCH_SVG.as_bytes().to_vec()));
static GIT_HANDLE: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(sidebar::GIT_SVG.as_bytes().to_vec()));
static PLAY_HANDLE: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(sidebar::PLAY.as_bytes().to_vec()));
static PLUGINS_HANDLE: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(sidebar::PLUGINS.as_bytes().to_vec()));
static USERS_HANDLE: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(sidebar::USERS.as_bytes().to_vec()));
static GRID_HANDLE: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(sidebar::GRID.as_bytes().to_vec()));
static BOOK_HANDLE: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(sidebar::BOOK.as_bytes().to_vec()));
static MAP_HANDLE: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(sidebar::MAP.as_bytes().to_vec()));
static BRUSH_HANDLE: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(sidebar::BRUSH.as_bytes().to_vec()));
static ACCOUNT_HANDLE: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(sidebar::ACCOUNT_SVG.as_bytes().to_vec()));

// ============================================================================
// ITEM STATE
// ============================================================================

/// Interaction state of a sidebar item.
///
/// Figma Component Set: `37:795`
///
/// | State      | Background  | Icon Color |
/// |------------|-------------|------------|
/// | Default    | transparent | #8C8D8F    |
/// | Hover      | #252528     | #8C8D8F    |
/// | Selected   | #252528     | #FCFCFC    |
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SidebarItemState {
    /// Default state - no interaction.
    #[default]
    Default,
    /// Mouse hovering over item.
    Hover,
    /// Item is selected/active.
    Selected,
}

// ============================================================================
// ITEM KIND (ICON TYPES)
// ============================================================================

/// Icon type for sidebar items.
///
/// Figma Component Set: `37:775`
///
/// All 12 navigation icons as defined in the design.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SidebarItemKind {
    /// Home navigation.
    Home,
    /// File explorer.
    Folder,
    /// Search panel.
    Search,
    /// Source control.
    Git,
    /// Run and debug.
    Play,
    /// Extensions marketplace.
    Plugins,
    /// User profiles.
    Users,
    /// Settings grid.
    Grid,
    /// Documentation.
    Book,
    /// Location/explorer.
    Map,
    /// Theme/design settings.
    Brush,
    /// Account settings.
    Account,
}

impl SidebarItemKind {
    /// Get the SVG data for this icon kind.
    pub fn svg_data(&self) -> &'static str {
        match self {
            SidebarItemKind::Home => sidebar::HOME,
            SidebarItemKind::Folder => sidebar::FOLDER,
            SidebarItemKind::Search => sidebar::SEARCH_SVG,
            SidebarItemKind::Git => sidebar::GIT_SVG,
            SidebarItemKind::Play => sidebar::PLAY,
            SidebarItemKind::Plugins => sidebar::PLUGINS,
            SidebarItemKind::Users => sidebar::USERS,
            SidebarItemKind::Grid => sidebar::GRID,
            SidebarItemKind::Book => sidebar::BOOK,
            SidebarItemKind::Map => sidebar::MAP,
            SidebarItemKind::Brush => sidebar::BRUSH,
            SidebarItemKind::Account => sidebar::ACCOUNT_SVG,
        }
    }

    /// Get a cached SVG handle for this icon kind.
    pub fn svg_handle(&self) -> svg::Handle {
        match self {
            SidebarItemKind::Home => HOME_HANDLE.clone(),
            SidebarItemKind::Folder => FOLDER_HANDLE.clone(),
            SidebarItemKind::Search => SEARCH_HANDLE.clone(),
            SidebarItemKind::Git => GIT_HANDLE.clone(),
            SidebarItemKind::Play => PLAY_HANDLE.clone(),
            SidebarItemKind::Plugins => PLUGINS_HANDLE.clone(),
            SidebarItemKind::Users => USERS_HANDLE.clone(),
            SidebarItemKind::Grid => GRID_HANDLE.clone(),
            SidebarItemKind::Book => BOOK_HANDLE.clone(),
            SidebarItemKind::Map => MAP_HANDLE.clone(),
            SidebarItemKind::Brush => BRUSH_HANDLE.clone(),
            SidebarItemKind::Account => ACCOUNT_HANDLE.clone(),
        }
    }

    /// Get all icon kinds as a slice.
    pub const fn all() -> [SidebarItemKind; 12] {
        [
            SidebarItemKind::Home,
            SidebarItemKind::Folder,
            SidebarItemKind::Search,
            SidebarItemKind::Git,
            SidebarItemKind::Play,
            SidebarItemKind::Plugins,
            SidebarItemKind::Users,
            SidebarItemKind::Grid,
            SidebarItemKind::Book,
            SidebarItemKind::Map,
            SidebarItemKind::Brush,
            SidebarItemKind::Account,
        ]
    }
}

// ============================================================================
// SIDEBAR ITEM WIDGET
// ============================================================================

/// A single sidebar item containing an icon button.
///
/// Figma Node: `37:795` · Type: `COMPONENT`
///
/// Properties:
/// - Layout: fixed 32×32px container
/// - Alignment: center
/// - Border radius: 8px
/// - Background changes based on state
pub struct SidebarItem<'a, Message> {
    /// Icon type to display.
    kind: SidebarItemKind,
    /// Current interaction state.
    state: SidebarItemState,
    /// Message to emit on click.
    on_press: Option<Message>,
    /// Hovered state tracking (internal).
    _phantom: std::marker::PhantomData<&'a ()>,
}

impl<'a, Message: Clone + 'a> SidebarItem<'a, Message> {
    /// Create a new sidebar item.
    pub fn new(kind: SidebarItemKind) -> Self {
        Self {
            kind,
            state: SidebarItemState::Default,
            on_press: None,
            _phantom: std::marker::PhantomData,
        }
    }

    /// Set the interaction state.
    pub fn state(mut self, state: SidebarItemState) -> Self {
        self.state = state;
        self
    }

    /// Set the message to emit on click.
    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(message);
        self
    }

    /// Build the item view.
    ///
    /// Creates a button with:
    /// - 32×32px fixed size container
    /// - 20×20px centered icon
    /// - State-dependent background and icon color
    pub fn view(self) -> Element<'a, Message> {
        let icon_svg = svg(self.kind.svg_handle())
            .width(Length::Fixed(ICON_SIZE as f32))
            .height(Length::Fixed(ICON_SIZE as f32));

        // Icon color based on state
        let icon_color = match self.state {
            SidebarItemState::Default | SidebarItemState::Hover => TEXT_SECONDARY,
            SidebarItemState::Selected => TEXT_PRIMARY,
        };

        // Create the button
        let btn: Button<'a, Message, Theme> = button(icon_svg)
            .width(Length::Fixed(SIDEBAR_ITEM_SIZE as f32))
            .height(Length::Fixed(SIDEBAR_ITEM_SIZE as f32))
            .style(move |theme: &Theme, status: button::Status| {
                let resolved_state = match status {
                    button::Status::Hovered => SidebarItemState::Hover,
                    button::Status::Pressed => SidebarItemState::Selected,
                    _ => self.state,
                };

                Self::button_style(theme, resolved_state, icon_color)
            });

        // Wrap in container or use on_press
        let btn = match self.on_press {
            Some(msg) => btn.on_press(msg),
            None => btn,
        };

        btn.into()
    }

    /// Button styling based on state.
    fn button_style(
        _theme: &Theme,
        state: SidebarItemState,
        icon_color: &'static str,
    ) -> button::Style {
        // Background color based on state
        let bg_color = match state {
            SidebarItemState::Default => iced::Color::TRANSPARENT,
            SidebarItemState::Hover | SidebarItemState::Selected => {
                crate::theme::tokens::parse_color(BG_ELEVATED)
            }
        };

        // Parse icon color
        let icon_fg = crate::theme::tokens::parse_color(icon_color);

        button::Style {
            background: Some(iced::Background::Color(bg_color)),
            border: iced::Border {
                radius: RADIUS_8.into(),
                ..Default::default()
            },
            text_color: icon_fg,
            ..Default::default()
        }
    }
}

// ============================================================================
// TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    // -------------------------------------------------------------------------
    // Size tests
    // -------------------------------------------------------------------------

    /// Test item container size matches Figma: 32×32px.
    #[test]
    fn item_size_is_32px() {
        assert_eq!(SIDEBAR_ITEM_SIZE, 32.0, "Sidebar item must be 32px");
    }

    /// Test icon size matches Figma: 20×20px.
    #[test]
    fn icon_size_is_20px() {
        assert_eq!(ICON_SIZE, 20.0, "Icon size must be 20px");
    }

    /// Test border radius matches Figma: 8px.
    #[test]
    fn border_radius_is_8px() {
        assert_eq!(RADIUS_8, 8.0, "Item border radius must be 8px");
    }

    // -------------------------------------------------------------------------
    // State tests
    // -------------------------------------------------------------------------

    /// Test SidebarItemState default is Default.
    #[test]
    fn default_state_is_default() {
        assert_eq!(SidebarItemState::default(), SidebarItemState::Default);
    }

    /// Test all states are distinct.
    #[test]
    fn states_are_distinct() {
        assert_ne!(SidebarItemState::Default, SidebarItemState::Hover);
        assert_ne!(SidebarItemState::Default, SidebarItemState::Selected);
        assert_ne!(SidebarItemState::Hover, SidebarItemState::Selected);
    }

    // -------------------------------------------------------------------------
    // Color tests
    // -------------------------------------------------------------------------

    /// Test background color for hover/selected: #252528.
    #[test]
    fn elevated_background_matches_figma() {
        assert_eq!(BG_ELEVATED, "#252528", "BG_ELEVATED must be #252528");
    }

    /// Test icon default color: #8C8D8F.
    #[test]
    fn default_icon_color_matches_figma() {
        assert_eq!(
            TEXT_SECONDARY, "#8C8D8F",
            "Icon default color must be #8C8D8F"
        );
    }

    /// Test icon selected color: #FCFCFC.
    #[test]
    fn selected_icon_color_matches_figma() {
        assert_eq!(
            TEXT_PRIMARY, "#FCFCFC",
            "Icon selected color must be #FCFCFC"
        );
    }

    // -------------------------------------------------------------------------
    // Icon kinds tests
    // -------------------------------------------------------------------------

    /// Test all 12 icons are defined.
    #[test]
    fn all_12_icons_defined() {
        assert_eq!(SidebarItemKind::all().len(), 12);
    }

    /// Test each icon has valid SVG data.
    #[test]
    fn all_icons_have_svg_data() {
        for kind in SidebarItemKind::all() {
            let svg = kind.svg_data();
            assert!(svg.contains("<svg"), "Icon {:?} should have svg tag", kind);
            assert!(
                svg.contains("viewBox=\"0 0 16 16\""),
                "Icon {:?} should have 16x16 viewBox",
                kind
            );
        }
    }

    /// Test icon SVG data matches sidebar icons module.
    #[test]
    fn icons_match_sidebar_module() {
        use crate::icons::sidebar;

        assert_eq!(SidebarItemKind::Home.svg_data(), sidebar::HOME);
        assert_eq!(SidebarItemKind::Folder.svg_data(), sidebar::FOLDER);
        assert_eq!(SidebarItemKind::Search.svg_data(), sidebar::SEARCH_SVG);
        assert_eq!(SidebarItemKind::Git.svg_data(), sidebar::GIT_SVG);
        assert_eq!(SidebarItemKind::Play.svg_data(), sidebar::PLAY);
        assert_eq!(SidebarItemKind::Plugins.svg_data(), sidebar::PLUGINS);
        assert_eq!(SidebarItemKind::Users.svg_data(), sidebar::USERS);
        assert_eq!(SidebarItemKind::Grid.svg_data(), sidebar::GRID);
        assert_eq!(SidebarItemKind::Book.svg_data(), sidebar::BOOK);
        assert_eq!(SidebarItemKind::Map.svg_data(), sidebar::MAP);
        assert_eq!(SidebarItemKind::Brush.svg_data(), sidebar::BRUSH);
        assert_eq!(SidebarItemKind::Account.svg_data(), sidebar::ACCOUNT_SVG);
    }

    // -------------------------------------------------------------------------
    // Widget tests
    // -------------------------------------------------------------------------

    /// Test SidebarItem can be created and viewed.
    #[test]
    fn test_sidebar_item_creation() {
        let item: SidebarItem<'_, ()> = SidebarItem::new(SidebarItemKind::Home);
        let _view = item.view();
    }

    /// Test SidebarItem with all states.
    #[test]
    fn test_sidebar_item_states() {
        for state in [
            SidebarItemState::Default,
            SidebarItemState::Hover,
            SidebarItemState::Selected,
        ] {
            let item: SidebarItem<'_, ()> = SidebarItem::new(SidebarItemKind::Home).state(state);
            let _view = item.view();
        }
    }

    /// Test SidebarItem with on_press callback.
    #[test]
    fn test_sidebar_item_with_callback() {
        let item: SidebarItem<'_, ()> = SidebarItem::new(SidebarItemKind::Folder).on_press(());
        let _view = item.view();
    }

    /// Test all icon kinds can create valid items.
    #[test]
    fn test_all_icon_kinds() {
        for kind in SidebarItemKind::all() {
            let item: SidebarItem<'_, ()> = SidebarItem::new(kind);
            let _view = item.view();
        }
    }
}
