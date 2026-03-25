//! cortex-pty crate - PTY terminal support
//!
//! This crate provides a cross-platform PTY (Pseudo-TTY) implementation
//! for spawning and communicating with shell processes.

pub mod pty;
pub mod reader;
pub mod writer;

pub use pty::{PtySession, PtySize, PtyError};
pub use reader::PtyReader;
pub use writer::PtyWriter;
