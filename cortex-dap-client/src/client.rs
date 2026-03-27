use crate::protocol::{
    Breakpoint, Capabilities, DapRequest, DapResponse, Scope, Source, StackFrame, Thread, Variable,
    requests::{
        ContinueArguments, DisconnectArguments, LaunchArguments, NextArguments, ScopesArguments,
        SetBreakpointsArguments, SourceBreakpoint, StackTraceArguments, StepInArguments,
        StepOutArguments, VariablesArguments,
    },
    responses::{
        ContinueResponseBody, LaunchResponseBody, ScopesResponseBody, SetBreakpointsResponseBody,
        StackTraceResponseBody, ThreadsResponseBody, VariablesResponseBody,
    },
};
use anyhow::Result;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use tracing::{debug, info};

pub struct DapClient {
    process: Option<Child>,
    stdin: Option<ChildStdin>,
    stdout: Option<BufReader<ChildStdout>>,
    seq: u32,
    capabilities: Option<Capabilities>,
}

impl DapClient {
    pub fn new() -> Self {
        Self {
            process: None,
            stdin: None,
            stdout: None,
            seq: 0,
            capabilities: None,
        }
    }

    pub async fn start(adapter: &str) -> Result<Self> {
        let mut process = Command::new(adapter)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;

        let stdin = process
            .stdin
            .take()
            .ok_or_else(|| anyhow::anyhow!("No stdin"))?;
        let stdout = process
            .stdout
            .take()
            .ok_or_else(|| anyhow::anyhow!("No stdout"))?;

        info!("Started DAP adapter: {}", adapter);

        Ok(Self {
            process: Some(process),
            stdin: Some(stdin),
            stdout: Some(BufReader::new(stdout)),
            seq: 0,
            capabilities: None,
        })
    }

    fn next_seq(&mut self) -> u32 {
        self.seq += 1;
        self.seq
    }

    fn send_request(&mut self, command: &str, arguments: Option<serde_json::Value>) -> Result<u32> {
        let seq = self.next_seq();
        let request = DapRequest {
            msg_type: "request".to_string(),
            seq: Some(seq),
            command: command.to_string(),
            arguments,
        };

        let content = serde_json::to_string(&request)?;
        let header = format!("Content-Length: {}\r\n\r\n", content.len());

        let stdin = self
            .stdin
            .as_mut()
            .ok_or_else(|| anyhow::anyhow!("Not connected"))?;
        stdin.write_all(header.as_bytes())?;
        stdin.write_all(content.as_bytes())?;
        stdin.flush()?;

        debug!("Sent request: {} (seq={})", command, seq);
        Ok(seq)
    }

    fn receive_response<T: for<'de> serde::Deserialize<'de>>(&mut self) -> Result<T> {
        let stdout = self
            .stdout
            .as_mut()
            .ok_or_else(|| anyhow::anyhow!("Not connected"))?;

        let mut header = String::new();
        stdout.read_line(&mut header)?;

        let content_length: usize = header
            .trim()
            .strip_prefix("Content-Length: ")
            .ok_or_else(|| anyhow::anyhow!("Invalid header"))?
            .parse()?;

        let mut empty_line = String::new();
        stdout.read_line(&mut empty_line)?;

        let mut content_buf = vec![0u8; content_length];
        stdout.read_exact(&mut content_buf)?;

        let content = String::from_utf8(content_buf)?;
        debug!("Received response: {}", content);

        let response: DapResponse = serde_json::from_str(&content)?;

        if !response.success {
            return Err(anyhow::anyhow!(
                "Request failed: {}",
                response
                    .message
                    .unwrap_or_else(|| "Unknown error".to_string())
            ));
        }

        let body = response
            .body
            .ok_or_else(|| anyhow::anyhow!("No body in response"))?;
        let result: T = serde_json::from_value(body)?;
        Ok(result)
    }

    pub async fn initialize(&mut self) -> Result<Capabilities> {
        let args = crate::protocol::requests::InitializeArguments {
            client_id: "cortex-ide".to_string(),
            client_name: "Cortex IDE".to_string(),
            adapter_id: "adapter".to_string(),
            locale: "en-us".to_string(),
            lines_start_at_1: true,
            columns_start_at_1: true,
            path_format: "path".to_string(),
            supports_variable_type: true,
            supports_variable_paging: true,
            supports_run_in_terminal_request: true,
        };

        self.send_request("initialize", Some(serde_json::to_value(args)?))?;
        let result: crate::protocol::responses::InitializeResponseBody = self.receive_response()?;

        self.capabilities = Some(result.capabilities.clone());
        info!("DAP initialized");

        Ok(result.capabilities)
    }

    pub async fn launch(&mut self, program: &Path) -> Result<()> {
        let mut additional = std::collections::HashMap::new();
        additional.insert(
            "program".to_string(),
            serde_json::json!(program.to_string_lossy()),
        );
        additional.insert(
            "cwd".to_string(),
            serde_json::json!(program.parent().unwrap_or(Path::new(".")).to_string_lossy()),
        );

        let args = LaunchArguments {
            no_debug: false,
            additional,
        };

        self.send_request("launch", Some(serde_json::to_value(args)?))?;
        let _: LaunchResponseBody = self.receive_response()?;

        self.send_request("configurationDone", None)?;
        let _: serde_json::Value = self.receive_response()?;

        info!("Program launched: {:?}", program);
        Ok(())
    }

    pub async fn set_breakpoints(&mut self, path: &Path, lines: &[u32]) -> Result<Vec<Breakpoint>> {
        let source = Source {
            name: path.file_name().map(|n| n.to_string_lossy().to_string()),
            path: Some(path.to_string_lossy().to_string()),
            source_reference: None,
            presentation_hint: None,
            origin: None,
            sources: None,
            adapter_data: None,
            checksums: None,
        };

        let breakpoints: Vec<SourceBreakpoint> = lines
            .iter()
            .map(|&line| SourceBreakpoint {
                line,
                column: None,
                condition: None,
                hit_condition: None,
                log_message: None,
            })
            .collect();

        let args = SetBreakpointsArguments {
            source,
            breakpoints: Some(breakpoints),
            lines: None,
            source_modified: None,
        };

        self.send_request("setBreakpoints", Some(serde_json::to_value(args)?))?;
        let result: SetBreakpointsResponseBody = self.receive_response()?;

        debug!("Set {} breakpoints", result.breakpoints.len());
        Ok(result.breakpoints)
    }

    pub async fn threads(&mut self) -> Result<Vec<Thread>> {
        self.send_request("threads", None)?;
        let result: ThreadsResponseBody = self.receive_response()?;
        Ok(result.threads)
    }

    pub async fn continue_(&mut self, thread_id: u32) -> Result<bool> {
        let args = ContinueArguments {
            thread_id,
            single_thread: None,
        };

        self.send_request("continue", Some(serde_json::to_value(args)?))?;
        let result: ContinueResponseBody = self.receive_response()?;

        Ok(result.all_threads_continued.unwrap_or(false))
    }

    pub async fn step_over(&mut self, thread_id: u32) -> Result<()> {
        let args = NextArguments {
            thread_id,
            single_thread: None,
            granularity: None,
        };

        self.send_request("next", Some(serde_json::to_value(args)?))?;
        let _: serde_json::Value = self.receive_response()?;
        Ok(())
    }

    pub async fn step_into(&mut self, thread_id: u32) -> Result<()> {
        let args = StepInArguments {
            thread_id,
            target_id: None,
            single_thread: None,
            granularity: None,
        };

        self.send_request("stepIn", Some(serde_json::to_value(args)?))?;
        let _: serde_json::Value = self.receive_response()?;
        Ok(())
    }

    pub async fn step_out(&mut self, thread_id: u32) -> Result<()> {
        let args = StepOutArguments {
            thread_id,
            single_thread: None,
            granularity: None,
        };

        self.send_request("stepOut", Some(serde_json::to_value(args)?))?;
        let _: serde_json::Value = self.receive_response()?;
        Ok(())
    }

    pub async fn stack_trace(&mut self, thread_id: u32) -> Result<Vec<StackFrame>> {
        let args = StackTraceArguments {
            thread_id,
            start_frame: None,
            levels: None,
            format: None,
        };

        self.send_request("stackTrace", Some(serde_json::to_value(args)?))?;
        let result: StackTraceResponseBody = self.receive_response()?;

        debug!("Received {} stack frames", result.stack_frames.len());
        Ok(result.stack_frames)
    }

    pub async fn scopes(&mut self, frame_id: u32) -> Result<Vec<Scope>> {
        let args = ScopesArguments { frame_id };

        self.send_request("scopes", Some(serde_json::to_value(args)?))?;
        let result: ScopesResponseBody = self.receive_response()?;

        debug!("Received {} scopes", result.scopes.len());
        Ok(result.scopes)
    }

    pub async fn variables(&mut self, variables_reference: u32) -> Result<Vec<Variable>> {
        let args = VariablesArguments {
            variables_reference,
            filter: None,
            start: None,
            count: None,
            format: None,
        };

        self.send_request("variables", Some(serde_json::to_value(args)?))?;
        let result: VariablesResponseBody = self.receive_response()?;

        debug!("Received {} variables", result.variables.len());
        Ok(result.variables)
    }

    pub async fn disconnect(&mut self) -> Result<()> {
        let args = DisconnectArguments {
            restart: None,
            terminate_debuggee: Some(true),
            suspend_debuggee: None,
        };

        self.send_request("disconnect", Some(serde_json::to_value(args)?))?;
        let _: serde_json::Value = self.receive_response()?;

        info!("Disconnected from debug adapter");
        Ok(())
    }

    pub fn capabilities(&self) -> Option<&Capabilities> {
        self.capabilities.as_ref()
    }

    pub fn has_conditional_breakpoints(&self) -> bool {
        self.capabilities()
            .map(|c| c.supports_conditional_breakpoints)
            .unwrap_or(false)
    }

    pub fn has_hit_conditional_breakpoints(&self) -> bool {
        self.capabilities()
            .map(|c| c.supports_hit_conditional_breakpoints)
            .unwrap_or(false)
    }

    pub fn has_step_back(&self) -> bool {
        self.capabilities()
            .map(|c| c.supports_step_back)
            .unwrap_or(false)
    }

    pub fn has_data_breakpoints(&self) -> bool {
        self.capabilities()
            .map(|c| c.supports_data_breakpoints)
            .unwrap_or(false)
    }
}

impl Default for DapClient {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for DapClient {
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
    fn test_dap_client_creation() {
        let client = DapClient::new();
        assert_eq!(client.seq, 0);
    }

    #[test]
    fn test_next_seq() {
        let mut client = DapClient::new();
        let seq1 = client.next_seq();
        let seq2 = client.next_seq();
        assert!(seq2 > seq1);
    }

    #[test]
    fn test_capabilities_checks() {
        let mut client = DapClient::new();
        assert!(!client.has_conditional_breakpoints());

        client.capabilities = Some(Capabilities {
            supports_conditional_breakpoints: true,
            supports_hit_conditional_breakpoints: false,
            supports_configuration_done_request: false,
            supports_function_breakpoints: false,
            supports_evaluate_for_hovers: false,
            supports_step_back: false,
            supports_set_variable: false,
            supports_restart_frame: false,
            supports_goto_targets_request: false,
            supports_step_in_targets_request: false,
            supports_completions_request: false,
            supports_modules_request: false,
            supports_exception_options: false,
            supports_value_formatting_options: false,
            supports_exception_filter_options: false,
            support_termination_debugger: false,
            supports_data_breakpoints: false,
            supports_read_memory_request: false,
            supports_disassemble_request: false,
            supports_cancel_request: false,
            supports_breakpoint_locations_request: false,
            supports_clipboard_context: false,
        });

        assert!(client.has_conditional_breakpoints());
    }
}
