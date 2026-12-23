//! Module `gpui_shell::theme::theme_types`.
//!
//! Domain responsibility: theme appearance preferences, syntax token color overrides,
//! WCAG 2.1 contrast audit reports, and font-scale UI presets for `gpui_shell`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::error::{GpuiShellError, Result};
use crate::theme::theme_engine::{RgbaColor, ThemeAppearance, ThemePalette};

/// User preference selecting light/dark theme or automatic OS polarity tracking.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ThemePreference {
    /// Follow host operating system light/dark mode automatically.
    #[default]
    FollowSystem,
    /// Pin an explicit registered theme ID regardless of OS polarity.
    Fixed(String),
}

/// Syntax-highlighting token category mapped to an RGBA foreground color.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum SyntaxColorToken {
    Keyword,
    Function,
    TypeName,
    StringLiteral,
    NumberLiteral,
    Comment,
    Operator,
    Variable,
}

/// Contrast audit checking primary text and accent inks against surface backgrounds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContrastAuditReport {
    pub appearance: ThemeAppearance,
    pub text_on_canvas_ratio: f64,
    pub text_on_surface_ratio: f64,
    pub accent_ink_on_accent_ratio: f64,
    pub meets_aa_normal_text: bool,
}

impl ContrastAuditReport {
    /// Evaluates WCAG 2.1 contrast ratios across the semantic surface/ink pairs of `palette`.
    #[must_use]
    pub fn audit(appearance: ThemeAppearance, palette: &ThemePalette) -> Self {
        let text_on_canvas_ratio = palette.text_primary.contrast_ratio(palette.canvas);
        let text_on_surface_ratio = palette.text_primary.contrast_ratio(palette.surface);
        let accent_ink_on_accent_ratio = palette.accent_ink.contrast_ratio(palette.accent);
        let meets_aa_normal_text = text_on_canvas_ratio >= 4.5
            && text_on_surface_ratio >= 4.5
            && accent_ink_on_accent_ratio >= 4.5;
        Self {
            appearance,
            text_on_canvas_ratio,
            text_on_surface_ratio,
            accent_ink_on_accent_ratio,
            meets_aa_normal_text,
        }
    }
}

/// Typography and density overrides attached to an active UI theme.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ThemeTypographySpec {
    pub ui_font_family: String,
    pub mono_font_family: String,
    pub ui_font_size_px: f32,
    pub editor_font_size_px: f32,
    pub line_height_ratio: f32,
    pub syntax_overrides: BTreeMap<SyntaxColorToken, RgbaColor>,
}

impl Default for ThemeTypographySpec {
    fn default() -> Self {
        Self {
            ui_font_family: "Inter".to_owned(),
            mono_font_family: "JetBrains Mono".to_owned(),
            ui_font_size_px: 13.0,
            editor_font_size_px: 13.5,
            line_height_ratio: 1.5,
            syntax_overrides: BTreeMap::new(),
        }
    }
}

impl ThemeTypographySpec {
    /// Validates font family names, pixel sizes, and line-height bounds.
    pub fn validate(&self) -> Result<()> {
        if self.ui_font_family.trim().is_empty() || self.mono_font_family.trim().is_empty() {
            return Err(GpuiShellError::InvalidState(
                "UI and monospace font families must not be empty".to_owned(),
            ));
        }
        if !self.editor_font_size_px.is_finite()
            || self.editor_font_size_px < 8.0
            || self.editor_font_size_px > 48.0
        {
            return Err(GpuiShellError::InvalidState(
                "editor_font_size_px must be within [8.0, 48.0]".to_owned(),
            ));
        }
        if !self.line_height_ratio.is_finite()
            || self.line_height_ratio < 1.0
            || self.line_height_ratio > 2.5
        {
            return Err(GpuiShellError::InvalidState(
                "line_height_ratio must be within [1.0, 2.5]".to_owned(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audits_palette_contrast_and_validates_typography() -> Result<()> {
        ThemeTypographySpec::default().validate()?;
        let dark = ThemePalette {
            canvas: RgbaColor::from_hex("#0F1117")?,
            surface: RgbaColor::from_hex("#161A22")?,
            surface_elevated: RgbaColor::from_hex("#1E2430")?,
            border: RgbaColor::from_hex("#2C3444")?,
            text_primary: RgbaColor::from_hex("#F1F5F9")?,
            text_secondary: RgbaColor::from_hex("#94A3B8")?,
            accent: RgbaColor::from_hex("#2563EB")?,
            accent_ink: RgbaColor::from_hex("#FFFFFF")?,
            success: RgbaColor::from_hex("#22C55E")?,
            warning: RgbaColor::from_hex("#F59E0B")?,
            danger: RgbaColor::from_hex("#EF4444")?,
        };
        let report = ContrastAuditReport::audit(ThemeAppearance::Dark, &dark);
        assert!(report.meets_aa_normal_text);
        Ok(())
    }
}
