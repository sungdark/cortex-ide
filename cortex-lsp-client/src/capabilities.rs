use lsp_types::{ClientCapabilities, InitializeParams, ServerCapabilities};

pub fn build_client_capabilities() -> ClientCapabilities {
    ClientCapabilities::default()
}

#[allow(deprecated)]
pub fn build_initialize_params(root_uri: Option<lsp_types::Uri>) -> InitializeParams {
    InitializeParams {
        process_id: Some(std::process::id()),
        root_uri,
        root_path: None,
        initialization_options: None,
        capabilities: build_client_capabilities(),
        trace: None,
        workspace_folders: None,
        client_info: Some(lsp_types::ClientInfo {
            name: "cortex-ide".to_string(),
            version: Some(env!("CARGO_PKG_VERSION").to_string()),
        }),
        locale: None,
        work_done_progress_params: lsp_types::WorkDoneProgressParams {
            work_done_token: None,
        },
    }
}

#[derive(Debug, Clone)]
pub struct ServerCapabilitiesInfo {
    pub has_completion: bool,
    pub has_hover: bool,
    pub has_definition: bool,
    pub has_references: bool,
    pub has_rename: bool,
    pub has_code_action: bool,
    pub has_diagnostics: bool,
}

impl From<&ServerCapabilities> for ServerCapabilitiesInfo {
    fn from(capabilities: &ServerCapabilities) -> Self {
        Self {
            has_completion: capabilities.completion_provider.is_some(),
            has_hover: capabilities.hover_provider.is_some(),
            has_definition: capabilities.definition_provider.is_some(),
            has_references: capabilities.references_provider.is_some(),
            has_rename: capabilities.rename_provider.is_some(),
            has_code_action: capabilities.code_action_provider.is_some(),
            has_diagnostics: true,
        }
    }
}
