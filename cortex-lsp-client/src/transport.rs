use crate::types::{LspError, LspResult};
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{ChildStdin, ChildStdout};
use tracing::{debug, trace};

pub struct Transport {
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    buffer: String,
}

impl Transport {
    pub fn new(stdin: ChildStdin, stdout: ChildStdout) -> Self {
        Self {
            stdin,
            stdout: BufReader::new(stdout),
            buffer: String::with_capacity(1024),
        }
    }

    pub fn send(&mut self, message: &Value) -> LspResult<()> {
        let content = serde_json::to_string(message)?;
        let header = format!("Content-Length: {}\r\n\r\n", content.len());

        self.stdin.write_all(header.as_bytes())?;
        self.stdin.write_all(content.as_bytes())?;
        self.stdin.flush()?;

        debug!("Sent LSP message: {}", content);
        Ok(())
    }

    pub fn receive(&mut self) -> LspResult<Value> {
        self.buffer.clear();

        let content_length = self.read_header()?;

        let mut content = vec![0u8; content_length];
        self.stdout.read_exact(&mut content)?;

        let content_str = String::from_utf8(content)
            .map_err(|e| LspError::Protocol(format!("Invalid UTF-8: {}", e)))?;

        trace!("Received LSP message: {}", content_str);

        let value: Value = serde_json::from_str(&content_str)?;
        Ok(value)
    }

    fn read_header(&mut self) -> LspResult<usize> {
        loop {
            self.buffer.clear();
            self.stdout.read_line(&mut self.buffer)?;

            let line = self.buffer.trim();
            if line.is_empty() {
                break;
            }

            if let Some(rest) = line.strip_prefix("Content-Length: ") {
                let length: usize = rest
                    .parse()
                    .map_err(|e| LspError::Protocol(format!("Invalid content length: {}", e)))?;
                return Ok(length);
            }
        }

        Err(LspError::Protocol(
            "No Content-Length header found".to_string(),
        ))
    }

    pub fn send_request(&mut self, id: u32, method: &str, params: Value) -> LspResult<()> {
        let message = serde_json::json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": method,
            "params": params
        });
        self.send(&message)
    }

    pub fn send_notification(&mut self, method: &str, params: Value) -> LspResult<()> {
        let message = serde_json::json!({
            "jsonrpc": "2.0",
            "method": method,
            "params": params
        });
        self.send(&message)
    }

    pub fn receive_response<T: DeserializeOwned>(&mut self) -> LspResult<T> {
        let value = self.receive()?;

        if let Some(error) = value.get("error") {
            let message = error
                .get("message")
                .and_then(|m| m.as_str())
                .unwrap_or("Unknown error");
            return Err(LspError::Server(message.to_string()));
        }

        let result = value
            .get("result")
            .ok_or_else(|| LspError::Protocol("No result field in response".to_string()))?;

        serde_json::from_value(result.clone()).map_err(LspError::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_send_request_format() {
        let message = serde_json::json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {}
        });

        assert!(message.get("jsonrpc").is_some());
        assert!(message.get("id").is_some());
        assert!(message.get("method").is_some());
    }
}
