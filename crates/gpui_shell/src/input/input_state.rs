//! Module `gpui_shell::input::input_state`.
//!
//! Domain responsibility: tracked pointer position, active modifier mask,
//! smooth scroll accumulator, and ongoing IME composition snapshot.

use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::input::input_config::InputConfig;
use crate::input::input_engine::{ImeComposition, Modifiers, PointerButton};
use crate::input::input_types::PointerDragSession;

/// Mutable user-input state maintained per window inside `gpui_shell`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputState {
    pub modifiers: Modifiers,
    pub pointer_x: f32,
    pub pointer_y: f32,
    pub pressed_buttons: Vec<PointerButton>,
    pub active_drag: Option<PointerDragSession>,
    pub scroll_accum_x: f32,
    pub scroll_accum_y: f32,
    pub ime: Option<ImeComposition>,
}

impl Default for InputState {
    fn default() -> Self {
        Self {
            modifiers: Modifiers(0),
            pointer_x: 0.0,
            pointer_y: 0.0,
            pressed_buttons: Vec::new(),
            active_drag: None,
            scroll_accum_x: 0.0,
            scroll_accum_y: 0.0,
            ime: None,
        }
    }
}

impl InputState {
    /// Initializes input state validated against `config`.
    pub fn from_config(config: &InputConfig) -> Result<Self> {
        config.validate()?;
        Ok(Self::default())
    }

    /// Updates cursor location and updates any active drag delta.
    pub fn move_pointer(&mut self, x: f32, y: f32) {
        if x.is_finite() && y.is_finite() {
            self.pointer_x = x;
            self.pointer_y = y;
            if let Some(ref mut drag) = self.active_drag {
                drag.last_x = x;
                drag.last_y = y;
            }
        }
    }

    /// Accumulates smooth wheel/trackpad scroll deltas scaled by `config`.
    pub fn push_scroll(&mut self, config: &InputConfig, dx: f32, dy: f32) {
        if !dx.is_finite() || !dy.is_finite() {
            return;
        }
        let sign = if config.natural_scrolling { -1.0 } else { 1.0 };
        self.scroll_accum_x += dx * config.scroll.horizontal_multiplier * sign;
        self.scroll_accum_y += dy * config.scroll.vertical_multiplier * sign;
    }

    /// Drains whole discrete scroll steps (`step_px`) while retaining sub-pixel remainder.
    #[must_use]
    pub fn drain_scroll_steps(&mut self, step_px: f32) -> (i32, i32) {
        if !step_px.is_finite() || step_px <= 0.0 {
            return (0, 0);
        }
        let steps_x = (self.scroll_accum_x / step_px).trunc() as i32;
        let steps_y = (self.scroll_accum_y / step_px).trunc() as i32;
        self.scroll_accum_x -= (steps_x as f32) * step_px;
        self.scroll_accum_y -= (steps_y as f32) * step_px;
        (steps_x, steps_y)
    }

    /// Clears active modifiers and pressed buttons on window blur.
    pub fn clear_on_blur(&mut self) {
        self.modifiers = Modifiers(0);
        self.pressed_buttons.clear();
        self.active_drag = None;
        self.ime = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smooth_scroll_accumulator_retains_fractional_remainder() {
        let cfg = InputConfig::default();
        let mut st = InputState::from_config(&cfg).ok();
        assert!(st.is_some());
        if let Some(ref mut state) = st {
            state.push_scroll(&cfg, 0.0, 25.0);
            let (_, y_steps) = state.drain_scroll_steps(20.0);
            assert_eq!(y_steps, 1);
            assert!((state.scroll_accum_y - 5.0).abs() < 0.01);
        }
    }
}
