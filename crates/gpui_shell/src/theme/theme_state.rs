//! Module `gpui_shell::theme::theme_state`.
//!
//! Domain responsibility: resolved active theme selection (tracking OS dark-mode
//! toggles, effective UI zoom scale, and revision counters for GPU glyph/palette
//! cache invalidation).

use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::theme::theme_config::ThemeConfig;
use crate::theme::theme_engine::ThemeAppearance;

/// Active theme runtime state shared across `gpui_shell` views.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ThemeState {
    pub active_theme_id: String,
    pub appearance: ThemeAppearance,
    pub system_is_dark: bool,
    pub effective_zoom: f32,
    pub theme_revision: u64,
}

impl ThemeState {
    /// Resolves initial [`ThemeState`] from `config` and current OS dark-mode flag.
    pub fn from_config(config: &ThemeConfig, system_is_dark: bool) -> Result<Self> {
        config.validate()?;
        let active_theme_id = config.resolve_active_theme_id(system_is_dark).to_owned();
        let appearance = if active_theme_id == config.dark_theme_id {
            ThemeAppearance::Dark
        } else {
            ThemeAppearance::Light
        };

        Ok(Self {
            active_theme_id,
            appearance,
            system_is_dark,
            effective_zoom: config.ui_zoom_factor,
            theme_revision: 1,
        })
    }

    /// Re-evaluates active theme when the host OS toggles light/dark appearance.
    /// Returns `true` when the resolved theme ID actually changed.
    pub fn sync_system_appearance(&mut self, config: &ThemeConfig, system_is_dark: bool) -> bool {
        self.system_is_dark = system_is_dark;
        let resolved = config.resolve_active_theme_id(system_is_dark);
        if resolved != self.active_theme_id {
            self.active_theme_id = resolved.to_owned();
            self.appearance = if resolved == config.dark_theme_id {
                ThemeAppearance::Dark
            } else {
                ThemeAppearance::Light
            };
            self.theme_revision = self.theme_revision.saturating_add(1);
            return true;
        }
        false
    }

    /// Adjusts UI zoom clamped within `[0.5, 2.5]` and bumps revision when changed.
    pub fn set_zoom_clamped(&mut self, zoom: f32) -> f32 {
        let clamped = if zoom.is_finite() {
            zoom.clamp(0.5, 2.5)
        } else {
            1.0
        };
        if (clamped - self.effective_zoom).abs() > 0.001 {
            self.effective_zoom = clamped;
            self.theme_revision = self.theme_revision.saturating_add(1);
        }
        self.effective_zoom
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_dark_toggle_updates_active_theme_and_revision() {
        let cfg = ThemeConfig::default();
        let mut st = ThemeState::from_config(&cfg, true).ok();
        assert!(st.is_some());
        if let Some(ref mut state) = st {
            assert_eq!(state.appearance, ThemeAppearance::Dark);
            assert!(state.sync_system_appearance(&cfg, false));
            assert_eq!(state.appearance, ThemeAppearance::Light);
            assert_eq!(state.theme_revision, 2);
            assert!((state.set_zoom_clamped(5.0) - 2.5).abs() < 0.001);
            assert_eq!(state.theme_revision, 3);
        }
    }
}
