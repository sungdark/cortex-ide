//! HTTP API server for screenshot capture and comparison

mod handlers;
mod server;

pub use handlers::{compare_handler, screenshot_handler};
pub use server::{start_server, ApiServer};

use crate::screenshot::SharedScreenshot;

pub const API_PORT: u16 = 9876;

#[derive(Clone)]
pub struct ServerState {
    pub screenshot: SharedScreenshot,
}

impl ServerState {
    pub fn new(screenshot: SharedScreenshot) -> Self {
        Self { screenshot }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_api_port() {
        assert_eq!(API_PORT, 9876);
    }

    #[test]
    fn test_server_state_creation() {
        let screenshot = crate::screenshot::new_shared_screenshot();
        let state = ServerState::new(screenshot);

        assert!(state.screenshot.lock().unwrap().is_none());
    }
}
