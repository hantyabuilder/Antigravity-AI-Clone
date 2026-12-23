//! Context-scoped multi-chord keybinding dispatcher with priority resolution.

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{GpuiShellError, Result};

/// Keyboard modifier flags normalized across macOS, Linux, and Windows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct KeyModifiers {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub meta: bool,
}

/// Single normalized key press inside a chord sequence.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct KeyStroke {
    /// Lowercase logical key name (e.g. `"k"`, `"enter"`, `"escape"`).
    pub key: String,
    pub modifiers: KeyModifiers,
}

impl KeyStroke {
    /// Constructs a normalized keystroke with lowercase key identifier.
    #[must_use]
    pub fn new(key: impl Into<String>, modifiers: KeyModifiers) -> Self {
        Self {
            key: key.into().to_lowercase(),
            modifiers,
        }
    }

    /// Formats the keystroke for palette hints (e.g. `"Ctrl+Shift+P"`).
    #[must_use]
    pub fn format_display(&self) -> String {
        let mut parts = Vec::with_capacity(5);
        if self.modifiers.ctrl {
            parts.push("Ctrl".to_owned());
        }
        if self.modifiers.alt {
            parts.push("Alt".to_owned());
        }
        if self.modifiers.shift {
            parts.push("Shift".to_owned());
        }
        if self.modifiers.meta {
            parts.push("Meta".to_owned());
        }
        parts.push(self.key.to_uppercase());
        parts.join("+")
    }
}

/// Registered mapping from one or more [`KeyStroke`] chords to a named command action.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyBinding {
    /// Scope filter such as `"global"`, `"editor"`, or `"terminal"`.
    pub context: String,
    pub chords: Vec<KeyStroke>,
    pub action: String,
    /// Higher priority wins when identical chords share the same context.
    pub priority: i32,
}

/// Result emitted when feeding a key press through [`KeybindingsEngine::dispatch`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyMatch {
    /// Full chord sequence matched; execute this action identifier.
    Matched { action: String, binding_context: String },
    /// Partial prefix matched; wait for the next keystroke.
    PendingPrefix { depth: usize },
    /// No binding matched the chord sequence.
    NoMatch,
}

/// Stateful chord resolver supporting scoped keymaps and multi-stroke prefixes.
#[derive(Debug, Clone, Default)]
pub struct KeybindingsEngine {
    bindings: Vec<KeyBinding>,
    pending: Vec<KeyStroke>,
}

impl KeybindingsEngine {
    /// Creates an empty keybindings engine.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a validated keybinding rule.
    pub fn register(&mut self, binding: KeyBinding) -> Result<()> {
        if binding.chords.is_empty() {
            return Err(GpuiShellError::InvalidState(
                "keybinding must define at least one keystroke chord".to_owned(),
            ));
        }
        if binding.action.trim().is_empty() {
            return Err(GpuiShellError::InvalidState(
                "keybinding action cannot be empty".to_owned(),
            ));
        }
        debug!(
            target: "gpui_shell",
            context = %binding.context,
            action = %binding.action,
            chords = binding.chords.len(),
            "registered keybinding"
        );
        self.bindings.push(binding);
        Ok(())
    }

    /// Clears any buffered partial chord prefix.
    pub fn reset_pending(&mut self) {
        self.pending.clear();
    }

    /// Feeds one incoming keystroke against `active_context` plus `"global"` fallback.
    pub fn dispatch(&mut self, stroke: KeyStroke, active_context: &str) -> KeyMatch {
        self.pending.push(stroke);
        let result = self.match_sequence(&self.pending, active_context);
        match result {
            KeyMatch::PendingPrefix { .. } => result,
            KeyMatch::Matched { .. } | KeyMatch::NoMatch => {
                self.pending.clear();
                result
            }
        }
    }

    fn match_sequence(&self, seq: &[KeyStroke], active_context: &str) -> KeyMatch {
        let mut best_exact: Option<&KeyBinding> = None;
        let mut has_prefix = false;

        for binding in &self.bindings {
            if binding.context != active_context && binding.context != "global" {
                continue;
            }
            if binding.chords.len() < seq.len() {
                continue;
            }
            if binding.chords[..seq.len()] != *seq {
                continue;
            }

            if binding.chords.len() == seq.len() {
                let specificity = i32::from(binding.context == active_context);
                let replace = match best_exact {
                    None => true,
                    Some(prev) => {
                        let prev_spec = i32::from(prev.context == active_context);
                        (specificity, binding.priority) > (prev_spec, prev.priority)
                    }
                };
                if replace {
                    best_exact = Some(binding);
                }
            } else {
                has_prefix = true;
            }
        }

        if let Some(binding) = best_exact {
            KeyMatch::Matched {
                action: binding.action.clone(),
                binding_context: binding.context.clone(),
            }
        } else if has_prefix {
            KeyMatch::PendingPrefix { depth: seq.len() }
        } else {
            KeyMatch::NoMatch
        }
    }

    /// Lists human-readable chord labels bound to `action`.
    #[must_use]
    pub fn shortcuts_for_action(&self, action: &str) -> Vec<String> {
        self.bindings
            .iter()
            .filter(|b| b.action == action)
            .map(|b| {
                b.chords
                    .iter()
                    .map(KeyStroke::format_display)
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctrl(key: &str) -> KeyStroke {
        KeyStroke::new(
            key,
            KeyModifiers {
                ctrl: true,
                alt: false,
                shift: false,
                meta: false,
            },
        )
    }

    #[test]
    fn resolves_multi_chord_and_context_precedence() -> Result<()> {
        let mut engine = KeybindingsEngine::new();
        engine.register(KeyBinding {
            context: "global".to_owned(),
            chords: vec![ctrl("k"), ctrl("s")],
            action: "workbench.save_all".to_owned(),
            priority: 1,
        })?;
        engine.register(KeyBinding {
            context: "editor".to_owned(),
            chords: vec![ctrl("p")],
            action: "editor.quick_open".to_owned(),
            priority: 1,
        })?;
        engine.register(KeyBinding {
            context: "global".to_owned(),
            chords: vec![ctrl("p")],
            action: "command.palette".to_owned(),
            priority: 5,
        })?;

        assert_eq!(
            engine.dispatch(ctrl("k"), "editor"),
            KeyMatch::PendingPrefix { depth: 1 }
        );
        assert_eq!(
            engine.dispatch(ctrl("s"), "editor"),
            KeyMatch::Matched {
                action: "workbench.save_all".to_owned(),
                binding_context: "global".to_owned(),
            }
        );
        assert_eq!(
            engine.dispatch(ctrl("p"), "editor"),
            KeyMatch::Matched {
                action: "editor.quick_open".to_owned(),
                binding_context: "editor".to_owned(),
            }
        );
        assert_eq!(
            engine.shortcuts_for_action("workbench.save_all"),
            vec!["Ctrl+K Ctrl+S".to_owned()]
        );
        Ok(())
    }
}
