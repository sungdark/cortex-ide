//! Packaging module
//!
//! Provides application packaging configuration and build targets.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Package target platforms
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PackageTarget {
    Linux,
    LinuxAppImage,
    LinuxDeb,
    LinuxRpm,
    Macos,
    MacosIntel,
    MacosAppleSilicon,
    MacosUniversal,
    Windows,
    WindowsMsi,
    WindowsNs,
}

impl Default for PackageTarget {
    fn default() -> Self {
        #[cfg(target_os = "linux")]
        return Self::Linux;
        #[cfg(target_os = "macos")]
        return Self::Macos;
        #[cfg(target_os = "windows")]
        return Self::Windows;
        #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
        return Self::Linux;
    }
}

impl PackageTarget {
    pub fn is_linux(&self) -> bool {
        matches!(
            self,
            Self::Linux | Self::LinuxAppImage | Self::LinuxDeb | Self::LinuxRpm
        )
    }

    pub fn is_macos(&self) -> bool {
        matches!(
            self,
            Self::Macos | Self::MacosIntel | Self::MacosAppleSilicon | Self::MacosUniversal
        )
    }

    pub fn is_windows(&self) -> bool {
        matches!(self, Self::Windows | Self::WindowsMsi | Self::WindowsNs)
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Self::Linux => "Linux",
            Self::LinuxAppImage => "Linux AppImage",
            Self::LinuxDeb => "Linux DEB",
            Self::LinuxRpm => "Linux RPM",
            Self::Macos => "macOS",
            Self::MacosIntel => "macOS Intel",
            Self::MacosAppleSilicon => "macOS Apple Silicon",
            Self::MacosUniversal => "macOS Universal",
            Self::Windows => "Windows",
            Self::WindowsMsi => "Windows MSI",
            Self::WindowsNs => "Windows NSIS",
        }
    }

    pub fn extension(&self) -> &'static str {
        match self {
            Self::Linux | Self::LinuxAppImage => "AppImage",
            Self::LinuxDeb => "deb",
            Self::LinuxRpm => "rpm",
            Self::Macos | Self::MacosIntel | Self::MacosAppleSilicon | Self::MacosUniversal => {
                "dmg"
            }
            Self::Windows | Self::WindowsNs => "exe",
            Self::WindowsMsi => "msi",
        }
    }
}

/// Package configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageConfig {
    pub name: String,
    pub version: String,
    pub targets: Vec<PackageTarget>,
    pub identifier: String,
    pub publisher: String,
    pub homepage: Option<String>,
    pub license: String,
    pub description: String,
    pub icons: HashMap<String, String>,
    pub resources: Vec<String>,
    pub bin: Option<String>,
}

impl Default for PackageConfig {
    fn default() -> Self {
        Self {
            name: "cortex-ide".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            targets: vec![PackageTarget::default()],
            identifier: "com.cortexfoundation.cortex-ide".to_string(),
            publisher: "Cortex Foundation".to_string(),
            homepage: Some("https://cortex.foundation".to_string()),
            license: "MIT".to_string(),
            description: String::new(),
            icons: HashMap::new(),
            resources: Vec::new(),
            bin: None,
        }
    }
}

impl PackageConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    pub fn with_version(mut self, version: impl Into<String>) -> Self {
        self.version = version.into();
        self
    }

    pub fn add_target(mut self, target: PackageTarget) -> Self {
        if !self.targets.contains(&target) {
            self.targets.push(target);
        }
        self
    }

    pub fn with_identifier(mut self, id: impl Into<String>) -> Self {
        self.identifier = id.into();
        self
    }

    pub fn add_icon(mut self, size: impl Into<String>, path: impl Into<String>) -> Self {
        self.icons.insert(size.into(), path.into());
        self
    }

    pub fn add_resource(mut self, path: impl Into<String>) -> Self {
        self.resources.push(path.into());
        self
    }

    pub fn target_count(&self) -> usize {
        self.targets.len()
    }

    pub fn has_target(&self, target: PackageTarget) -> bool {
        self.targets.contains(&target)
    }

    pub fn linux_targets(&self) -> Vec<&PackageTarget> {
        self.targets.iter().filter(|t| t.is_linux()).collect()
    }

    pub fn macos_targets(&self) -> Vec<&PackageTarget> {
        self.targets.iter().filter(|t| t.is_macos()).collect()
    }

    pub fn windows_targets(&self) -> Vec<&PackageTarget> {
        self.targets.iter().filter(|t| t.is_windows()).collect()
    }
}

/// Packaging state for build process
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackagingState {
    pub current_target: Option<PackageTarget>,
    pub progress: f32,
    pub output_path: Option<String>,
    pub started_at: Option<u64>,
    pub completed_at: Option<u64>,
    pub error: Option<String>,
}

impl Default for PackagingState {
    fn default() -> Self {
        Self::new()
    }
}

impl PackagingState {
    pub fn new() -> Self {
        Self {
            current_target: None,
            progress: 0.0,
            output_path: None,
            started_at: None,
            completed_at: None,
            error: None,
        }
    }

    pub fn start(mut self, target: PackageTarget) -> Self {
        self.current_target = Some(target);
        self.progress = 0.0;
        self.started_at = Some(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0),
        );
        self.error = None;
        self
    }

    pub fn update_progress(mut self, progress: f32) -> Self {
        self.progress = progress.clamp(0.0, 1.0);
        self
    }

    pub fn complete(mut self, output_path: impl Into<String>) -> Self {
        self.progress = 1.0;
        self.output_path = Some(output_path.into());
        self.completed_at = Some(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0),
        );
        self
    }

    pub fn fail(mut self, error: impl Into<String>) -> Self {
        self.error = Some(error.into());
        self
    }

    pub fn is_running(&self) -> bool {
        self.started_at.is_some() && self.completed_at.is_none() && self.error.is_none()
    }

    pub fn is_complete(&self) -> bool {
        self.completed_at.is_some() && self.error.is_none()
    }

    pub fn failed(&self) -> bool {
        self.error.is_some()
    }

    pub fn duration_secs(&self) -> Option<u64> {
        match (self.started_at, self.completed_at) {
            (Some(start), Some(end)) => Some(end.saturating_sub(start)),
            (Some(start), None) => {
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                Some(now.saturating_sub(start))
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_package_target_platform_detection() {
        assert!(PackageTarget::Linux.is_linux());
        assert!(PackageTarget::Macos.is_macos());
        assert!(PackageTarget::Windows.is_windows());
    }

    #[test]
    fn test_package_target_display_name() {
        assert_eq!(
            PackageTarget::LinuxAppImage.display_name(),
            "Linux AppImage"
        );
        assert_eq!(
            PackageTarget::MacosAppleSilicon.display_name(),
            "macOS Apple Silicon"
        );
        assert_eq!(PackageTarget::WindowsMsi.display_name(), "Windows MSI");
    }

    #[test]
    fn test_package_target_extension() {
        assert_eq!(PackageTarget::LinuxAppImage.extension(), "AppImage");
        assert_eq!(PackageTarget::Macos.extension(), "dmg");
        assert_eq!(PackageTarget::Windows.extension(), "exe");
        assert_eq!(PackageTarget::WindowsMsi.extension(), "msi");
    }

    #[test]
    fn test_package_config_creation() {
        let config = PackageConfig::new();
        assert_eq!(config.name, "cortex-ide");
        assert!(!config.targets.is_empty());
        assert!(!config.identifier.is_empty());
    }

    #[test]
    fn test_package_config_builders() {
        let config = PackageConfig::new()
            .with_name("test-app")
            .with_version("2.0.0")
            .with_identifier("com.test.app")
            .add_target(PackageTarget::LinuxAppImage)
            .add_target(PackageTarget::Windows)
            .add_icon("256", "icon.png")
            .add_resource("assets/");

        assert_eq!(config.name, "test-app");
        assert_eq!(config.version, "2.0.0");
        assert_eq!(config.target_count(), 3);
        assert!(config.has_target(PackageTarget::LinuxAppImage));
        assert!(config.has_target(PackageTarget::Windows));
    }

    #[test]
    fn test_package_config_target_filtering() {
        let config = PackageConfig::new()
            .add_target(PackageTarget::LinuxDeb)
            .add_target(PackageTarget::MacosIntel)
            .add_target(PackageTarget::WindowsMsi);

        assert_eq!(
            config.linux_targets().len(),
            config.targets.iter().filter(|t| t.is_linux()).count()
        );
        assert_eq!(
            config.macos_targets().len(),
            config.targets.iter().filter(|t| t.is_macos()).count()
        );
        assert_eq!(
            config.windows_targets().len(),
            config.targets.iter().filter(|t| t.is_windows()).count()
        );
    }

    #[test]
    fn test_packaging_state_workflow() {
        let state = PackagingState::new()
            .start(PackageTarget::LinuxAppImage)
            .update_progress(0.5);

        assert!(state.is_running());
        assert!(!state.is_complete());
        assert!(!state.failed());
        assert_eq!(state.progress, 0.5);
    }

    #[test]
    fn test_packaging_state_completion() {
        let state = PackagingState::new()
            .start(PackageTarget::Windows)
            .update_progress(0.75)
            .complete("/output/cortex-ide.exe");

        assert!(state.is_complete());
        assert!(!state.is_running());
        assert_eq!(state.progress, 1.0);
        assert!(state.duration_secs().is_some());
    }

    #[test]
    fn test_packaging_state_failure() {
        let state = PackagingState::new()
            .start(PackageTarget::Macos)
            .update_progress(0.3)
            .fail("Build failed: missing dependency");

        assert!(state.failed());
        assert!(!state.is_complete());
        assert!(state.error.is_some());
    }

    #[test]
    fn test_packaging_state_progress_clamp() {
        let state = PackagingState::new().update_progress(-0.5);
        assert_eq!(state.progress, 0.0);

        let state = PackagingState::new().update_progress(1.5);
        assert_eq!(state.progress, 1.0);
    }
}
