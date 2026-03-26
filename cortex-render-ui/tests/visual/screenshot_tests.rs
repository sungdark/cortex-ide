use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct ScreenshotConfig {
    pub width: u32,
    pub height: u32,
    pub scale_factor: f32,
    pub output_dir: PathBuf,
    pub baseline_dir: PathBuf,
}

impl Default for ScreenshotConfig {
    fn default() -> Self {
        Self {
            width: 1920,
            height: 1080,
            scale_factor: 1.0,
            output_dir: PathBuf::from("tests/visual/screenshots/current"),
            baseline_dir: PathBuf::from("tests/visual/screenshots/baseline"),
        }
    }
}

impl ScreenshotConfig {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            ..Default::default()
        }
    }

    pub fn with_scale(mut self, scale: f32) -> Self {
        self.scale_factor = scale;
        self
    }

    pub fn output_path(&self, name: &str) -> PathBuf {
        self.output_dir.join(format!("{}.png", name))
    }

    pub fn baseline_path(&self, name: &str) -> PathBuf {
        self.baseline_dir.join(format!("{}.png", name))
    }
}

#[derive(Debug, Clone)]
pub struct ScreenshotTest {
    pub name: String,
    pub config: ScreenshotConfig,
    pub tolerance: f32,
}

impl ScreenshotTest {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            config: ScreenshotConfig::default(),
            tolerance: 0.0,
        }
    }

    pub fn with_config(mut self, config: ScreenshotConfig) -> Self {
        self.config = config;
        self
    }

    pub fn with_tolerance(mut self, tolerance: f32) -> Self {
        self.tolerance = tolerance;
        self
    }

    pub fn dimensions(mut self, width: u32, height: u32) -> Self {
        self.config.width = width;
        self.config.height = height;
        self
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PixelComparison {
    pub x: u32,
    pub y: u32,
    pub expected_r: u8,
    pub expected_g: u8,
    pub expected_b: u8,
    pub expected_a: u8,
    pub actual_r: u8,
    pub actual_g: u8,
    pub actual_b: u8,
    pub actual_a: u8,
}

impl PixelComparison {
    pub fn diff(&self) -> f32 {
        let r_diff = (self.expected_r as i32 - self.actual_r as i32).abs() as f32;
        let g_diff = (self.expected_g as i32 - self.actual_g as i32).abs() as f32;
        let b_diff = (self.expected_b as i32 - self.actual_b as i32).abs() as f32;
        let a_diff = (self.expected_a as i32 - self.actual_a as i32).abs() as f32;

        (r_diff + g_diff + b_diff + a_diff) / (255.0 * 4.0)
    }

    pub fn matches(&self, tolerance: f32) -> bool {
        self.diff() <= tolerance
    }
}

#[derive(Debug, Clone)]
pub struct ScreenshotDiff {
    pub test_name: String,
    pub total_pixels: u64,
    pub matching_pixels: u64,
    pub different_pixels: u64,
    pub max_diff: f32,
    pub avg_diff: f32,
}

impl ScreenshotDiff {
    pub fn match_percentage(&self) -> f32 {
        if self.total_pixels == 0 {
            return 100.0;
        }
        (self.matching_pixels as f64 / self.total_pixels as f64 * 100.0) as f32
    }

    pub fn passes(&self, tolerance: f32) -> bool {
        self.max_diff <= tolerance && self.match_percentage() >= 99.9
    }
}

#[derive(Debug, Clone)]
pub struct VisualTestResult {
    pub test_name: String,
    pub passed: bool,
    pub diff: Option<ScreenshotDiff>,
    pub error_message: Option<String>,
}

impl VisualTestResult {
    pub fn passed(test_name: impl Into<String>) -> Self {
        Self {
            test_name: test_name.into(),
            passed: true,
            diff: None,
            error_message: None,
        }
    }

    pub fn failed(test_name: impl Into<String>, diff: ScreenshotDiff) -> Self {
        Self {
            test_name: test_name.into(),
            passed: false,
            diff: Some(diff),
            error_message: Some(format!(
                "Visual regression: {}% match (max diff: {:.4})",
                diff.match_percentage(),
                diff.max_diff
            )),
        }
    }

    pub fn error(test_name: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            test_name: test_name.into(),
            passed: false,
            diff: None,
            error_message: Some(message.into()),
        }
    }
}

pub fn compare_pixels(
    expected: &[u8],
    actual: &[u8],
    width: u32,
    height: u32,
    tolerance: f32,
) -> ScreenshotDiff {
    let total_pixels = width as u64 * height as u64;
    let mut matching_pixels = 0u64;
    let mut max_diff = 0.0f32;
    let mut total_diff = 0.0f32;

    for (i, chunk) in expected.chunks(4).zip(actual.chunks(4)).enumerate() {
        let (exp, act) = chunk;
        let comparison = PixelComparison {
            x: (i as u32) % width,
            y: (i as u32) / width,
            expected_r: exp[0],
            expected_g: exp[1],
            expected_b: exp[2],
            expected_a: exp[3],
            actual_r: act[0],
            actual_g: act[1],
            actual_b: act[2],
            actual_a: act[3],
        };

        let diff = comparison.diff();
        if diff <= tolerance {
            matching_pixels += 1;
        }

        max_diff = max_diff.max(diff);
        total_diff += diff;
    }

    let different_pixels = total_pixels - matching_pixels;
    let avg_diff = total_diff / total_pixels as f32;

    ScreenshotDiff {
        test_name: String::new(),
        total_pixels,
        matching_pixels,
        different_pixels,
        max_diff,
        avg_diff,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screenshot_config_default() {
        let config = ScreenshotConfig::default();
        assert_eq!(config.width, 1920);
        assert_eq!(config.height, 1080);
        assert_eq!(config.scale_factor, 1.0);
    }

    #[test]
    fn screenshot_config_new() {
        let config = ScreenshotConfig::new(800, 600);
        assert_eq!(config.width, 800);
        assert_eq!(config.height, 600);
    }

    #[test]
    fn screenshot_config_output_path() {
        let config = ScreenshotConfig::default();
        let path = config.output_path("test_screenshot");
        assert!(path.to_str().unwrap().contains("test_screenshot.png"));
    }

    #[test]
    fn screenshot_test_new() {
        let test = ScreenshotTest::new("my_test");
        assert_eq!(test.name, "my_test");
        assert_eq!(test.tolerance, 0.0);
    }

    #[test]
    fn screenshot_test_with_tolerance() {
        let test = ScreenshotTest::new("test").with_tolerance(0.05);
        assert!((test.tolerance - 0.05).abs() < f32::EPSILON);
    }

    #[test]
    fn screenshot_test_dimensions() {
        let test = ScreenshotTest::new("test").dimensions(1024, 768);
        assert_eq!(test.config.width, 1024);
        assert_eq!(test.config.height, 768);
    }

    #[test]
    fn pixel_comparison_identical() {
        let comparison = PixelComparison {
            x: 0,
            y: 0,
            expected_r: 100,
            expected_g: 150,
            expected_b: 200,
            expected_a: 255,
            actual_r: 100,
            actual_g: 150,
            actual_b: 200,
            actual_a: 255,
        };
        assert_eq!(comparison.diff(), 0.0);
        assert!(comparison.matches(0.0));
    }

    #[test]
    fn pixel_comparison_different() {
        let comparison = PixelComparison {
            x: 0,
            y: 0,
            expected_r: 100,
            expected_g: 150,
            expected_b: 200,
            expected_a: 255,
            actual_r: 100,
            actual_g: 150,
            actual_b: 200,
            actual_a: 250,
        };
        assert!(comparison.diff() > 0.0);
        assert!(comparison.matches(0.02));
        assert!(!comparison.matches(0.0));
    }

    #[test]
    fn screenshot_diff_match_percentage() {
        let diff = ScreenshotDiff {
            test_name: "test".to_string(),
            total_pixels: 100,
            matching_pixels: 95,
            different_pixels: 5,
            max_diff: 0.1,
            avg_diff: 0.02,
        };
        assert!((diff.match_percentage() - 95.0).abs() < f32::EPSILON);
    }

    #[test]
    fn screenshot_diff_passes() {
        let diff = ScreenshotDiff {
            test_name: "test".to_string(),
            total_pixels: 100,
            matching_pixels: 100,
            different_pixels: 0,
            max_diff: 0.01,
            avg_diff: 0.0,
        };
        assert!(diff.passes(0.01));

        let diff2 = ScreenshotDiff {
            test_name: "test".to_string(),
            total_pixels: 100,
            matching_pixels: 99,
            different_pixels: 1,
            max_diff: 0.1,
            avg_diff: 0.01,
        };
        assert!(!diff2.passes(0.05));
    }

    #[test]
    fn visual_test_result_passed() {
        let result = VisualTestResult::passed("test");
        assert!(result.passed);
        assert!(result.error_message.is_none());
    }

    #[test]
    fn visual_test_result_failed() {
        let diff = ScreenshotDiff {
            test_name: "test".to_string(),
            total_pixels: 100,
            matching_pixels: 90,
            different_pixels: 10,
            max_diff: 0.2,
            avg_diff: 0.05,
        };
        let result = VisualTestResult::failed("test", diff);
        assert!(!result.passed);
        assert!(result.error_message.is_some());
    }

    #[test]
    fn visual_test_result_error() {
        let result = VisualTestResult::error("test", "Failed to capture screenshot");
        assert!(!result.passed);
        assert!(result.error_message.is_some());
    }

    #[test]
    fn compare_pixels_identical() {
        let expected = vec![255u8; 400];
        let actual = vec![255u8; 400];
        let diff = compare_pixels(&expected, &actual, 10, 10, 0.0);

        assert_eq!(diff.total_pixels, 100);
        assert_eq!(diff.matching_pixels, 100);
        assert_eq!(diff.different_pixels, 0);
        assert_eq!(diff.max_diff, 0.0);
        assert!(diff.passes(0.0));
    }

    #[test]
    fn compare_pixels_different() {
        let expected = vec![255u8; 400];
        let actual = vec![0u8; 400];
        let diff = compare_pixels(&expected, &actual, 10, 10, 0.0);

        assert_eq!(diff.total_pixels, 100);
        assert_eq!(diff.matching_pixels, 0);
        assert_eq!(diff.different_pixels, 100);
        assert!(diff.max_diff > 0.9);
        assert!(!diff.passes(0.1));
    }

    #[test]
    fn compare_pixels_partial_match() {
        let mut expected = vec![255u8; 400];
        let mut actual = vec![255u8; 400];

        for i in 0..40 {
            actual[i * 4] = 200;
        }

        let diff = compare_pixels(&expected, &actual, 10, 10, 0.01);

        assert_eq!(diff.total_pixels, 100);
        assert!(diff.matching_pixels < 100);
        assert!(diff.different_pixels > 0);
    }
}
