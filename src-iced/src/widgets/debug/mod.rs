pub mod breakpoints;
pub mod callstack;
pub mod variables;
pub mod watch;

// Re-export UI widget types (with "Widget" suffix to distinguish from data types)
pub use breakpoints::{Breakpoints, BreakpointsMessage, BreakpointsState};
pub use callstack::{CallStack, CallStackMessage, CallStackState};
pub use variables::{Variables, VariablesMessage, VariablesState};
pub use watch::{Watch, WatchMessage, WatchState};

// Re-export local types that are widget-specific
pub use breakpoints::{Breakpoint, BreakpointType};
pub use callstack::{SourceLocation, StackFrame};
pub use variables::{Scope, Variable};
pub use watch::WatchExpression;

// Re-export cortex_dap_ui types for state management
pub use cortex_dap_ui::{
    // Breakpoint types
    BreakpointInfo,
    BreakpointManager,
    BreakpointState as DapBreakpointState,
    BreakpointType as DapBreakpointType,
    // Call stack types
    CallStackFrame,
    CallStackState as DapCallStackState,
    // Variables types
    ScopeType,
    VariableNode,
    VariableScope,
    VariableType,
    VariablesState as DapVariablesState,
    // Watch types
    WatchExpression as DapWatchExpression,
    WatchPanelState,
    WatchState as DapWatchState,
};
