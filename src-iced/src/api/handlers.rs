//! HTTP request handlers for the API server

use serde::{Deserialize, Serialize};
use tiny_http::{Header, Response, StatusCode};

use super::ServerState;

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screenshot::new_shared_screenshot;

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
}
