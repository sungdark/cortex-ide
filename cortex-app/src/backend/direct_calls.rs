//! Direct calls module
//!
//! Provides synchronous and asynchronous backend call interfaces.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;

/// Error type for direct calls
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DirectCallError {
    pub code: String,
    pub message: String,
    pub details: HashMap<String, String>,
}

impl Default for DirectCallError {
    fn default() -> Self {
        Self {
            code: String::new(),
            message: String::new(),
            details: HashMap::new(),
        }
    }
}

impl DirectCallError {
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
            details: HashMap::new(),
        }
    }

    pub fn with_detail(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.details.insert(key.into(), value.into());
        self
    }

    pub fn not_found(resource: impl Into<String>) -> Self {
        Self::new(
            "NOT_FOUND",
            format!("Resource not found: {}", resource.into()),
        )
    }

    pub fn permission_denied(action: impl Into<String>) -> Self {
        Self::new(
            "PERMISSION_DENIED",
            format!("Permission denied for: {}", action.into()),
        )
    }

    pub fn invalid_input(field: impl Into<String>) -> Self {
        Self::new(
            "INVALID_INPUT",
            format!("Invalid input for field: {}", field.into()),
        )
    }

    pub fn internal(msg: impl Into<String>) -> Self {
        Self::new("INTERNAL_ERROR", msg)
    }
}

impl std::fmt::Display for DirectCallError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}] {}", self.code, self.message)
    }
}

impl std::error::Error for DirectCallError {}

/// Result type for backend calls
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CallResult<T> {
    Success(T),
    Error(DirectCallError),
}

impl<T> Default for CallResult<T>
where
    T: Default,
{
    fn default() -> Self {
        Self::Success(T::default())
    }
}

impl<T> CallResult<T> {
    pub fn success(value: T) -> Self {
        Self::Success(value)
    }

    pub fn error(err: DirectCallError) -> Self {
        Self::Error(err)
    }

    pub fn is_success(&self) -> bool {
        matches!(self, Self::Success(_))
    }

    pub fn is_error(&self) -> bool {
        matches!(self, Self::Error(_))
    }

    pub fn ok(self) -> Result<T, DirectCallError> {
        match self {
            Self::Success(v) => Ok(v),
            Self::Error(e) => Err(e),
        }
    }

    pub fn unwrap(self) -> T {
        match self {
            Self::Success(v) => v,
            Self::Error(e) => panic!("called unwrap on error: {}", e),
        }
    }

    pub fn unwrap_or(self, default: T) -> T {
        match self {
            Self::Success(v) => v,
            Self::Error(_) => default,
        }
    }

    pub fn map<U, F: FnOnce(T) -> U>(self, f: F) -> CallResult<U> {
        match self {
            Self::Success(v) => CallResult::Success(f(v)),
            Self::Error(e) => CallResult::Error(e),
        }
    }

    pub fn error_ref(&self) -> Option<&DirectCallError> {
        match self {
            Self::Error(e) => Some(e),
            Self::Success(_) => None,
        }
    }
}

/// Trait for synchronous direct calls
pub trait DirectCall: Send + Sync {
    /// Call name
    fn name(&self) -> &str;

    /// Execute a synchronous call
    fn call(&self, params: HashMap<String, serde_json::Value>) -> CallResult<serde_json::Value>;

    /// Execute an asynchronous call
    fn call_async(
        &self,
        params: HashMap<String, serde_json::Value>,
    ) -> Pin<Box<dyn Future<Output = CallResult<serde_json::Value>> + Send + '_>> {
        let result = self.call(params);
        Box::pin(async move { result })
    }
}

/// Backend interface for unified API surface
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackendInterface {
    pub version: String,
    pub calls: Vec<String>,
    pub capabilities: HashMap<String, bool>,
}

impl Default for BackendInterface {
    fn default() -> Self {
        Self::new()
    }
}

impl BackendInterface {
    pub fn new() -> Self {
        Self {
            version: env!("CARGO_PKG_VERSION").to_string(),
            calls: Vec::new(),
            capabilities: HashMap::new(),
        }
    }

    pub fn with_version(mut self, version: impl Into<String>) -> Self {
        self.version = version.into();
        self
    }

    pub fn register_call(&mut self, name: impl Into<String>) {
        self.calls.push(name.into());
    }

    pub fn add_capability(&mut self, name: impl Into<String>, enabled: bool) {
        self.capabilities.insert(name.into(), enabled);
    }

    pub fn has_call(&self, name: &str) -> bool {
        self.calls.iter().any(|c| c == name)
    }

    pub fn has_capability(&self, name: &str) -> bool {
        self.capabilities.get(name).copied().unwrap_or(false)
    }

    pub fn call_count(&self) -> usize {
        self.calls.len()
    }

    pub fn capability_count(&self) -> usize {
        self.capabilities.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_call_result_success() {
        let result: CallResult<i32> = CallResult::success(42);
        assert!(result.is_success());
        assert!(!result.is_error());
        assert_eq!(result.ok().unwrap(), 42);
    }

    #[test]
    fn test_call_result_error() {
        let result: CallResult<i32> = CallResult::error(DirectCallError::not_found("test"));
        assert!(result.is_error());
        assert!(!result.is_success());
        assert!(result.ok().is_err());
    }

    #[test]
    fn test_call_result_map() {
        let result: CallResult<i32> = CallResult::success(42);
        let mapped = result.map(|v| v * 2);
        assert_eq!(mapped.ok().unwrap(), 84);
    }

    #[test]
    fn test_call_result_unwrap_or() {
        let success: CallResult<i32> = CallResult::success(42);
        assert_eq!(success.unwrap_or(0), 42);

        let error: CallResult<i32> = CallResult::error(DirectCallError::internal("fail"));
        assert_eq!(error.unwrap_or(99), 99);
    }

    #[test]
    fn test_direct_call_error_creation() {
        let err = DirectCallError::new("TEST", "Test error");
        assert_eq!(err.code, "TEST");
        assert_eq!(err.message, "Test error");
    }

    #[test]
    fn test_direct_call_error_helpers() {
        let not_found = DirectCallError::not_found("file.txt");
        assert_eq!(not_found.code, "NOT_FOUND");

        let denied = DirectCallError::permission_denied("read");
        assert_eq!(denied.code, "PERMISSION_DENIED");

        let invalid = DirectCallError::invalid_input("name");
        assert_eq!(invalid.code, "INVALID_INPUT");

        let internal = DirectCallError::internal("oops");
        assert_eq!(internal.code, "INTERNAL_ERROR");
    }

    #[test]
    fn test_direct_call_error_with_detail() {
        let err = DirectCallError::new("TEST", "Test").with_detail("field", "value");
        assert_eq!(err.details.get("field"), Some(&"value".to_string()));
    }

    #[test]
    fn test_backend_interface_creation() {
        let iface = BackendInterface::new();
        assert!(!iface.version.is_empty());
        assert!(iface.calls.is_empty());
        assert!(iface.capabilities.is_empty());
    }

    #[test]
    fn test_backend_interface_register_call() {
        let mut iface = BackendInterface::new();
        iface.register_call("test_call");
        assert!(iface.has_call("test_call"));
        assert_eq!(iface.call_count(), 1);
    }

    #[test]
    fn test_backend_interface_capabilities() {
        let mut iface = BackendInterface::new();
        iface.add_capability("streaming", true);
        iface.add_capability("debugging", false);

        assert!(iface.has_capability("streaming"));
        assert!(!iface.has_capability("debugging"));
        assert!(!iface.has_capability("nonexistent"));
        assert_eq!(iface.capability_count(), 2);
    }
}
