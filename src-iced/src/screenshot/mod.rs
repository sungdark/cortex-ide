//! Screenshot module for capturing and encoding window screenshots
//!
//! This module provides functionality for capturing screenshots of the Iced window
//! and encoding them as PNG images for use by the API server.

mod capture;

use std::sync::{Arc, Mutex};

pub use capture::{encode_png, encode_region};

/// Raw screenshot data captured from Iced window
#[derive(Debug, Clone)]
pub struct Screenshot {
    /// Width of the screenshot in pixels
    pub width: u32,
    /// Height of the screenshot in pixels
    pub height: u32,
    /// Raw RGBA pixel data (4 bytes per pixel)
    pub rgba: Vec<u8>,
}

impl Screenshot {
    /// Create a new screenshot from raw RGBA data
    pub fn new(width: u32, height: u32, rgba: Vec<u8>) -> Self {
        Self {
            width,
            height,
            rgba,
        }
    }

    /// Encode the screenshot as PNG
    pub fn to_png(&self) -> Result<Vec<u8>, capture::EncodeError> {
        encode_png(self.width, self.height, &self.rgba)
    }
}

/// Shared screenshot state for thread-safe access
pub type SharedScreenshot = Arc<Mutex<Option<Screenshot>>>;

/// Create a new shared screenshot state
pub fn new_shared_screenshot() -> SharedScreenshot {
    Arc::new(Mutex::new(None))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_screenshot_creation() {
        let width = 100u32;
        let height = 50u32;
        let rgba = vec![255u8; 100 * 50 * 4];

        let screenshot = Screenshot::new(width, height, rgba);

        assert_eq!(screenshot.width, 100);
        assert_eq!(screenshot.height, 50);
        assert_eq!(screenshot.rgba.len(), 100 * 50 * 4);
    }

    #[test]
    fn test_screenshot_encode_png() {
        // Create a minimal 2x2 RGBA image
        let width = 2u32;
        let height = 2u32;
        let rgba = vec![
            255, 0, 0, 255, // red
            0, 255, 0, 255, // green
            0, 0, 255, 255, // blue
            255, 255, 0, 255, // yellow
        ];

        let screenshot = Screenshot::new(width, height, rgba);
        let png = screenshot.to_png();
        assert!(png.is_ok());

        // PNG should start with signature
        let data = png.unwrap();
        assert!(&data[0..8] == &[137, 80, 78, 71, 13, 10, 26, 10]);
    }

    #[test]
    fn test_shared_screenshot() {
        let shared = new_shared_screenshot();

        // Initially empty
        assert!(shared.lock().unwrap().is_none());

        // Store a screenshot
        let screenshot = Screenshot::new(10, 10, vec![0u8; 400]);
        *shared.lock().unwrap() = Some(screenshot);

        // Retrieve it
        let guard = shared.lock().unwrap();
        assert!(guard.is_some());
        assert_eq!(guard.as_ref().unwrap().width, 10);
    }
}
