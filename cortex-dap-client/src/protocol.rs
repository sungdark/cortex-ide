use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DapRequest {
    #[serde(rename = "type")]
    pub msg_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seq: Option<u32>,
    pub command: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arguments: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DapResponse {
    #[serde(rename = "type")]
    pub msg_type: String,
    pub request_seq: u32,
    pub success: bool,
    pub command: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DapEvent {
    #[serde(rename = "type")]
    pub msg_type: String,
    pub event: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type")]
pub enum DapMessage {
    #[serde(rename = "request")]
    Request(DapRequest),
    #[serde(rename = "response")]
    Response(DapResponse),
    #[serde(rename = "event")]
    Event(DapEvent),
}

#[derive(Debug, Clone, Deserialize)]
pub struct Capabilities {
    #[serde(default)]
    pub supports_configuration_done_request: bool,
    #[serde(default)]
    pub supports_function_breakpoints: bool,
    #[serde(default)]
    pub supports_conditional_breakpoints: bool,
    #[serde(default)]
    pub supports_hit_conditional_breakpoints: bool,
    #[serde(default)]
    pub supports_evaluate_for_hovers: bool,
    #[serde(default)]
    pub supports_step_back: bool,
    #[serde(default)]
    pub supports_set_variable: bool,
    #[serde(default)]
    pub supports_restart_frame: bool,
    #[serde(default)]
    pub supports_goto_targets_request: bool,
    #[serde(default)]
    pub supports_step_in_targets_request: bool,
    #[serde(default)]
    pub supports_completions_request: bool,
    #[serde(default)]
    pub supports_modules_request: bool,
    #[serde(default)]
    pub supports_exception_options: bool,
    #[serde(default)]
    pub supports_value_formatting_options: bool,
    #[serde(default)]
    pub supports_exception_filter_options: bool,
    #[serde(default)]
    pub support_termination_debugger: bool,
    #[serde(default)]
    pub supports_data_breakpoints: bool,
    #[serde(default)]
    pub supports_read_memory_request: bool,
    #[serde(default)]
    pub supports_disassemble_request: bool,
    #[serde(default)]
    pub supports_cancel_request: bool,
    #[serde(default)]
    pub supports_breakpoint_locations_request: bool,
    #[serde(default)]
    pub supports_clipboard_context: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Breakpoint {
    pub id: Option<u32>,
    pub verified: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<Source>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Source {
    pub name: Option<String>,
    pub path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_reference: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub presentation_hint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sources: Option<Vec<Source>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub adapter_data: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checksums: Option<Vec<Checksum>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Checksum {
    pub algorithm: String,
    pub checksum: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Thread {
    pub id: u32,
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StackFrame {
    pub id: u32,
    pub name: String,
    pub source: Option<Source>,
    pub line: u32,
    pub column: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_line: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_column: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instruction_pointer_reference: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub module_id: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub presentation_hint: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Scope {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub presentation_hint: Option<String>,
    pub variables_reference: u32,
    #[serde(default)]
    pub named_variables: u32,
    #[serde(default)]
    pub indexed_variables: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expensive: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<Source>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub column: Option<u32>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Variable {
    pub name: String,
    pub value: String,
    #[serde(rename = "type")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub var_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub presentation_hint: Option<VariablePresentationHint>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub evaluate_name: Option<String>,
    #[serde(default)]
    pub variables_reference: u32,
    #[serde(default)]
    pub named_variables: u32,
    #[serde(default)]
    pub indexed_variables: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory_reference: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct VariablePresentationHint {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attributes: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visibility: Option<String>,
}

pub mod requests {
    use super::*;

    #[derive(Debug, Serialize)]
    pub struct InitializeArguments {
        pub client_id: String,
        pub client_name: String,
        #[serde(rename = "adapterID")]
        pub adapter_id: String,
        #[serde(default = "default_locale")]
        pub locale: String,
        #[serde(default)]
        pub lines_start_at_1: bool,
        #[serde(default)]
        pub columns_start_at_1: bool,
        #[serde(default)]
        pub path_format: String,
        #[serde(default)]
        pub supports_variable_type: bool,
        #[serde(default)]
        pub supports_variable_paging: bool,
        #[serde(default)]
        pub supports_run_in_terminal_request: bool,
    }

    #[allow(dead_code)]
    fn default_locale() -> String {
        "en-us".to_string()
    }

    #[derive(Debug, Serialize)]
    pub struct LaunchArguments {
        pub no_debug: bool,
        #[serde(flatten)]
        pub additional: HashMap<String, serde_json::Value>,
    }

    #[derive(Debug, Serialize)]
    pub struct AttachArguments {
        #[serde(flatten)]
        pub additional: HashMap<String, serde_json::Value>,
    }

    #[derive(Debug, Serialize)]
    pub struct SetBreakpointsArguments {
        pub source: Source,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub breakpoints: Option<Vec<SourceBreakpoint>>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub lines: Option<Vec<u32>>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub source_modified: Option<bool>,
    }

    #[derive(Debug, Serialize)]
    pub struct SourceBreakpoint {
        pub line: u32,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub column: Option<u32>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub condition: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub hit_condition: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub log_message: Option<String>,
    }

    #[derive(Debug, Serialize)]
    pub struct ContinueArguments {
        pub thread_id: u32,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub single_thread: Option<bool>,
    }

    #[derive(Debug, Serialize)]
    pub struct NextArguments {
        pub thread_id: u32,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub single_thread: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub granularity: Option<String>,
    }

    #[derive(Debug, Serialize)]
    pub struct StepInArguments {
        pub thread_id: u32,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub target_id: Option<u32>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub single_thread: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub granularity: Option<String>,
    }

    #[derive(Debug, Serialize)]
    pub struct StepOutArguments {
        pub thread_id: u32,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub single_thread: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub granularity: Option<String>,
    }

    #[derive(Debug, Serialize)]
    pub struct StackTraceArguments {
        pub thread_id: u32,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub start_frame: Option<u32>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub levels: Option<u32>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub format: Option<StackFrameFormat>,
    }

    #[derive(Debug, Serialize)]
    pub struct StackFrameFormat {
        #[serde(skip_serializing_if = "Option::is_none")]
        pub parameters: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub parameter_types: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub parameter_names: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub parameter_values: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub line: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub module: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub include_all: Option<bool>,
    }

    #[derive(Debug, Serialize)]
    pub struct ScopesArguments {
        pub frame_id: u32,
    }

    #[derive(Debug, Serialize)]
    pub struct VariablesArguments {
        pub variables_reference: u32,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub filter: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub start: Option<u32>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub count: Option<u32>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub format: Option<ValueFormat>,
    }

    #[derive(Debug, Serialize)]
    pub struct ValueFormat {
        #[serde(skip_serializing_if = "Option::is_none")]
        pub hex: Option<bool>,
    }

    #[derive(Debug, Serialize)]
    pub struct DisconnectArguments {
        #[serde(skip_serializing_if = "Option::is_none")]
        pub restart: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub terminate_debuggee: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub suspend_debuggee: Option<bool>,
    }

    #[derive(Debug, Serialize)]
    pub struct ThreadsArguments;

    #[derive(Debug, Serialize)]
    pub struct TerminateArguments {
        #[serde(skip_serializing_if = "Option::is_none")]
        pub restart: Option<bool>,
    }
}

pub mod responses {
    use super::*;

    #[derive(Debug, Deserialize)]
    pub struct InitializeResponseBody {
        pub capabilities: Capabilities,
    }

    #[derive(Debug, Deserialize)]
    pub struct LaunchResponseBody {}

    #[derive(Debug, Deserialize)]
    pub struct AttachResponseBody {}

    #[derive(Debug, Deserialize)]
    pub struct SetBreakpointsResponseBody {
        pub breakpoints: Vec<Breakpoint>,
    }

    #[derive(Debug, Deserialize)]
    pub struct ContinueResponseBody {
        pub all_threads_continued: Option<bool>,
    }

    #[derive(Debug, Deserialize)]
    pub struct NextResponseBody {}

    #[derive(Debug, Deserialize)]
    pub struct StepInResponseBody {}

    #[derive(Debug, Deserialize)]
    pub struct StepOutResponseBody {}

    #[derive(Debug, Deserialize)]
    pub struct StackTraceResponseBody {
        pub stack_frames: Vec<StackFrame>,
        pub total_frames: Option<u32>,
    }

    #[derive(Debug, Deserialize)]
    pub struct ScopesResponseBody {
        pub scopes: Vec<Scope>,
    }

    #[derive(Debug, Deserialize)]
    pub struct VariablesResponseBody {
        pub variables: Vec<Variable>,
    }

    #[derive(Debug, Deserialize)]
    pub struct ThreadsResponseBody {
        pub threads: Vec<Thread>,
    }

    #[derive(Debug, Deserialize)]
    pub struct DisconnectResponseBody {}

    #[derive(Debug, Deserialize)]
    pub struct TerminateResponseBody {}

    #[derive(Debug, Deserialize)]
    pub struct EvaluateResponseBody {
        pub result: String,
        #[serde(rename = "type")]
        #[serde(skip_serializing_if = "Option::is_none")]
        pub value_type: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub presentation_hint: Option<VariablePresentationHint>,
        pub variables_reference: u32,
        pub named_variables: Option<u32>,
        pub indexed_variables: Option<u32>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub memory_reference: Option<String>,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dap_request_serialization() {
        let req = DapRequest {
            msg_type: "request".to_string(),
            seq: Some(1),
            command: "initialize".to_string(),
            arguments: None,
        };
        let json = serde_json::to_string(&req).unwrap();
        assert!(json.contains("initialize"));
    }

    #[test]
    fn test_capabilities_defaults() {
        let json = r#"{}"#;
        let caps: Capabilities = serde_json::from_str(json).unwrap();
        assert!(!caps.supports_conditional_breakpoints);
    }

    #[test]
    fn test_breakpoint_deserialization() {
        let json = r#"{"id": 1, "verified": true}"#;
        let bp: Breakpoint = serde_json::from_str(json).unwrap();
        assert!(bp.verified);
        assert_eq!(bp.id, Some(1));
    }

    #[test]
    fn test_stack_frame_deserialization() {
        let json = r#"{"id": 1, "name": "main", "line": 10, "column": 5}"#;
        let frame: StackFrame = serde_json::from_str(json).unwrap();
        assert_eq!(frame.name, "main");
        assert_eq!(frame.line, 10);
    }

    #[test]
    fn test_variable_deserialization() {
        let json = r#"{"name": "x", "value": "42", "variablesReference": 0}"#;
        let var: Variable = serde_json::from_str(json).unwrap();
        assert_eq!(var.name, "x");
        assert_eq!(var.value, "42");
    }
}
