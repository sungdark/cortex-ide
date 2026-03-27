//! Permission system for extensions
//!
//! Provides fine-grained permission control with request, grant, and revoke operations.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

/// Permission types that extensions can request
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Permission {
    /// File system read access
    FileSystemRead,
    /// File system write access
    FileSystemWrite,
    /// Network access (HTTP requests)
    Network,
    /// Execute processes/commands
    Process,
    /// Clipboard read/write
    Clipboard,
    /// Open external links
    OpenExternal,
    /// Access to terminal
    Terminal,
    /// Access to Git operations
    Git,
    /// Access to debugger
    Debug,
    /// Access to LSP
    LanguageServer,
    /// Access to workspace settings
    Settings,
    /// Access to editor content
    Editor,
    /// Access to AI features
    AI,
    /// Notification/send alerts
    Notifications,
}

impl Permission {
    /// Get human-readable name for the permission
    pub fn name(&self) -> &'static str {
        match self {
            Permission::FileSystemRead => "File System (Read)",
            Permission::FileSystemWrite => "File System (Write)",
            Permission::Network => "Network",
            Permission::Process => "Process Execution",
            Permission::Clipboard => "Clipboard",
            Permission::OpenExternal => "Open External",
            Permission::Terminal => "Terminal",
            Permission::Git => "Git",
            Permission::Debug => "Debugger",
            Permission::LanguageServer => "Language Server",
            Permission::Settings => "Settings",
            Permission::Editor => "Editor",
            Permission::AI => "AI",
            Permission::Notifications => "Notifications",
        }
    }

    /// Get the default scope for this permission
    pub fn default_scope(&self) -> PermissionScope {
        match self {
            Permission::FileSystemRead | Permission::FileSystemWrite => PermissionScope::Workspace,
            Permission::Network => PermissionScope::Restricted,
            Permission::Process => PermissionScope::Restricted,
            _ => PermissionScope::Full,
        }
    }
}

/// Scope of permission access
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PermissionScope {
    /// Full access
    Full,
    /// Limited to current workspace
    Workspace,
    /// Restricted with user approval for each action
    Restricted,
    /// Custom paths/patterns
    Custom(Vec<String>),
}

impl Default for PermissionScope {
    fn default() -> Self {
        Self::Workspace
    }
}

/// A granted permission with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionGrant {
    /// Permission that was granted
    pub permission: Permission,
    /// Scope of the grant
    pub scope: PermissionScope,
    /// Extension that requested this permission
    pub extension_id: String,
    /// Timestamp when granted
    pub granted_at: u64,
    /// Optional expiration time (epoch seconds)
    pub expires_at: Option<u64>,
    /// Whether user explicitly approved or it was auto-granted
    pub is_explicit: bool,
}

impl PermissionGrant {
    /// Create a new permission grant
    pub fn new(
        permission: Permission,
        scope: PermissionScope,
        extension_id: impl Into<String>,
    ) -> Self {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        Self {
            permission,
            scope,
            extension_id: extension_id.into(),
            granted_at: now,
            expires_at: None,
            is_explicit: true,
        }
    }

    /// Create an auto-granted permission (for trusted extensions)
    pub fn auto_granted(
        permission: Permission,
        scope: PermissionScope,
        extension_id: impl Into<String>,
    ) -> Self {
        let mut grant = Self::new(permission, scope, extension_id);
        grant.is_explicit = false;
        grant
    }

    /// Set an expiration time
    pub fn with_expiration(mut self, seconds: u64) -> Self {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        self.expires_at = Some(now + seconds);
        self
    }

    /// Check if this grant is still valid
    pub fn is_valid(&self) -> bool {
        if let Some(expires) = self.expires_at {
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            now < expires
        } else {
            true
        }
    }
}

/// Permission request from an extension
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionRequest {
    /// Extension requesting the permission
    pub extension_id: String,
    /// Permission being requested
    pub permission: Permission,
    /// Requested scope
    pub scope: PermissionScope,
    /// Reason for needing this permission
    pub reason: Option<String>,
}

impl PermissionRequest {
    pub fn new(
        extension_id: impl Into<String>,
        permission: Permission,
        scope: PermissionScope,
    ) -> Self {
        Self {
            extension_id: extension_id.into(),
            permission,
            scope,
            reason: None,
        }
    }

    pub fn with_reason(mut self, reason: impl Into<String>) -> Self {
        self.reason = Some(reason.into());
        self
    }
}

/// Global permission state manager
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionState {
    /// All granted permissions (keyed by "extension_id:permission_name")
    pub grants: HashMap<String, PermissionGrant>,
    /// Pending requests awaiting user approval
    pub pending_requests: Vec<PermissionRequest>,
    /// Extensions that are fully trusted (auto-grant all)
    pub trusted_extensions: Vec<String>,
}

impl Default for PermissionState {
    fn default() -> Self {
        Self::new()
    }
}

impl PermissionState {
    /// Create a new empty permission state
    pub fn new() -> Self {
        Self {
            grants: HashMap::new(),
            pending_requests: Vec::new(),
            trusted_extensions: Vec::new(),
        }
    }

    /// Generate a key for the grants map
    fn grant_key(extension_id: &str, permission: &Permission) -> String {
        format!("{}:{:?}", extension_id, permission)
    }

    /// Check if an extension is trusted
    pub fn is_trusted(&self, extension_id: &str) -> bool {
        self.trusted_extensions.contains(&extension_id.to_string())
    }

    /// Trust an extension
    pub fn trust_extension(&mut self, extension_id: impl Into<String>) {
        let id = extension_id.into();
        if !self.trusted_extensions.contains(&id) {
            self.trusted_extensions.push(id);
        }
    }

    /// Untrust an extension
    pub fn untrust_extension(&mut self, extension_id: &str) {
        self.trusted_extensions.retain(|id| id != extension_id);
    }

    /// Request a permission for an extension
    pub fn request(&mut self, req: PermissionRequest) -> PermissionRequestResult {
        if self.is_trusted(&req.extension_id) {
            self.grant(req.extension_id.clone(), req.permission, req.scope, false);
            PermissionRequestResult::AutoGranted
        } else if self.has_permission(&req.extension_id, &req.permission) {
            PermissionRequestResult::AlreadyGranted
        } else {
            self.pending_requests.push(req);
            PermissionRequestResult::PendingApproval
        }
    }

    /// Grant a permission
    pub fn grant(
        &mut self,
        extension_id: impl Into<String>,
        permission: Permission,
        scope: PermissionScope,
        explicit: bool,
    ) {
        let ext_id: String = extension_id.into();
        let key = Self::grant_key(&ext_id, &permission);
        let grant = if explicit {
            PermissionGrant::new(permission, scope, ext_id)
        } else {
            PermissionGrant::auto_granted(permission, scope, ext_id)
        };
        self.grants.insert(key, grant);
    }

    /// Revoke a permission
    pub fn revoke(&mut self, extension_id: &str, permission: &Permission) -> bool {
        let key = Self::grant_key(extension_id, permission);
        self.grants.remove(&key).is_some()
    }

    /// Revoke all permissions for an extension
    pub fn revoke_all(&mut self, extension_id: &str) {
        self.grants
            .retain(|_, grant| grant.extension_id != extension_id);
        self.trusted_extensions.retain(|id| id != extension_id);
    }

    /// Check if an extension has a specific permission
    pub fn has_permission(&self, extension_id: &str, permission: &Permission) -> bool {
        if self.is_trusted(extension_id) {
            return true;
        }

        let key = Self::grant_key(extension_id, permission);
        if let Some(grant) = self.grants.get(&key) {
            grant.is_valid()
        } else {
            false
        }
    }

    /// Get a specific grant
    pub fn get_grant(
        &self,
        extension_id: &str,
        permission: &Permission,
    ) -> Option<&PermissionGrant> {
        let key = Self::grant_key(extension_id, permission);
        self.grants.get(&key)
    }

    /// Get all grants for an extension
    pub fn grants_for_extension(&self, extension_id: &str) -> Vec<&PermissionGrant> {
        self.grants
            .values()
            .filter(|g| g.extension_id == extension_id)
            .collect()
    }

    /// Get the next pending request
    pub fn next_pending(&mut self) -> Option<PermissionRequest> {
        self.pending_requests.pop()
    }

    /// Approve a pending request
    pub fn approve(&mut self, request: &PermissionRequest) {
        self.grant(
            request.extension_id.clone(),
            request.permission,
            request.scope.clone(),
            true,
        );
    }

    /// Deny a pending request
    pub fn deny(&mut self, request: &PermissionRequest) {
        self.pending_requests.retain(|r| {
            r.extension_id != request.extension_id || r.permission != request.permission
        });
    }

    /// Clean up expired grants
    pub fn cleanup_expired(&mut self) {
        self.grants.retain(|_, grant| grant.is_valid());
    }
}

/// Result of a permission request
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PermissionRequestResult {
    /// Permission was auto-granted (trusted extension)
    AutoGranted,
    /// Permission was already granted
    AlreadyGranted,
    /// Request is pending user approval
    PendingApproval,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_permission_names() {
        assert_eq!(Permission::FileSystemRead.name(), "File System (Read)");
        assert_eq!(Permission::Network.name(), "Network");
        assert_eq!(Permission::AI.name(), "AI");
    }

    #[test]
    fn test_permission_grant_creation() {
        let grant = PermissionGrant::new(
            Permission::FileSystemRead,
            PermissionScope::Workspace,
            "test.ext",
        );

        assert_eq!(grant.permission, Permission::FileSystemRead);
        assert_eq!(grant.extension_id, "test.ext");
        assert!(grant.is_explicit);
        assert!(grant.is_valid());
    }

    #[test]
    fn test_permission_grant_with_expiration() {
        let grant =
            PermissionGrant::new(Permission::Network, PermissionScope::Restricted, "test.ext")
                .with_expiration(3600);

        assert!(grant.expires_at.is_some());
        assert!(grant.is_valid());
    }

    #[test]
    fn test_permission_state_grant() {
        let mut state = PermissionState::new();
        state.grant(
            "test.ext",
            Permission::FileSystemRead,
            PermissionScope::Workspace,
            true,
        );

        assert!(state.has_permission("test.ext", &Permission::FileSystemRead));
        assert!(!state.has_permission("test.ext", &Permission::FileSystemWrite));
    }

    #[test]
    fn test_permission_state_revoke() {
        let mut state = PermissionState::new();
        state.grant(
            "test.ext",
            Permission::FileSystemRead,
            PermissionScope::Workspace,
            true,
        );

        assert!(state.revoke("test.ext", &Permission::FileSystemRead));
        assert!(!state.has_permission("test.ext", &Permission::FileSystemRead));
    }

    #[test]
    fn test_permission_state_trusted() {
        let mut state = PermissionState::new();
        state.trust_extension("trusted.ext");

        assert!(state.is_trusted("trusted.ext"));
        assert!(state.has_permission("trusted.ext", &Permission::FileSystemRead));
        assert!(state.has_permission("trusted.ext", &Permission::Network));
    }

    #[test]
    fn test_permission_state_request() {
        let mut state = PermissionState::new();

        let request = PermissionRequest::new(
            "test.ext",
            Permission::FileSystemRead,
            PermissionScope::Workspace,
        );
        let result = state.request(request);

        assert_eq!(result, PermissionRequestResult::PendingApproval);
        assert_eq!(state.pending_requests.len(), 1);
    }

    #[test]
    fn test_permission_state_request_trusted() {
        let mut state = PermissionState::new();
        state.trust_extension("trusted.ext");

        let request = PermissionRequest::new(
            "trusted.ext",
            Permission::FileSystemRead,
            PermissionScope::Workspace,
        );
        let result = state.request(request);

        assert_eq!(result, PermissionRequestResult::AutoGranted);
        assert!(state.has_permission("trusted.ext", &Permission::FileSystemRead));
    }

    #[test]
    fn test_permission_state_approve_deny() {
        let mut state = PermissionState::new();

        let request = PermissionRequest::new(
            "test.ext",
            Permission::FileSystemRead,
            PermissionScope::Workspace,
        );
        state.request(request.clone());

        state.approve(&request);
        assert!(state.has_permission("test.ext", &Permission::FileSystemRead));
    }

    #[test]
    fn test_permission_state_revoke_all() {
        let mut state = PermissionState::new();
        state.grant(
            "test.ext",
            Permission::FileSystemRead,
            PermissionScope::Workspace,
            true,
        );
        state.grant(
            "test.ext",
            Permission::Network,
            PermissionScope::Restricted,
            true,
        );

        state.revoke_all("test.ext");

        assert!(!state.has_permission("test.ext", &Permission::FileSystemRead));
        assert!(!state.has_permission("test.ext", &Permission::Network));
    }

    #[test]
    fn test_permission_scope_default() {
        assert_eq!(
            Permission::FileSystemRead.default_scope(),
            PermissionScope::Workspace
        );
        assert_eq!(
            Permission::Network.default_scope(),
            PermissionScope::Restricted
        );
        assert_eq!(Permission::Editor.default_scope(), PermissionScope::Full);
    }

    #[test]
    fn test_permission_state_grants_for_extension() {
        let mut state = PermissionState::new();
        state.grant(
            "ext1",
            Permission::FileSystemRead,
            PermissionScope::Workspace,
            true,
        );
        state.grant(
            "ext1",
            Permission::Network,
            PermissionScope::Restricted,
            true,
        );
        state.grant(
            "ext2",
            Permission::FileSystemRead,
            PermissionScope::Workspace,
            true,
        );

        let grants = state.grants_for_extension("ext1");
        assert_eq!(grants.len(), 2);
    }
}
