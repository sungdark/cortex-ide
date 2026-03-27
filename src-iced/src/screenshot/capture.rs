//! PNG encoding utilities for screenshot capture
//!
//! Uses the `image` crate to encode raw RGBA data as PNG.

use image::{ImageBuffer, Rgba, RgbaImage};
use std::io::Cursor;

/// Error type for PNG encoding failures
#[derive(Debug)]
pub enum EncodeError {
    /// Image encoding failed
    EncodingError(String),
    /// Invalid dimensions (e.g., zero width/height)
    InvalidDimensions { width: u32, height: u32 },
}

impl std::fmt::Display for EncodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EncodeError::EncodingError(msg) => write!(f, "PNG encoding error: {}", msg),
            EncodeError::InvalidDimensions { width, height } => {
                write!(f, "Invalid dimensions: {}x{}", width, height)
            }
        }
    }
}

impl std::error::Error for EncodeError {}

/// Encode raw RGBA bytes as PNG
///
/// # Arguments
/// * `width` - Width in pixels
/// * `height` - Height in pixels
/// * `rgba` - Raw RGBA pixel data (4 bytes per pixel, row-major order)
///
/// # Returns
/// PNG-encoded bytes on success, or an error
///
/// # Example
/// ```ignore
/// let rgba_data = vec![255u8; 100 * 100 * 4]; // White 100x100 image
/// let png = encode_png(100, 100, &rgba_data)?;
/// ```
pub fn encode_png(width: u32, height: u32, rgba: &[u8]) -> Result<Vec<u8>, EncodeError> {
    // Validate dimensions
    if width == 0 || height == 0 {
        return Err(EncodeError::InvalidDimensions { width, height });
    }

    // Calculate expected size
    let expected_size = (width * height * 4) as usize;
    if rgba.len() != expected_size {
        return Err(EncodeError::EncodingError(format!(
            "Expected {} bytes for {}x{} image, got {}",
            expected_size,
            width,
            height,
            rgba.len()
        )));
    }

    // Create a buffer for the image
    let mut buffer: RgbaImage = ImageBuffer::new(width, height);

    // Copy RGBA data into the buffer
    // Note: Iced produces top-to-bottom, left-to-right, which matches RgbaImage
    for (i, pixel) in buffer.pixels_mut().enumerate() {
        let offset = i * 4;
        let r = rgba.get(offset).copied().unwrap_or(0);
        let g = rgba.get(offset + 1).copied().unwrap_or(0);
        let b = rgba.get(offset + 2).copied().unwrap_or(0);
        let a = rgba.get(offset + 3).copied().unwrap_or(255);
        *pixel = Rgba([r, g, b, a]);
    }

    // Encode as PNG
    let mut cursor = Cursor::new(Vec::new());
    buffer
        .write_to(&mut cursor, image::ImageFormat::Png)
        .map_err(|e| EncodeError::EncodingError(e.to_string()))?;

    Ok(cursor.into_inner())
}

/// Encode a screenshot region as PNG
///
/// This is a convenience function that extracts a region from RGBA data
/// and encodes it directly.
///
/// # Arguments
/// * `width` - Total width of the source image
/// * `height` - Total height of the source image
/// * `rgba` - Raw RGBA pixel data
/// * `region_x` - X coordinate of region start
/// * `region_y` - Y coordinate of region start
/// * `region_w` - Width of region
/// * `region_h` - Height of region
pub fn encode_region(
    width: u32,
    height: u32,
    rgba: &[u8],
    region_x: u32,
    region_y: u32,
    region_w: u32,
    region_h: u32,
) -> Result<Vec<u8>, EncodeError> {
    // Validate dimensions
    if region_x + region_w > width || region_y + region_h > height {
        return Err(EncodeError::EncodingError(
            "Region extends beyond image bounds".to_string(),
        ));
    }

    // Extract region
    let mut region_rgba = Vec::with_capacity((region_w * region_h * 4) as usize);
    for y in region_y..region_y + region_h {
        for x in region_x..region_x + region_w {
            let offset = ((y * width + x) * 4) as usize;
            region_rgba.extend_from_slice(&rgba[offset..offset + 4]);
        }
    }

    encode_png(region_w, region_h, &region_rgba)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encode_simple_image() {
        let rgba = [255u8, 0, 0, 255].repeat(4);
        let png = encode_png(2, 2, &rgba).unwrap();

        assert_eq!(&png[0..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
    }

    #[test]
    fn test_encode_zero_width_error() {
        let rgba = vec![0u8; 100];
        let result = encode_png(0, 10, &rgba);
        assert!(matches!(result, Err(EncodeError::InvalidDimensions { .. })));
    }

    #[test]
    fn test_encode_zero_height_error() {
        let rgba = vec![0u8; 100];
        let result = encode_png(10, 0, &rgba);
        assert!(matches!(result, Err(EncodeError::InvalidDimensions { .. })));
    }

    #[test]
    fn test_encode_wrong_size_error() {
        let rgba = vec![0u8; 10]; // Wrong size
        let result = encode_png(2, 2, &rgba);
        assert!(matches!(result, Err(EncodeError::EncodingError(_))));
    }

    #[test]
    fn test_encode_region() {
        // 4x4 white image
        let rgba = vec![255u8; 64]; // 16 pixels * 4 bytes
        let png = encode_region(4, 4, &rgba, 1, 1, 2, 2).unwrap();

        // Should be a valid PNG
        assert_eq!(&png[0..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
    }

    #[test]
    fn test_encode_region_out_of_bounds() {
        let rgba = vec![255u8; 64];
        let result = encode_region(4, 4, &rgba, 2, 2, 10, 10);
        assert!(matches!(result, Err(EncodeError::EncodingError(_))));
    }
}
