//! Module `gpui_shell::input::input_engine`.
//!
//! Domain responsibility: input event normalization for keyboard modifiers,
//! multi-click detection, pointer drag state machine, smooth scroll deltas, and
//! IME preedit composition tracking.

use crate::error::{GpuiShellError, Result};
use serde::{Deserialize, Serialize};
use tracing::debug;

/// Bitmask representing active keyboard modifier keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Modifiers(pub u8);

impl Modifiers {
    pub const SHIFT: u8 = 1 << 0;
    pub const CTRL: u8 = 1 << 1;
    pub const ALT: u8 = 1 << 2;
    pub const META: u8 = 1 << 3;

    /// Returns true if the given modifier bit is currently set.
    #[must_use]
    pub fn contains(self, flag: u8) -> bool {
        (self.0 & flag) != 0
    }

    /// Returns a copy with the requested modifier flag enabled or cleared.
    #[must_use]
    pub fn with(self, flag: u8, active: bool) -> Self {
        if active {
            Self(self.0 | flag)
        } else {
            Self(self.0 & !flag)
        }
    }
}

/// Mouse/pointer button identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PointerButton {
    Primary,
    Secondary,
    Middle,
}

/// Active IME composition state during CJK/dead-key input.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImeComposition {
    pub preedit_text: String,
    pub cursor_start: usize,
    pub cursor_end: usize,
}

/// Normalized high-level UI event emitted for layout hit-testing and keybindings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum NormalizedInputEvent {
    KeyDown {
        key: String,
        modifiers: Modifiers,
        repeat: bool,
    },
    KeyUp {
        key: String,
        modifiers: Modifiers,
    },
    PointerDown {
        x: f32,
        y: f32,
        button: PointerButton,
        click_count: u8,
        modifiers: Modifiers,
    },
    PointerMove {
        x: f32,
        y: f32,
        dx: f32,
        dy: f32,
        dragging: bool,
        modifiers: Modifiers,
    },
    PointerUp {
        x: f32,
        y: f32,
        button: PointerButton,
        modifiers: Modifiers,
    },
    Wheel {
        delta_x: f32,
        delta_y: f32,
        modifiers: Modifiers,
    },
    ImeUpdate(Option<ImeComposition>),
    ImeCommit(String),
}

/// Threshold settings governing click chaining and drag activation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputConfig {
    pub double_click_ms: u64,
    pub multi_click_distance_px: f32,
    pub drag_threshold_px: f32,
    pub max_click_count: u8,
}

impl Default for InputConfig {
    fn default() -> Self {
        Self {
            double_click_ms: 420,
            multi_click_distance_px: 6.0,
            drag_threshold_px: 4.0,
            max_click_count: 3,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct LastClick {
    button: PointerButton,
    x: f32,
    y: f32,
    timestamp_ms: u64,
    count: u8,
}

/// Tracks pointer, modifier, drag, and IME state across raw window events.
#[derive(Debug, Clone)]
pub struct InputEngine {
    config: InputConfig,
    modifiers: Modifiers,
    last_pointer: (f32, f32),
    pressed_origin: Option<(PointerButton, f32, f32)>,
    dragging: bool,
    last_click: Option<LastClick>,
    ime: Option<ImeComposition>,
}

impl InputEngine {
    /// Creates a new input normalizer after validating thresholds.
    pub fn new(config: InputConfig) -> Result<Self> {
        if config.double_click_ms == 0 || config.max_click_count == 0 {
            return Err(GpuiShellError::InvalidState(
                "double_click_ms and max_click_count must be greater than zero".to_owned(),
            ));
        }
        if !config.multi_click_distance_px.is_finite()
            || !config.drag_threshold_px.is_finite()
            || config.multi_click_distance_px < 0.0
            || config.drag_threshold_px < 0.0
        {
            return Err(GpuiShellError::InvalidState(
                "pointer distance thresholds must be finite and non-negative".to_owned(),
            ));
        }
        debug!(target: "gpui_shell", "initialized InputEngine");
        Ok(Self {
            config,
            modifiers: Modifiers::default(),
            last_pointer: (0.0, 0.0),
            pressed_origin: None,
            dragging: false,
            last_click: None,
            ime: None,
        })
    }

    /// Replaces active modifier bitmask (e.g., on focus regain or modifier event).
    pub fn set_modifiers(&mut self, modifiers: Modifiers) {
        self.modifiers = modifiers;
    }

    /// Handles a key down event and updates tracked modifier bits for modifier keys.
    pub fn key_down(&mut self, key: &str, repeat: bool) -> NormalizedInputEvent {
        self.update_modifier_from_key(key, true);
        NormalizedInputEvent::KeyDown {
            key: key.to_owned(),
            modifiers: self.modifiers,
            repeat,
        }
    }

    /// Handles a key up event and clears tracked modifier bits for modifier keys.
    pub fn key_up(&mut self, key: &str) -> NormalizedInputEvent {
        self.update_modifier_from_key(key, false);
        NormalizedInputEvent::KeyUp {
            key: key.to_owned(),
            modifiers: self.modifiers,
        }
    }

    /// Processes a pointer press event and calculates multi-click count.
    pub fn pointer_down(
        &mut self,
        x: f32,
        y: f32,
        button: PointerButton,
        timestamp_ms: u64,
    ) -> NormalizedInputEvent {
        let mut click_count = 1u8;
        if let Some(prev) = self.last_click {
            let dt = timestamp_ms.saturating_sub(prev.timestamp_ms);
            let dist = ((x - prev.x).powi(2) + (y - prev.y).powi(2)).sqrt();
            if prev.button == button
                && dt <= self.config.double_click_ms
                && dist <= self.config.multi_click_distance_px
            {
                click_count = if prev.count >= self.config.max_click_count {
                    1
                } else {
                    prev.count.saturating_add(1)
                };
            }
        }
        self.last_click = Some(LastClick {
            button,
            x,
            y,
            timestamp_ms,
            count: click_count,
        });
        self.last_pointer = (x, y);
        self.pressed_origin = Some((button, x, y));
        self.dragging = false;
        NormalizedInputEvent::PointerDown {
            x,
            y,
            button,
            click_count,
            modifiers: self.modifiers,
        }
    }

    /// Processes pointer motion, computing deltas and promoting to drag mode past threshold.
    pub fn pointer_move(&mut self, x: f32, y: f32) -> NormalizedInputEvent {
        let dx = x - self.last_pointer.0;
        let dy = y - self.last_pointer.1;
        self.last_pointer = (x, y);
        if let Some((_, ox, oy)) = self.pressed_origin {
            let dist = ((x - ox).powi(2) + (y - oy).powi(2)).sqrt();
            if dist >= self.config.drag_threshold_px {
                self.dragging = true;
            }
        }
        NormalizedInputEvent::PointerMove {
            x,
            y,
            dx,
            dy,
            dragging: self.dragging,
            modifiers: self.modifiers,
        }
    }

    /// Ends any active press or drag gesture.
    pub fn pointer_up(&mut self, x: f32, y: f32, button: PointerButton) -> NormalizedInputEvent {
        self.last_pointer = (x, y);
        self.pressed_origin = None;
        self.dragging = false;
        NormalizedInputEvent::PointerUp {
            x,
            y,
            button,
            modifiers: self.modifiers,
        }
    }

    /// Normalizes a wheel event, guarding against non-finite deltas.
    pub fn wheel(&self, delta_x: f32, delta_y: f32) -> NormalizedInputEvent {
        let dx = if delta_x.is_finite() { delta_x } else { 0.0 };
        let dy = if delta_y.is_finite() { delta_y } else { 0.0 };
        NormalizedInputEvent::Wheel {
            delta_x: dx,
            delta_y: dy,
            modifiers: self.modifiers,
        }
    }

    /// Updates or clears active IME preedit composition state.
    pub fn set_ime_preedit(&mut self, composition: Option<ImeComposition>) -> NormalizedInputEvent {
        self.ime = composition.clone();
        NormalizedInputEvent::ImeUpdate(composition)
    }

    /// Finalizes active IME composition with committed text.
    pub fn commit_ime(&mut self, text: impl Into<String>) -> NormalizedInputEvent {
        self.ime = None;
        NormalizedInputEvent::ImeCommit(text.into())
    }

    /// Returns whether a pointer drag gesture is currently active.
    #[must_use]
    pub fn is_dragging(&self) -> bool {
        self.dragging
    }

    /// Returns active IME preedit composition if present.
    #[must_use]
    pub fn active_ime(&self) -> Option<&ImeComposition> {
        self.ime.as_ref()
    }

    fn update_modifier_from_key(&mut self, key: &str, down: bool) {
        match key {
            "Shift" | "ShiftLeft" | "ShiftRight" => {
                self.modifiers = self.modifiers.with(Modifiers::SHIFT, down);
            }
            "Control" | "ControlLeft" | "ControlRight" => {
                self.modifiers = self.modifiers.with(Modifiers::CTRL, down);
            }
            "Alt" | "AltLeft" | "AltRight" => {
                self.modifiers = self.modifiers.with(Modifiers::ALT, down);
            }
            "Meta" | "Super" | "MetaLeft" | "MetaRight" => {
                self.modifiers = self.modifiers.with(Modifiers::META, down);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_double_and_triple_clicks_and_wraps() -> Result<()> {
        let mut engine = InputEngine::new(InputConfig::default())?;
        let e1 = engine.pointer_down(100.0, 100.0, PointerButton::Primary, 1000);
        let e2 = engine.pointer_down(101.0, 100.0, PointerButton::Primary, 1200);
        let e3 = engine.pointer_down(102.0, 101.0, PointerButton::Primary, 1400);
        let e4 = engine.pointer_down(102.0, 101.0, PointerButton::Primary, 1550);
        assert!(matches!(e1, NormalizedInputEvent::PointerDown { click_count: 1, .. }));
        assert!(matches!(e2, NormalizedInputEvent::PointerDown { click_count: 2, .. }));
        assert!(matches!(e3, NormalizedInputEvent::PointerDown { click_count: 3, .. }));
        assert!(matches!(e4, NormalizedInputEvent::PointerDown { click_count: 1, .. }));
        Ok(())
    }

    #[test]
    fn promotes_pointer_move_to_drag_and_clears_on_up() -> Result<()> {
        let mut engine = InputEngine::new(InputConfig::default())?;
        engine.pointer_down(10.0, 10.0, PointerButton::Primary, 100);
        let small = engine.pointer_move(11.0, 11.0);
        assert!(matches!(small, NormalizedInputEvent::PointerMove { dragging: false, .. }));
        let far = engine.pointer_move(25.0, 10.0);
        assert!(matches!(far, NormalizedInputEvent::PointerMove { dragging: true, .. }));
        engine.pointer_up(25.0, 10.0, PointerButton::Primary);
        assert!(!engine.is_dragging());
        Ok(())
    }

    #[test]
    fn tracks_modifiers_and_ime_lifecycle() -> Result<()> {
        let mut engine = InputEngine::new(InputConfig::default())?;
        engine.key_down("Control", false);
        let ev = engine.key_down("k", false);
        assert!(matches!(
            ev,
            NormalizedInputEvent::KeyDown { modifiers, .. } if modifiers.contains(Modifiers::CTRL)
        ));
        engine.set_ime_preedit(Some(ImeComposition {
            preedit_text: "nihon".to_owned(),
            cursor_start: 0,
            cursor_end: 5,
        }));
        assert!(engine.active_ime().is_some());
        engine.commit_ime("日本");
        assert!(engine.active_ime().is_none());
        Ok(())
    }
}
