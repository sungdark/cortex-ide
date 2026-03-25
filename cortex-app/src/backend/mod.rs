//! Backend module
//!
//! Provides backend interface types including:
//! - Direct calls and backend interface
//! - Event system for app-wide notifications
//! - State management and snapshots

pub mod direct_calls;
pub mod events;
pub mod state;

#[cfg(test)]
mod backend_tests;

pub use direct_calls::{BackendInterface, CallResult, DirectCall, DirectCallError};
pub use events::{Event, EventBus, EventEmitter, EventHandler};
pub use state::{AppState, StateRef, StateSnapshot};
