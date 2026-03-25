//! Cortex Extensions Crate
//!
//! Provides extension system for Cortex IDE including:
//! - Extension metadata and lifecycle management
//! - Fine-grained permission system
//! - Marketplace listings and search
//! - Extension-specific settings

pub mod extension;
pub mod marketplace;
pub mod permissions;
pub mod settings_ext;

pub use extension::{ExtensionMeta, ExtensionLoadState, ExtensionState};
pub use marketplace::{ExtensionListing, MarketplaceState, SortOrder};
pub use permissions::{Permission, PermissionGrant, PermissionScope, PermissionRequest, PermissionState};
pub use settings_ext::{ExtensionSetting, ExtensionSettings, SettingValue, SettingSchema, SettingType};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_module_exports() {
        let _ext = ExtensionMeta::default();
        let _state = ExtensionState::default();
        let _listing = ExtensionListing::default();
        let _marketplace = MarketplaceState::default();
        let _permission = Permission::FileSystemRead;
        let _perm_state = PermissionState::default();
        let _setting = ExtensionSetting::new("test", "key", SettingValue::default(), SettingSchema::default());
        let _settings = ExtensionSettings::default();
    }
}
