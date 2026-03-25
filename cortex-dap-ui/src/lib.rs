//! cortex-dap-ui crate - Debugger UI components
//!
//! This crate provides types for building debugger UI panels.

pub mod breakpoint;
pub mod callstack;
pub mod disassembly;
pub mod memory;
pub mod variables;
pub mod watch;

pub use breakpoint::{BreakpointInfo, BreakpointManager, BreakpointState, BreakpointType};
pub use callstack::{CallStackFrame, CallStackState};
pub use disassembly::{DisassemblyLine, DisassemblyState};
pub use memory::{MemoryFormat, MemoryRow, MemoryViewerState};
pub use variables::{ScopeType, VariableNode, VariableScope, VariableType, VariablesState};
pub use watch::{WatchExpression, WatchPanelState, WatchState};
