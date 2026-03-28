//! HTTP API server for screenshot capture and comparison

mod handlers;
pub mod layout_constants;
mod server;

pub use handlers::{
    compare_handler, parse_test_state_request, screenshot_component_handler, screenshot_handler,
    test_state_handler,
};
pub use server::{start_server, ApiServer};

use crate::screenshot::SharedScreenshot;
use crate::widgets::workspace::{new_shared_file_tree_state, SharedFileTreeState};

pub const API_PORT: u16 = 9876;


#[derive(Clone)]
pub struct ServerState {
    pub screenshot: SharedScreenshot,
    pub file_tree: SharedFileTreeState,
}

impl ServerState {
    pub fn new(screenshot: SharedScreenshot) -> Self {
        Self {
            screenshot,
            file_tree: new_shared_file_tree_state(),
        }
    }

    pub fn with_file_tree(mut self, file_tree: SharedFileTreeState) -> Self {
        self.file_tree = file_tree;
        self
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

    #[test]
    fn test_server_state_with_file_tree() {
        use crate::widgets::workspace::FileNode;

        let screenshot = crate::screenshot::new_shared_screenshot();
        let file_tree = new_shared_file_tree_state();

        let state = ServerState::new(screenshot).with_file_tree(file_tree.clone());

        let guard = state.file_tree.lock().unwrap();
        assert!(guard.root.is_none());
    }
}
