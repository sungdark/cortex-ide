//! Editor-specific design tokens from Figma Node 1060:33326

use iced::Color;

// Background colors
pub const BG: Color = Color::from_rgb8(0x14, 0x14, 0x15); // #141415 - Main background
pub const SURFACE_1: Color = Color::from_rgb8(0x1c, 0x1c, 0x1d); // #1c1c1d - Panels, sidebar
pub const SURFACE_2: Color = Color::from_rgb8(0x2e, 0x2f, 0x31); // #2e2f31 - Button pressed, active tab

// Text colors
pub const TEXT_PRIMARY: Color = Color::from_rgb8(0xfc, 0xfc, 0xfc); // #fcfcfc - Primary text
pub const TEXT_SECONDARY: Color = Color::from_rgb8(0x98, 0x98, 0x9a); // #98989a - Secondary text

// Status colors
pub const ERROR: Color = Color::from_rgb8(0xed, 0x34, 0x34); // #ed3434 - Error indicator
pub const WARNING: Color = Color::from_rgb8(0xfe, 0xab, 0x78); // #feab78 - Warning marker

// Spacing constants (from Figma variables)
pub const SPACING_LARGE: f32 = 12.0; // VariableID:241:4833
pub const SPACING_MEDIUM: f32 = 8.0; // VariableID:241:4870
pub const SPACING_SMALL: f32 = 4.0; // VariableID:241:4841
pub const SPACING_GAP: f32 = 6.0; // VariableID:241:4866
