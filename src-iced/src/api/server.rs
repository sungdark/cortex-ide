//! HTTP server implementation using tiny_http

use std::thread;
use tiny_http::{Method, Request, Response, Server, StatusCode};

use super::handlers::{
    self, parse_compare_request, parse_test_state_request, screenshot_component_handler,
};
use super::ServerState;

pub struct ApiServer {
    server: Server,
    state: ServerState,
}

impl ApiServer {
    pub fn new(port: u16, state: ServerState) -> Self {
        let addr = format!("127.0.0.1:{}", port);
        let server = Server::http(&addr).unwrap_or_else(|e| {
            panic!("Failed to bind API server to {}: {}", addr, e);
        });

        Self { server, state }
    }

    pub fn run(&self) {
        for request in self.server.incoming_requests() {
            self.handle_request(request);
        }
    }

    fn handle_request(&self, mut request: Request) {
        let path = request.url().to_string();
        let method = request.method().clone();

        let response = match (method, path.as_str()) {
            (Method::Get, "/screenshot") => handlers::screenshot_handler(&self.state),
            (Method::Post, "/compare") => {
                let body = Self::read_body(&mut request);
                let compare_req = parse_compare_request(&body);
                handlers::compare_handler(&self.state, compare_req)
            }
            (Method::Post, "/test/state") => {
                let body = Self::read_body(&mut request);
                match parse_test_state_request(&body) {
                    Some(test_req) => handlers::test_state_handler(&self.state, test_req),
                    None => {
                        let json = br#"{"success":false,"message":"Invalid JSON body"}"#;
                        Response::from_data(json.to_vec())
                            .with_status_code(StatusCode(400))
                            .boxed()
                    }
                }
            }
            (Method::Get, path) if path.starts_with("/screenshot/component") => {
                let url = request.url().to_string();
                let widget = Self::parse_query_param(&url, "widget").unwrap_or_default();
                let index: usize = Self::parse_query_param(&url, "index")
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(0);
                screenshot_component_handler(&self.state, &widget, index)
            }
            _ => Response::from_data(b"Not Found".to_vec())
                .with_status_code(StatusCode(404))
                .boxed(),
        };

        let _ = request.respond(response);
    }

    fn read_body(request: &mut Request) -> Vec<u8> {
        let body_length = request.body_length().unwrap_or(0);
        if body_length == 0 {
            return Vec::new();
        }

        let mut body = Vec::with_capacity(body_length);
        request.as_reader().read_to_end(&mut body).ok();
        body
    }

    fn parse_query_param(url: &str, param: &str) -> Option<String> {
        url.split('?').nth(1)?.split('&').find_map(|kv| {
            let mut parts = kv.split('=');
            if parts.next()? == param {
                Some(parts.next()?.to_string())
            } else {
                None
            }
        })
    }

    pub fn port(&self) -> u16 {
        match self.server.server_addr() {
            tiny_http::ListenAddr::IP(addr) => addr.port(),
            #[cfg(unix)]
            tiny_http::ListenAddr::Unix(_) => 0,
        }
    }
}

pub fn start_server(state: ServerState, port: u16) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        let server = ApiServer::new(port, state);
        server.run();
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screenshot::new_shared_screenshot;

    #[test]
    fn test_server_creation() {
        let screenshot = new_shared_screenshot();
        let state = ServerState::new(screenshot);
        let server = ApiServer::new(9877, state);

        assert!(server.port() == 9877);
    }
}
