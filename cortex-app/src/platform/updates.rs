//! Updates module
//!
//! Provides application update management.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::str::FromStr;

/// Update channel
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum UpdateChannel {
    #[default]
    Stable,
    Beta,
    Nightly,
    Dev,
}

impl UpdateChannel {
    pub fn display_name(&self) -> &'static str {
        match self {
            Self::Stable => "Stable",
            Self::Beta => "Beta",
            Self::Nightly => "Nightly",
            Self::Dev => "Development",
        }
    }

    pub fn is_release(&self) -> bool {
        matches!(self, Self::Stable | Self::Beta)
    }

    pub fn is_pre_release(&self) -> bool {
        matches!(self, Self::Beta | Self::Nightly | Self::Dev)
    }

    pub fn risk_level(&self) -> u8 {
        match self {
            Self::Stable => 0,
            Self::Beta => 1,
            Self::Nightly => 2,
            Self::Dev => 3,
        }
    }
}

impl FromStr for UpdateChannel {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "stable" => Ok(Self::Stable),
            "beta" => Ok(Self::Beta),
            "nightly" => Ok(Self::Nightly),
            "dev" | "development" => Ok(Self::Dev),
            _ => Err(format!("Unknown update channel: {}", s)),
        }
    }
}

impl UpdateChannel {
    /// Alias for `.parse()` for backward compatibility
    pub fn parse(s: &str) -> Option<Self> {
        s.parse().ok()
    }
}

/// Update information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateInfo {
    pub version: String,
    pub channel: UpdateChannel,
    pub changelog: String,
    pub download_url: String,
    pub file_size: u64,
    pub checksum: String,
    pub release_date: u64,
    pub minimum_version: Option<String>,
    pub requires_restart: bool,
    pub metadata: HashMap<String, String>,
}

impl Default for UpdateInfo {
    fn default() -> Self {
        Self::new()
    }
}

impl UpdateInfo {
    pub fn new() -> Self {
        Self {
            version: String::new(),
            channel: UpdateChannel::Stable,
            changelog: String::new(),
            download_url: String::new(),
            file_size: 0,
            checksum: String::new(),
            release_date: 0,
            minimum_version: None,
            requires_restart: true,
            metadata: HashMap::new(),
        }
    }

    pub fn with_version(mut self, version: impl Into<String>) -> Self {
        self.version = version.into();
        self
    }

    pub fn with_channel(mut self, channel: UpdateChannel) -> Self {
        self.channel = channel;
        self
    }

    pub fn with_download_url(mut self, url: impl Into<String>) -> Self {
        self.download_url = url.into();
        self
    }

    pub fn with_file_size(mut self, size: u64) -> Self {
        self.file_size = size;
        self
    }

    pub fn with_checksum(mut self, checksum: impl Into<String>) -> Self {
        self.checksum = checksum.into();
        self
    }

    pub fn add_changelog(mut self, entry: impl Into<String>) -> Self {
        if !self.changelog.is_empty() {
            self.changelog.push('\n');
        }
        self.changelog.push_str(&entry.into());
        self
    }

    pub fn file_size_mb(&self) -> f64 {
        self.file_size as f64 / (1024.0 * 1024.0)
    }

    pub fn is_newer_than(&self, current_version: &str) -> bool {
        self.version != current_version
    }

    pub fn is_compatible(&self, current_version: &str) -> bool {
        match &self.minimum_version {
            Some(min) => current_version >= min,
            None => true,
        }
    }
}

/// Update state
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateState {
    pub available: Option<UpdateInfo>,
    pub downloaded_path: Option<String>,
    pub progress: f32,
    pub checking: bool,
    pub downloading: bool,
    pub installing: bool,
    pub last_check: Option<u64>,
    pub error: Option<String>,
}

impl Default for UpdateState {
    fn default() -> Self {
        Self::new()
    }
}

impl UpdateState {
    pub fn new() -> Self {
        Self {
            available: None,
            downloaded_path: None,
            progress: 0.0,
            checking: false,
            downloading: false,
            installing: false,
            last_check: None,
            error: None,
        }
    }

    pub fn start_check(mut self) -> Self {
        self.checking = true;
        self.error = None;
        self
    }

    pub fn finish_check(mut self, update: Option<UpdateInfo>) -> Self {
        self.checking = false;
        self.available = update;
        self.last_check = Some(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0),
        );
        self
    }

    pub fn start_download(mut self) -> Self {
        self.downloading = true;
        self.progress = 0.0;
        self.error = None;
        self
    }

    pub fn update_progress(mut self, progress: f32) -> Self {
        self.progress = progress.clamp(0.0, 1.0);
        self
    }

    pub fn finish_download(mut self, path: impl Into<String>) -> Self {
        self.downloading = false;
        self.progress = 1.0;
        self.downloaded_path = Some(path.into());
        self
    }

    pub fn start_install(mut self) -> Self {
        self.installing = true;
        self
    }

    pub fn finish_install(mut self) -> Self {
        self.installing = false;
        self.available = None;
        self.downloaded_path = None;
        self.progress = 0.0;
        self
    }

    pub fn fail(mut self, error: impl Into<String>) -> Self {
        self.error = Some(error.into());
        self.checking = false;
        self.downloading = false;
        self.installing = false;
        self
    }

    pub fn has_update(&self) -> bool {
        self.available.is_some()
    }

    pub fn is_busy(&self) -> bool {
        self.checking || self.downloading || self.installing
    }

    pub fn is_ready_to_install(&self) -> bool {
        self.downloaded_path.is_some() && !self.is_busy()
    }

    pub fn channel(&self) -> Option<UpdateChannel> {
        self.available.as_ref().map(|u| u.channel)
    }

    pub fn version(&self) -> Option<&str> {
        self.available.as_ref().map(|u| u.version.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_update_channel_default() {
        assert_eq!(UpdateChannel::default(), UpdateChannel::Stable);
    }

    #[test]
    fn test_update_channel_display_name() {
        assert_eq!(UpdateChannel::Stable.display_name(), "Stable");
        assert_eq!(UpdateChannel::Beta.display_name(), "Beta");
        assert_eq!(UpdateChannel::Nightly.display_name(), "Nightly");
    }

    #[test]
    fn test_update_channel_classification() {
        assert!(UpdateChannel::Stable.is_release());
        assert!(UpdateChannel::Beta.is_release());

        assert!(UpdateChannel::Beta.is_pre_release());
        assert!(UpdateChannel::Nightly.is_pre_release());
        assert!(UpdateChannel::Dev.is_pre_release());
    }

    #[test]
    fn test_update_channel_risk_level() {
        assert!(UpdateChannel::Stable.risk_level() < UpdateChannel::Beta.risk_level());
        assert!(UpdateChannel::Beta.risk_level() < UpdateChannel::Nightly.risk_level());
        assert!(UpdateChannel::Nightly.risk_level() < UpdateChannel::Dev.risk_level());
    }

    #[test]
    fn test_update_channel_from_str() {
        assert_eq!(UpdateChannel::parse("stable"), Some(UpdateChannel::Stable));
        assert_eq!(UpdateChannel::parse("BETA"), Some(UpdateChannel::Beta));
        assert_eq!(
            UpdateChannel::parse("nightly"),
            Some(UpdateChannel::Nightly)
        );
        assert_eq!(UpdateChannel::parse("dev"), Some(UpdateChannel::Dev));
        assert_eq!(UpdateChannel::parse("invalid"), None);
    }

    #[test]
    fn test_update_info_creation() {
        let info = UpdateInfo::new()
            .with_version("2.0.0")
            .with_channel(UpdateChannel::Beta)
            .with_download_url("https://example.com/update")
            .with_file_size(1024 * 1024 * 50)
            .with_checksum("sha256:abc123");

        assert_eq!(info.version, "2.0.0");
        assert_eq!(info.channel, UpdateChannel::Beta);
        assert!(!info.download_url.is_empty());
        assert_eq!(info.file_size_mb(), 50.0);
    }

    #[test]
    fn test_update_info_changelog() {
        let info = UpdateInfo::new()
            .add_changelog("Fixed bug A")
            .add_changelog("Added feature B");

        assert!(info.changelog.contains("bug A"));
        assert!(info.changelog.contains("feature B"));
    }

    #[test]
    fn test_update_info_version_comparison() {
        let info = UpdateInfo::new().with_version("2.0.0");

        assert!(info.is_newer_than("1.0.0"));
        assert!(!info.is_newer_than("2.0.0"));
    }

    #[test]
    fn test_update_info_compatibility() {
        let mut info = UpdateInfo::new().with_version("2.0.0");
        info.minimum_version = Some("1.5.0".to_string());

        assert!(info.is_compatible("1.5.0"));
        assert!(info.is_compatible("2.0.0"));
        assert!(!info.is_compatible("1.0.0"));

        info.minimum_version = None;
        assert!(info.is_compatible("0.1.0"));
    }

    #[test]
    fn test_update_state_workflow() {
        let state = UpdateState::new()
            .start_check()
            .finish_check(Some(UpdateInfo::new().with_version("1.5.0")));

        assert!(state.has_update());
        assert!(!state.is_busy());
        assert!(state.last_check.is_some());
        assert_eq!(state.version(), Some("1.5.0"));
    }

    #[test]
    fn test_update_state_download() {
        let state = UpdateState::new().start_download().update_progress(0.5);

        assert!(state.downloading);
        assert!(state.is_busy());
        assert_eq!(state.progress, 0.5);
    }

    #[test]
    fn test_update_state_ready_to_install() {
        let state = UpdateState::new().finish_download("/tmp/update.exe");

        assert!(state.is_ready_to_install());
        assert!(state.downloaded_path.is_some());
    }

    #[test]
    fn test_update_state_failure() {
        let state = UpdateState::new().start_check().fail("Network error");

        assert!(!state.is_busy());
        assert!(state.error.is_some());
        assert!(!state.has_update());
    }
}
