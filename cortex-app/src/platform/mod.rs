//! Platform module
//!
//! Provides platform-specific functionality including:
//! - Application packaging configuration
//! - Update management
//! - Crash reporting

pub mod crash_report;
pub mod packaging;
pub mod updates;

pub use crash_report::{CrashReport, CrashReporter, PrivacySettings};
pub use packaging::{PackageConfig, PackageTarget, PackagingState};
pub use updates::{UpdateChannel, UpdateInfo, UpdateState};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_module_exports() {
        let _config = PackageConfig::default();
        let _target = PackageTarget::Linux;
        let _state = PackagingState::default();

        let _channel = UpdateChannel::Stable;
        let _info = UpdateInfo::default();
        let _update_state = UpdateState::default();

        let _report = CrashReport::default();
        let _reporter = CrashReporter::default();
        let _privacy = PrivacySettings::default();
    }
}
