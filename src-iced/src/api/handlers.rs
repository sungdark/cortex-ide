//! HTTP request handlers for the API server

use serde::{Deserialize, Serialize};
use tiny_http::{Header, Response, StatusCode};

use super::layout_constants;
use super::ServerState;
use crate::screenshot::encode_region;
use crate::widgets::workspace::{FileNode, FileTreeState};
use std::sync::atomic::Ordering;

#[derive(Serialize)]
pub struct ScreenshotResponse {
    pub width: u32,
    pub height: u32,
    pub format: &'static str,
}

#[derive(Deserialize, Default)]
pub struct CompareRequest {
    pub node_id: Option<String>,
    pub file_url: Option<String>,
}

#[derive(Serialize)]
pub struct CompareResponse {
    pub success: bool,
    pub message: String,
    pub match_score: Option<f32>,
}

#[derive(Deserialize)]
pub struct TestStateRequest {
    pub widget: String,
    pub item_index: usize,
    pub state: String,
}

#[derive(Serialize)]
pub struct TestStateResponse {
    pub success: bool,
    pub message: String,
}

pub fn screenshot_handler(state: &ServerState) -> Response<Box<dyn std::io::Read + Send>> {
    let guard = state.screenshot.lock().unwrap();

    match guard.as_ref() {
        Some(screenshot) => match screenshot.to_png() {
            Ok(png_data) => {
                let header = Header::from_bytes(&b"Content-Type"[..], &b"image/png"[..]).unwrap();
                Response::from_data(png_data).with_header(header).boxed()
            }
            Err(e) => {
                let body = format!("Failed to encode screenshot: {}", e);
                Response::from_data(body.into_bytes())
                    .with_status_code(StatusCode(500))
                    .boxed()
            }
        },
        None => Response::from_data(b"No screenshot available".to_vec())
            .with_status_code(StatusCode(404))
            .boxed(),
    }
}

pub fn compare_handler(
    state: &ServerState,
    compare_req: CompareRequest,
) -> Response<Box<dyn std::io::Read + Send>> {
    let guard = state.screenshot.lock().unwrap();
    let has_screenshot = guard.is_some();

    if !has_screenshot {
        let response = CompareResponse {
            success: false,
            message: "No screenshot available for comparison".to_string(),
            match_score: None,
        };
        let json = serde_json::to_vec(&response).unwrap_or_default();
        let header = Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).unwrap();
        return Response::from_data(json).with_header(header).boxed();
    }

    let response = CompareResponse {
        success: true,
        message: format!(
            "Comparison ready for node: {}",
            compare_req.node_id.as_deref().unwrap_or("unknown")
        ),
        match_score: None,
    };

    let json = serde_json::to_vec(&response).unwrap_or_default();
    let header = Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).unwrap();
    Response::from_data(json).with_header(header).boxed()
}

pub fn parse_compare_request(body: &[u8]) -> CompareRequest {
    serde_json::from_slice(body).unwrap_or_default()
}

/// Create mock file tree data for visual testing
fn create_mock_file_tree() -> FileNode {
    FileNode::dir("src", "/src")
        .with_children(vec![
            FileNode::dir("components", "/src/components")
                .with_children(vec![
                    FileNode::file("Button.tsx", "/src/components/Button.tsx"),
                    FileNode::file("Input.tsx", "/src/components/Input.tsx"),
                ]),
            FileNode::file("App.tsx", "/src/App.tsx"),
            FileNode::file("index.tsx", "/src/index.tsx"),
        ])
}

/// Ensure file tree has mock data for testing
fn ensure_mock_data(file_tree: &mut FileTreeState, mock_flag: &std::sync::atomic::AtomicBool) {
    if file_tree.root.is_none() {
        let mock_root = create_mock_file_tree();
        *file_tree = FileTreeState::new().with_root(mock_root);
        mock_flag.store(true, Ordering::SeqCst);
    }
}

pub fn test_state_handler(
    state: &ServerState,
    test_req: TestStateRequest,
) -> Response<Box<dyn std::io::Read + Send>> {
    if test_req.widget != "file-tree" {
        let response = TestStateResponse {
            success: false,
            message: format!(
                "Unknown widget: {}. Only 'file-tree' is supported.",
                test_req.widget
            ),
        };
        let json = serde_json::to_vec(&response).unwrap_or_default();
        return Response::from_data(json)
            .with_status_code(StatusCode(400))
            .boxed();
    }

    let valid_states = [
        "default",
        "hover",
        "selected",
        "hover-selected",
        "expanded",
        "collapsed",
    ];
    if !valid_states.contains(&test_req.state.as_str()) {
        let response = TestStateResponse {
            success: false,
            message: format!(
                "Invalid state: {}. Valid states: default, hover, selected, hover-selected, expanded, collapsed",
                test_req.state
            ),
        };
        let json = serde_json::to_vec(&response).unwrap_or_default();
        return Response::from_data(json)
            .with_status_code(StatusCode(400))
            .boxed();
    }

    let mut file_tree = state.file_tree.lock().unwrap();
    ensure_mock_data(&mut file_tree, &state.mock_workspace_loaded);

    match test_req.state.as_str() {
        "default" => {
            file_tree.selected_path = None;
        }
        "hover" | "hover-selected" => {
            file_tree.set_item_selected(test_req.item_index);
        }
        "selected" => {
            file_tree.set_item_selected(test_req.item_index);
        }
        "expanded" => {
            file_tree.set_item_expanded(test_req.item_index, true);
        }
        "collapsed" => {
            file_tree.set_item_expanded(test_req.item_index, false);
        }
        _ => unreachable!(),
    }

    let response = TestStateResponse {
        success: true,
        message: format!(
            "Set {}[{}] to {}",
            test_req.widget, test_req.item_index, test_req.state
        ),
    };
    let json = serde_json::to_vec(&response).unwrap_or_default();
    let header = Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).unwrap();
    Response::from_data(json).with_header(header).boxed()
}

pub fn parse_test_state_request(body: &[u8]) -> Option<TestStateRequest> {
    serde_json::from_slice(body).ok()
}

pub fn screenshot_component_handler(
    state: &ServerState,
    widget: &str,
    index: usize,
) -> Response<Box<dyn std::io::Read + Send>> {
    // Calculate bounds based on widget type
    let (x, y, w, h) = match widget {
        "filetree-item" => layout_constants::filetree_item_bounds(index),
        _ => {
            let response = TestStateResponse {
                success: false,
                message: format!("Unknown widget: {}. Supported: filetree-item", widget),
            };
            let json = serde_json::to_vec(&response).unwrap_or_default();
            return Response::from_data(json)
                .with_status_code(StatusCode(400))
                .boxed();
        }
    };

    // Get full screenshot
    let screenshot = state.screenshot.lock().unwrap();
    let sc = match screenshot.as_ref() {
        Some(s) => s,
        None => {
            let response = TestStateResponse {
                success: false,
                message: "No screenshot available. Capture one first.".to_string(),
            };
            let json = serde_json::to_vec(&response).unwrap_or_default();
            return Response::from_data(json)
                .with_status_code(StatusCode(404))
                .boxed();
        }
    };

    // Crop using encode_region()
    match encode_region(sc.width, sc.height, &sc.rgba, x, y, w, h) {
        Ok(cropped_png) => {
            let header = Header::from_bytes(&b"Content-Type"[..], &b"image/png"[..]).unwrap();
            Response::from_data(cropped_png).with_header(header).boxed()
        }
        Err(e) => {
            let response = TestStateResponse {
                success: false,
                message: format!("Crop failed: {}", e),
            };
            let json = serde_json::to_vec(&response).unwrap_or_default();
            Response::from_data(json)
                .with_status_code(StatusCode(500))
                .boxed()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_screenshot_response_format() {
        let resp = ScreenshotResponse {
            width: 100,
            height: 50,
            format: "png",
        };
        let json = serde_json::to_string(&resp).unwrap();
        assert!(json.contains("\"width\":100"));
        assert!(json.contains("\"height\":50"));
        assert!(json.contains("\"format\":\"png\""));
    }

    #[test]
    fn test_compare_request_deserialization() {
        let json = r#"{"node_id":"123:456","file_url":"https://figma.com/file/abc"}"#;
        let req: CompareRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.node_id, Some("123:456".to_string()));
        assert_eq!(req.file_url, Some("https://figma.com/file/abc".to_string()));
    }

    #[test]
    fn test_compare_response_format() {
        let resp = CompareResponse {
            success: true,
            message: "Test message".to_string(),
            match_score: Some(0.95),
        };
        let json = serde_json::to_string(&resp).unwrap();
        assert!(json.contains("\"success\":true"));
        assert!(json.contains("Test message"));
        assert!(json.contains("0.95"));
    }

    #[test]
    fn test_parse_compare_request() {
        let body = br#"{"node_id":"695:313"}"#;
        let req = parse_compare_request(body);
        assert_eq!(req.node_id, Some("695:313".to_string()));
    }

    #[test]
    fn test_parse_compare_request_invalid() {
        let body = b"invalid json";
        let req = parse_compare_request(body);
        assert!(req.node_id.is_none());
        assert!(req.file_url.is_none());
    }

    #[test]
    fn test_test_state_request_deserialization() {
        let json = r#"{"widget":"file-tree","item_index":0,"state":"selected"}"#;
        let req: TestStateRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.widget, "file-tree");
        assert_eq!(req.item_index, 0);
        assert_eq!(req.state, "selected");
    }

    #[test]
    fn test_parse_test_state_request() {
        let body = br#"{"widget":"file-tree","item_index":2,"state":"expanded"}"#;
        let req = parse_test_state_request(body);
        assert!(req.is_some());
        let req = req.unwrap();
        assert_eq!(req.widget, "file-tree");
        assert_eq!(req.item_index, 2);
        assert_eq!(req.state, "expanded");
    }

    #[test]
    fn test_parse_test_state_request_invalid() {
        let body = b"invalid json";
        let req = parse_test_state_request(body);
        assert!(req.is_none());
    }

    #[test]
    fn test_test_state_response_format() {
        let resp = TestStateResponse {
            success: true,
            message: "Set file-tree[0] to selected".to_string(),
        };
        let json = serde_json::to_string(&resp).unwrap();
        assert!(json.contains("\"success\":true"));
        assert!(json.contains("Set file-tree[0] to selected"));
    }
}
