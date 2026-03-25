use crate::capabilities::{build_initialize_params, ServerCapabilitiesInfo};
use crate::transport::Transport;
use crate::types::{LspError, LspResult};
use lsp_types::{
    CompletionList, Hover, InitializeResult, Position, ServerCapabilities,
    TextDocumentIdentifier, TextDocumentItem, TextDocumentPositionParams, VersionedTextDocumentIdentifier,
};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::str::FromStr;
use std::sync::atomic::{AtomicU32, Ordering};
use tracing::{debug, info};
use url::Url;

pub struct LspClient {
    process: Option<Child>,
    transport: Option<Transport>,
    capabilities: Option<ServerCapabilities>,
    request_id: AtomicU32,
}

fn path_to_uri(path: &Path) -> LspResult<lsp_types::Uri> {
    let url = Url::from_file_path(path)
        .map_err(|_| LspError::Protocol(format!("Invalid path: {:?}", path)))?;
    let uri_str = url.as_str();
    lsp_types::Uri::from_str(uri_str)
        .map_err(|e| LspError::Protocol(format!("Invalid URI: {}", e)))
}

fn str_to_uri(uri_str: &str) -> LspResult<lsp_types::Uri> {
    lsp_types::Uri::from_str(uri_str)
        .map_err(|e| LspError::Protocol(format!("Invalid URI: {}", e)))
}

impl LspClient {
    pub fn new() -> Self {
        Self {
            process: None,
            transport: None,
            capabilities: None,
            request_id: AtomicU32::new(1),
        }
    }

    pub async fn start(command: &str, args: &[&str]) -> LspResult<Self> {
        let mut process = Command::new(command)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;

        let stdin = process.stdin.take().ok_or(LspError::NotRunning)?;
        let stdout = process.stdout.take().ok_or(LspError::NotRunning)?;

        let transport = Transport::new(stdin, stdout);

        Ok(Self {
            process: Some(process),
            transport: Some(transport),
            capabilities: None,
            request_id: AtomicU32::new(1),
        })
    }

    fn next_request_id(&self) -> u32 {
        self.request_id.fetch_add(1, Ordering::SeqCst)
    }

    pub async fn initialize(&mut self, root: &Path) -> LspResult<InitializeResult> {
        let root_uri = path_to_uri(root)?;

        let params = build_initialize_params(Some(root_uri));
        let params_value = serde_json::to_value(&params)?;

        let id = self.next_request_id();

        let transport = self.transport.as_mut().ok_or(LspError::NotRunning)?;
        transport.send_request(id, "initialize", params_value)?;

        let result: InitializeResult = transport.receive_response()?;

        self.capabilities = Some(result.capabilities.clone());

        self.initialized().await?;

        info!("LSP server initialized");

        Ok(result)
    }

    async fn initialized(&mut self) -> LspResult<()> {
        let transport = self.transport.as_mut().ok_or(LspError::NotRunning)?;

        transport.send_notification("initialized", serde_json::json!({}))?;

        debug!("Sent initialized notification");
        Ok(())
    }

    pub async fn open_document(&mut self, uri: &str, language_id: &str, text: &str) -> LspResult<()> {
        let transport = self.transport.as_mut().ok_or(LspError::NotRunning)?;

        let lsp_uri = str_to_uri(uri)?;

        let text_document = TextDocumentItem {
            uri: lsp_uri,
            language_id: language_id.to_string(),
            version: 1,
            text: text.to_string(),
        };

        let params = serde_json::json!({
            "textDocument": text_document
        });

        transport.send_notification("textDocument/didOpen", params)?;

        debug!("Opened document: {}", uri);
        Ok(())
    }

    pub async fn change_document(&mut self, uri: &str, version: i32, text: &str) -> LspResult<()> {
        let transport = self.transport.as_mut().ok_or(LspError::NotRunning)?;

        let lsp_uri = str_to_uri(uri)?;

        let text_document = VersionedTextDocumentIdentifier {
            uri: lsp_uri,
            version,
        };

        let params = serde_json::json!({
            "textDocument": text_document,
            "contentChanges": [{ "text": text }]
        });

        transport.send_notification("textDocument/didChange", params)?;

        debug!("Changed document: {}", uri);
        Ok(())
    }

    pub async fn completion(
        &mut self,
        uri: &str,
        position: Position,
    ) -> LspResult<Option<CompletionList>> {
        if !self.has_completion() {
            return Ok(None);
        }

        let lsp_uri = str_to_uri(uri)?;

        let text_document_position = TextDocumentPositionParams {
            text_document: TextDocumentIdentifier {
                uri: lsp_uri,
            },
            position,
        };

        let params = serde_json::json!({
            "textDocument": text_document_position.text_document,
            "position": text_document_position.position,
            "context": {
                "triggerKind": 1
            }
        });

        let id = self.next_request_id();

        let transport = self.transport.as_mut().ok_or(LspError::NotRunning)?;
        transport.send_request(id, "textDocument/completion", params)?;

        transport.receive_response()
    }

    pub async fn hover(
        &mut self,
        uri: &str,
        position: Position,
    ) -> LspResult<Option<Hover>> {
        if !self.has_hover() {
            return Ok(None);
        }

        let lsp_uri = str_to_uri(uri)?;

        let text_document_position = TextDocumentPositionParams {
            text_document: TextDocumentIdentifier {
                uri: lsp_uri,
            },
            position,
        };

        let params = serde_json::json!({
            "textDocument": text_document_position.text_document,
            "position": text_document_position.position
        });

        let id = self.next_request_id();

        let transport = self.transport.as_mut().ok_or(LspError::NotRunning)?;
        transport.send_request(id, "textDocument/hover", params)?;

        transport.receive_response()
    }

    pub async fn shutdown(&mut self) -> LspResult<()> {
        let id = self.next_request_id();

        let transport = self.transport.as_mut().ok_or(LspError::NotRunning)?;
        transport.send_request(id, "shutdown", serde_json::json!({}))?;

        transport.receive_response::<serde_json::Value>()?;

        transport.send_notification("exit", serde_json::json!({}))?;

        info!("LSP server shutdown complete");
        Ok(())
    }

    pub fn capabilities(&self) -> Option<ServerCapabilitiesInfo> {
        self.capabilities.as_ref().map(ServerCapabilitiesInfo::from)
    }

    pub fn has_completion(&self) -> bool {
        self.capabilities()
            .map(|c| c.has_completion)
            .unwrap_or(false)
    }

    pub fn has_hover(&self) -> bool {
        self.capabilities().map(|c| c.has_hover).unwrap_or(false)
    }

    pub fn has_definition(&self) -> bool {
        self.capabilities()
            .map(|c| c.has_definition)
            .unwrap_or(false)
    }
}

impl Default for LspClient {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for LspClient {
    fn drop(&mut self) {
        if let Some(ref mut process) = self.process {
            let _ = process.kill();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lsp_client_creation() {
        let client = LspClient::new();
        assert!(client.capabilities.is_none());
    }

    #[test]
    fn test_request_id_increment() {
        let client = LspClient::new();
        let id1 = client.next_request_id();
        let id2 = client.next_request_id();
        assert!(id2 > id1);
    }

    #[test]
    fn test_path_to_uri() {
        let path = Path::new("/tmp/test.rs");
        let uri = path_to_uri(path).unwrap();
        assert!(uri.as_str().starts_with("file://"));
    }
}
