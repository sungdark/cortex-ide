//! Crash report module
//!
//! Provides crash reporting and privacy settings.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Crash report data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrashReport {
    pub id: String,
    pub app_version: String,
    pub platform: String,
    pub timestamp: u64,
    pub stack_trace: String,
    pub logs: Vec<String>,
    pub system_info: SystemInfo,
    pub crash_type: CrashType,
    pub custom_data: HashMap<String, String>,
}

impl Default for CrashReport {
    fn default() -> Self {
        Self::new()
    }
}

impl CrashReport {
    pub fn new() -> Self {
        Self {
            id: Self::generate_id(),
            app_version: env!("CARGO_PKG_VERSION").to_string(),
            platform: Self::detect_platform(),
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0),
            stack_trace: String::new(),
            logs: Vec::new(),
            system_info: SystemInfo::default(),
            crash_type: CrashType::Unknown,
            custom_data: HashMap::new(),
        }
    }

    fn generate_id() -> String {
        use std::sync::atomic::{AtomicU64, Ordering};
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let count = COUNTER.fetch_add(1, Ordering::Relaxed);
        format!("crash_{}", count)
    }

    fn detect_platform() -> String {
        format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH)
    }

    pub fn with_stack_trace(mut self, trace: impl Into<String>) -> Self {
        self.stack_trace = trace.into();
        self
    }

    pub fn add_log(mut self, log: impl Into<String>) -> Self {
        self.logs.push(log.into());
        self
    }

    pub fn with_crash_type(mut self, crash_type: CrashType) -> Self {
        self.crash_type = crash_type;
        self
    }

    pub fn add_custom_data(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.custom_data.insert(key.into(), value.into());
        self
    }

    pub fn log_count(&self) -> usize {
        self.logs.len()
    }

    pub fn custom_data_count(&self) -> usize {
        self.custom_data.len()
    }

    pub fn has_stack_trace(&self) -> bool {
        !self.stack_trace.is_empty()
    }
}

/// Crash type classification
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CrashType {
    Panic,
    Segfault,
    Abort,
    StackOverflow,
    OutOfMemory,
    AssertionFailure,
    Unknown,
}

impl Default for CrashType {
    fn default() -> Self {
        Self::Unknown
    }
}

impl CrashType {
    pub fn display_name(&self) -> &'static str {
        match self {
            Self::Panic => "Panic",
            Self::Segfault => "Segmentation Fault",
            Self::Abort => "Abort",
            Self::StackOverflow => "Stack Overflow",
            Self::OutOfMemory => "Out of Memory",
            Self::AssertionFailure => "Assertion Failure",
            Self::Unknown => "Unknown",
        }
    }

    pub fn severity(&self) -> u8 {
        match self {
            Self::Panic => 2,
            Self::Segfault => 4,
            Self::Abort => 3,
            Self::StackOverflow => 3,
            Self::OutOfMemory => 4,
            Self::AssertionFailure => 2,
            Self::Unknown => 1,
        }
    }

    pub fn is_recoverable(&self) -> bool {
        matches!(self, Self::Panic | Self::AssertionFailure)
    }
}

/// System information for crash reports
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemInfo {
    pub os_name: String,
    pub os_version: String,
    pub architecture: String,
    pub cpu_count: usize,
    pub total_memory_mb: u64,
    pub free_memory_mb: u64,
    pub gpu_info: Option<String>,
}

impl Default for SystemInfo {
    fn default() -> Self {
        Self {
            os_name: std::env::consts::OS.to_string(),
            os_version: String::new(),
            architecture: std::env::consts::ARCH.to_string(),
            cpu_count: num_cpus::get(),
            total_memory_mb: 0,
            free_memory_mb: 0,
            gpu_info: None,
        }
    }
}

impl SystemInfo {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_os_version(mut self, version: impl Into<String>) -> Self {
        self.os_version = version.into();
        self
    }

    pub fn with_memory(mut self, total_mb: u64, free_mb: u64) -> Self {
        self.total_memory_mb = total_mb;
        self.free_memory_mb = free_mb;
        self
    }

    pub fn with_gpu(mut self, gpu: impl Into<String>) -> Self {
        self.gpu_info = Some(gpu.into());
        self
    }

    pub fn has_gpu_info(&self) -> bool {
        self.gpu_info.is_some()
    }
}

/// Privacy settings for crash reporting
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrivacySettings {
    pub send_crash_reports: bool,
    pub send_usage_data: bool,
    pub send_system_info: bool,
    pub send_logs: bool,
    pub send_stack_traces: bool,
    pub custom_exclusions: Vec<String>,
}

impl Default for PrivacySettings {
    fn default() -> Self {
        Self {
            send_crash_reports: true,
            send_usage_data: false,
            send_system_info: true,
            send_logs: true,
            send_stack_traces: true,
            custom_exclusions: Vec::new(),
        }
    }
}

impl PrivacySettings {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn disable_all() -> Self {
        Self {
            send_crash_reports: false,
            send_usage_data: false,
            send_system_info: false,
            send_logs: false,
            send_stack_traces: false,
            custom_exclusions: Vec::new(),
        }
    }

    pub fn enable_all() -> Self {
        Self {
            send_crash_reports: true,
            send_usage_data: true,
            send_system_info: true,
            send_logs: true,
            send_stack_traces: true,
            custom_exclusions: Vec::new(),
        }
    }

    pub fn with_crash_reports(mut self, enabled: bool) -> Self {
        self.send_crash_reports = enabled;
        self
    }

    pub fn with_usage_data(mut self, enabled: bool) -> Self {
        self.send_usage_data = enabled;
        self
    }

    pub fn add_exclusion(mut self, key: impl Into<String>) -> Self {
        self.custom_exclusions.push(key.into());
        self
    }

    pub fn is_excluded(&self, key: &str) -> bool {
        self.custom_exclusions.iter().any(|e| e == key)
    }

    pub fn can_send_report(&self) -> bool {
        self.send_crash_reports
    }

    pub fn should_send_system_info(&self) -> bool {
        self.send_crash_reports && self.send_system_info
    }

    pub fn should_send_logs(&self) -> bool {
        self.send_crash_reports && self.send_logs
    }

    pub fn should_send_stack_trace(&self) -> bool {
        self.send_crash_reports && self.send_stack_traces
    }
}

/// Crash reporter for sending reports
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrashReporter {
    pub endpoint: Option<String>,
    pub privacy: PrivacySettings,
    pub pending_reports: Vec<String>,
    pub last_sent: Option<u64>,
    pub enabled: bool,
}

impl Default for CrashReporter {
    fn default() -> Self {
        Self::new()
    }
}

impl CrashReporter {
    pub fn new() -> Self {
        Self {
            endpoint: None,
            privacy: PrivacySettings::default(),
            pending_reports: Vec::new(),
            last_sent: None,
            enabled: true,
        }
    }

    pub fn with_endpoint(mut self, endpoint: impl Into<String>) -> Self {
        self.endpoint = Some(endpoint.into());
        self
    }

    pub fn with_privacy(mut self, privacy: PrivacySettings) -> Self {
        self.privacy = privacy;
        self
    }

    pub fn enable(mut self) -> Self {
        self.enabled = true;
        self
    }

    pub fn disable(mut self) -> Self {
        self.enabled = false;
        self
    }

    pub fn queue_report(&mut self, report: &CrashReport) -> bool {
        if self.enabled && self.privacy.can_send_report() {
            self.pending_reports.push(report.id.clone());
            true
        } else {
            false
        }
    }

    pub fn clear_pending(&mut self) {
        self.pending_reports.clear();
    }

    pub fn pending_count(&self) -> usize {
        self.pending_reports.len()
    }

    pub fn has_endpoint(&self) -> bool {
        self.endpoint.is_some()
    }

    pub fn is_configured(&self) -> bool {
        self.enabled && self.has_endpoint()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_crash_report_creation() {
        let report = CrashReport::new();
        assert!(!report.id.is_empty());
        assert!(!report.app_version.is_empty());
        assert!(!report.platform.is_empty());
    }

    #[test]
    fn test_crash_report_builders() {
        let report = CrashReport::new()
            .with_stack_trace("at main.rs:42")
            .with_crash_type(CrashType::Panic)
            .add_log("Error occurred")
            .add_custom_data("user_action", "clicked_button");

        assert!(report.has_stack_trace());
        assert_eq!(report.log_count(), 1);
        assert_eq!(report.custom_data_count(), 1);
        assert_eq!(report.crash_type, CrashType::Panic);
    }

    #[test]
    fn test_crash_type_severity() {
        assert!(CrashType::Segfault.severity() > CrashType::Panic.severity());
        assert!(CrashType::OutOfMemory.severity() >= CrashType::Abort.severity());
    }

    #[test]
    fn test_crash_type_recoverable() {
        assert!(CrashType::Panic.is_recoverable());
        assert!(CrashType::AssertionFailure.is_recoverable());
        assert!(!CrashType::Segfault.is_recoverable());
    }

    #[test]
    fn test_system_info_creation() {
        let info = SystemInfo::new()
            .with_os_version("22.04")
            .with_memory(16384, 8192);

        assert!(!info.os_name.is_empty());
        assert!(!info.architecture.is_empty());
        assert!(info.cpu_count > 0);
        assert_eq!(info.total_memory_mb, 16384);
        assert_eq!(info.free_memory_mb, 8192);
    }

    #[test]
    fn test_privacy_settings_default() {
        let privacy = PrivacySettings::default();

        assert!(privacy.send_crash_reports);
        assert!(!privacy.send_usage_data);
        assert!(privacy.send_system_info);
        assert!(privacy.send_logs);
        assert!(privacy.send_stack_traces);
    }

    #[test]
    fn test_privacy_settings_presets() {
        let disabled = PrivacySettings::disable_all();
        assert!(!disabled.send_crash_reports);
        assert!(!disabled.send_usage_data);

        let enabled = PrivacySettings::enable_all();
        assert!(enabled.send_crash_reports);
        assert!(enabled.send_usage_data);
    }

    #[test]
    fn test_privacy_settings_exclusions() {
        let privacy = PrivacySettings::new()
            .add_exclusion("sensitive_key");

        assert!(privacy.is_excluded("sensitive_key"));
        assert!(!privacy.is_excluded("other_key"));
    }

    #[test]
    fn test_privacy_settings_can_send() {
        let privacy = PrivacySettings::default();
        assert!(privacy.can_send_report());
        assert!(privacy.should_send_system_info());
        assert!(privacy.should_send_logs());
        assert!(privacy.should_send_stack_trace());

        let privacy = PrivacySettings::disable_all();
        assert!(!privacy.can_send_report());
    }

    #[test]
    fn test_crash_reporter_creation() {
        let reporter = CrashReporter::new();
        assert!(reporter.enabled);
        assert!(reporter.pending_reports.is_empty());
        assert!(!reporter.has_endpoint());
    }

    #[test]
    fn test_crash_reporter_queue() {
        let mut reporter = CrashReporter::new();
        let report = CrashReport::new();

        assert!(reporter.queue_report(&report));
        assert_eq!(reporter.pending_count(), 1);
    }

    #[test]
    fn test_crash_reporter_disabled() {
        let mut reporter = CrashReporter::new().disable();
        let report = CrashReport::new();

        assert!(!reporter.queue_report(&report));
        assert_eq!(reporter.pending_count(), 0);
    }

    #[test]
    fn test_crash_reporter_configuration() {
        let reporter = CrashReporter::new()
            .with_endpoint("https://crashes.cortex.foundation");

        assert!(reporter.has_endpoint());
        assert!(reporter.is_configured());

        let reporter = reporter.disable();
        assert!(!reporter.is_configured());
    }

    #[test]
    fn test_crash_reporter_clear() {
        let mut reporter = CrashReporter::new();
        reporter.queue_report(&CrashReport::new());
        reporter.queue_report(&CrashReport::new());

        assert_eq!(reporter.pending_count(), 2);
        reporter.clear_pending();
        assert_eq!(reporter.pending_count(), 0);
    }
}
