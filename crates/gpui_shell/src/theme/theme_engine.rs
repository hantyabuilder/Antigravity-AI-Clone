//! Color token registry and WCAG 2.1 contrast validation for light and dark GPU shell themes.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{GpuiShellError, Result};

/// 8-bit sRGB color with alpha channel, directly convertible to WGSL shader uniforms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RgbaColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl RgbaColor {
    /// Parses a `#RRGGBB` or `#RRGGBBAA` hexadecimal color string.
    pub fn from_hex(hex: &str) -> Result<Self> {
        let trimmed = hex.trim().strip_prefix('#').unwrap_or(hex.trim());
        match trimmed.len() {
            6 => Ok(Self {
                r: parse_hex_byte(&trimmed[0..2])?,
                g: parse_hex_byte(&trimmed[2..4])?,
                b: parse_hex_byte(&trimmed[4..6])?,
                a: 255,
            }),
            8 => Ok(Self {
                r: parse_hex_byte(&trimmed[0..2])?,
                g: parse_hex_byte(&trimmed[2..4])?,
                b: parse_hex_byte(&trimmed[4..6])?,
                a: parse_hex_byte(&trimmed[6..8])?,
            }),
            _ => Err(GpuiShellError::Protocol(format!(
                "invalid hex color '{hex}', expected #RRGGBB or #RRGGBBAA"
            ))),
        }
    }

    /// Converts channels into normalized `[0.0, 1.0]` floats suitable for `wgpu` uniform buffers.
    #[must_use]
    pub fn to_normalized_f32(self) -> [f32; 4] {
        [
            f32::from(self.r) / 255.0,
            f32::from(self.g) / 255.0,
            f32::from(self.b) / 255.0,
            f32::from(self.a) / 255.0,
        ]
    }

    /// Computes WCAG 2.1 relative luminance in `[0.0, 1.0]`.
    #[must_use]
    pub fn relative_luminance(self) -> f64 {
        let r = linearize_channel(self.r);
        let g = linearize_channel(self.g);
        let b = linearize_channel(self.b);
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    /// Computes WCAG 2.1 contrast ratio in `[1.0, 21.0]` between two opaque colors.
    #[must_use]
    pub fn contrast_ratio(self, other: Self) -> f64 {
        let l1 = self.relative_luminance();
        let l2 = other.relative_luminance();
        let (bright, dark) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
        (bright + 0.05) / (dark + 0.05)
    }
}

/// Polarity of a registered shell theme.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeAppearance {
    Light,
    Dark,
}

/// Semantic surface, ink, and accent palette shared across editor and mission control panes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemePalette {
    pub canvas: RgbaColor,
    pub surface: RgbaColor,
    pub surface_elevated: RgbaColor,
    pub border: RgbaColor,
    pub text_primary: RgbaColor,
    pub text_secondary: RgbaColor,
    pub accent: RgbaColor,
    pub accent_ink: RgbaColor,
    pub success: RgbaColor,
    pub warning: RgbaColor,
    pub danger: RgbaColor,
}

/// Complete named theme definition stored inside [`ThemeEngine`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeDefinition {
    pub id: String,
    pub label: String,
    pub appearance: ThemeAppearance,
    pub palette: ThemePalette,
}

/// Theme registry enforcing WCAG AA contrast validation on active palettes.
#[derive(Debug, Clone)]
pub struct ThemeEngine {
    themes: BTreeMap<String, ThemeDefinition>,
    active_id: String,
}

impl ThemeEngine {
    /// Initializes the engine with crisp default Light and Dark themes.
    pub fn with_defaults() -> Result<Self> {
        let light = ThemeDefinition {
            id: "antigravity-light".to_owned(),
            label: "Antigravity Light".to_owned(),
            appearance: ThemeAppearance::Light,
            palette: ThemePalette {
                canvas: RgbaColor::from_hex("#FAFAFA")?,
                surface: RgbaColor::from_hex("#FFFFFF")?,
                surface_elevated: RgbaColor::from_hex("#F4F4F5")?,
                border: RgbaColor::from_hex("#E4E4E7")?,
                text_primary: RgbaColor::from_hex("#18181B")?,
                text_secondary: RgbaColor::from_hex("#52525B")?,
                accent: RgbaColor::from_hex("#0F766E")?,
                accent_ink: RgbaColor::from_hex("#FFFFFF")?,
                success: RgbaColor::from_hex("#15803D")?,
                warning: RgbaColor::from_hex("#B45309")?,
                danger: RgbaColor::from_hex("#B91C1C")?,
            },
        };
        let dark = ThemeDefinition {
            id: "antigravity-dark".to_owned(),
            label: "Antigravity Dark".to_owned(),
            appearance: ThemeAppearance::Dark,
            palette: ThemePalette {
                canvas: RgbaColor::from_hex("#0D1014")?,
                surface: RgbaColor::from_hex("#13171D")?,
                surface_elevated: RgbaColor::from_hex("#1B2028")?,
                border: RgbaColor::from_hex("#272D36")?,
                text_primary: RgbaColor::from_hex("#F4F4F5")?,
                text_secondary: RgbaColor::from_hex("#A1A1AA")?,
                accent: RgbaColor::from_hex("#2DD4BF")?,
                accent_ink: RgbaColor::from_hex("#091111")?,
                success: RgbaColor::from_hex("#4ADE80")?,
                warning: RgbaColor::from_hex("#FBBF24")?,
                danger: RgbaColor::from_hex("#F87171")?,
            },
        };
        let mut themes = BTreeMap::new();
        themes.insert(light.id.clone(), light);
        themes.insert(dark.id.clone(), dark);
        Ok(Self {
            themes,
            active_id: "antigravity-dark".to_owned(),
        })
    }

    /// Registers a custom theme after verifying minimum WCAG AA contrast for primary text.
    pub fn register_theme(&mut self, theme: ThemeDefinition) -> Result<()> {
        let ratio = theme
            .palette
            .text_primary
            .contrast_ratio(theme.palette.surface);
        if ratio < 4.5 {
            return Err(GpuiShellError::InvalidState(format!(
                "theme '{}' primary text contrast {ratio:.2} falls below WCAG AA 4.5",
                theme.id
            )));
        }
        self.themes.insert(theme.id.clone(), theme);
        Ok(())
    }

    /// Switches the active theme by ID.
    pub fn set_active(&mut self, theme_id: &str) -> Result<&ThemeDefinition> {
        if !self.themes.contains_key(theme_id) {
            return Err(GpuiShellError::NotFound(format!(
                "theme '{theme_id}' is not registered"
            )));
        }
        self.active_id = theme_id.to_owned();
        debug!(target: "gpui_shell", theme = theme_id, "switched active theme");
        self.active()
    }

    /// Returns the currently active theme definition.
    pub fn active(&self) -> Result<&ThemeDefinition> {
        self.themes.get(&self.active_id).ok_or_else(|| {
            GpuiShellError::NotFound(format!("active theme '{}' missing", self.active_id))
        })
    }
}

fn parse_hex_byte(pair: &str) -> Result<u8> {
    u8::from_str_radix(pair, 16)
        .map_err(|_| GpuiShellError::Protocol(format!("invalid hex byte '{pair}'")))
}

fn linearize_channel(channel: u8) -> f64 {
    let s = f64::from(channel) / 255.0;
    if s <= 0.03928 {
        s / 12.92
    } else {
        ((s + 0.055) / 1.055).powf(2.4)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_default_theme_contrast_and_rejects_low_contrast() -> Result<()> {
        let mut engine = ThemeEngine::with_defaults()?;
        let dark = engine.active()?;
        assert!(dark.palette.text_primary.contrast_ratio(dark.palette.surface) >= 4.5);
        assert!(dark.palette.accent_ink.contrast_ratio(dark.palette.accent) >= 4.5);

        let light = engine.set_active("antigravity-light")?;
        assert!(light.palette.text_primary.contrast_ratio(light.palette.surface) >= 4.5);

        let mut bad = light.clone();
        bad.id = "low-contrast".to_owned();
        bad.palette.text_primary = RgbaColor::from_hex("#EEEEEE")?;
        assert!(engine.register_theme(bad).is_err());
        Ok(())
    }
}
