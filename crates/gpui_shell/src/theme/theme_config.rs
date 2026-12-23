//! Module `gpui_shell::theme::theme_config`.
//!
//! Domain responsibility: user theme selection, system light/dark polarity sync,
//! font typography scaling, and WCAG AA contrast validation enforcement.

use serde::{Deserialize, Serialize};

use crate::error::{GpuiShellError, Result};
use crate::theme::theme_types::{ThemePreference, ThemeTypographySpec};

/// Complete appearance and typography configuration for the GPUI desktop shell.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ThemeConfig {
    pub preference: ThemePreference,
    pub light_theme_id: String,
    pub dark_theme_id: String,
    pub typography: ThemeTypographySpec,
    pub ui_zoom_factor: f32,
    pub enforce_wcag_aa: bool,
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            preference: ThemePreference::FollowSystem,
            light_theme_id: "antigravity-light".to_owned(),
            dark_theme_id: "antigravity-dark".to_owned(),
            typography: ThemeTypographySpec::default(),
            ui_zoom_factor: 1.0,
            enforce_wcag_aa: true,
        }
    }
}

impl ThemeConfig {
    /// Resolves which registered theme ID to activate given OS dark-mode status.
    #[must_use]
    pub fn resolve_theme_id(&self, os_is_dark: bool) -> &str {
        match &self.preference {
            ThemePreference::Fixed(id) => id,
            ThemePreference::FollowSystem => {
                if os_is_dark {
                    &self.dark_theme_id
                } else {
                    &self.light_theme_id
                }
            }
        }
    }

    /// Validates theme IDs, zoom scale bounds, and typography specs.
    pub fn validate(&self) -> Result<()> {
        if self.light_theme_id.trim().is_empty() || self.dark_theme_id.trim().is_empty() {
            return Err(GpuiShellError::InvalidState(
                "light_theme_id and dark_theme_id cannot be empty".to_owned(),
            ));
        }
        if !self.ui_zoom_factor.is_finite()
            || self.ui_zoom_factor < 0.5
            || self.ui_zoom_factor > 3.0
        {
            return Err(GpuiShellError::InvalidState(
                "ui_zoom_factor must be finite within [0.5, 3.0]".to_owned(),
            ));
        }
        if self.typography.ui_font_family.trim().is_empty()
            || self.typography.mono_font_family.trim().is_empty()
        {
            return Err(GpuiShellError::InvalidState(
                "typography font family names cannot be empty".to_owned(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_theme_by_system_polarity_and_validates_zoom() -> Result<()> {
        let cfg = ThemeConfig::default();
        cfg.validate()?;
        assert_eq!(cfg.resolve_theme_id(true), "antigravity-dark");
        assert_eq!(cfg.resolve_theme_id(false), "antigravity-light");

        let fixed = ThemeConfig {
            preference: ThemePreference::Fixed("nord-storm".to_owned()),
            ..cfg.clone()
        };
        assert_eq!(fixed.resolve_theme_id(false), "nord-storm");

        let bad_zoom = ThemeConfig {
            ui_zoom_factor: 5.0,
            ..cfg
        };
        assert!(bad_zoom.validate().is_err());
        Ok(())
    }
}
