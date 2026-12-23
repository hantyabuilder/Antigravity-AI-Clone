//! Module `gpui_shell::keybindings::keybindings_types`.
//!
//! Domain responsibility: modal/panel keybinding scopes, chord parsing &
//! validation, conflict diagnostics, and OS-aware shortcut hints for the
//! GPUI command palette.

use serde::{Deserialize, Serialize};

use crate::error::{GpuiShellError, Result};

use super::keybindings_engine::{KeyBinding, KeyModifiers, KeyStroke};

/// High-level UI context scope under which a keybinding activates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KeyContextScope {
    #[default]
    Global,
    Editor,
    EditorVimNormal,
    Terminal,
    MissionControl,
    ArtifactViewer,
    CommandPalette,
}

impl KeyContextScope {
    /// Canonical lowercase scope string matching [`KeyBinding::context`].
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Global => "global",
            Self::Editor => "editor",
            Self::EditorVimNormal => "editor.vim_normal",
            Self::Terminal => "terminal",
            Self::MissionControl => "mission_control",
            Self::ArtifactViewer => "artifact_viewer",
            Self::CommandPalette => "command_palette",
        }
    }
}

/// Diagnostic warning produced when two bindings in the same scope share identical chords.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeymapConflict {
    pub context: String,
    pub chord_display: String,
    pub winner_action: String,
    pub shadowed_action: String,
}

/// Parses a human-readable chord string such as `"ctrl+shift+p"` into a [`KeyStroke`].
pub fn parse_keystroke(spec: &str) -> Result<KeyStroke> {
    let trimmed = spec.trim();
    if trimmed.is_empty() {
        return Err(GpuiShellError::InvalidState(
            "keystroke specification cannot be empty".to_owned(),
        ));
    }

    let mut mods = KeyModifiers::default();
    let mut main_key: Option<String> = None;

    for raw_part in trimmed.split('+') {
        let part = raw_part.trim().to_ascii_lowercase();
        if part.is_empty() {
            return Err(GpuiShellError::InvalidState(format!(
                "malformed empty segment in keystroke '{trimmed}'"
            )));
        }
        match part.as_str() {
            "ctrl" | "control" => mods.ctrl = true,
            "alt" | "option" | "opt" => mods.alt = true,
            "shift" => mods.shift = true,
            "meta" | "cmd" | "super" | "win" => mods.meta = true,
            key => {
                if main_key.is_some() {
                    return Err(GpuiShellError::InvalidState(format!(
                        "multiple primary keys specified in '{trimmed}'"
                    )));
                }
                main_key = Some(key.to_owned());
            }
        }
    }

    let key = main_key.ok_or_else(|| {
        GpuiShellError::InvalidState(format!("keystroke '{trimmed}' is missing a primary key"))
    })?;
    Ok(KeyStroke::new(key, mods))
}

/// Detects shadowed bindings sharing identical `(context, chords)` pairs.
#[must_use]
pub fn detect_keymap_conflicts(bindings: &[KeyBinding]) -> Vec<KeymapConflict> {
    let mut conflicts = Vec::new();
    for i in 0..bindings.len() {
        for j in (i + 1)..bindings.len() {
            let a = &bindings[i];
            let b = &bindings[j];
            if a.context == b.context && a.chords == b.chords && a.action != b.action {
                let (winner, shadowed) = if a.priority >= b.priority {
                    (&a.action, &b.action)
                } else {
                    (&b.action, &a.action)
                };
                let display = a
                    .chords
                    .iter()
                    .map(KeyStroke::format_display)
                    .collect::<Vec<_>>()
                    .join(" ");
                conflicts.push(KeymapConflict {
                    context: a.context.clone(),
                    chord_display: display,
                    winner_action: winner.clone(),
                    shadowed_action: shadowed.clone(),
                });
            }
        }
    }
    conflicts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_keystrokes_and_detects_conflicts() -> Result<()> {
        let stroke = parse_keystroke("Ctrl+Shift+P")?;
        assert!(stroke.modifiers.ctrl && stroke.modifiers.shift);
        assert_eq!(stroke.key, "p");
        assert_eq!(stroke.format_display(), "Ctrl+Shift+P");

        assert!(parse_keystroke("Ctrl+Alt").is_err());

        let b1 = KeyBinding {
            context: KeyContextScope::Global.as_str().to_owned(),
            chords: vec![stroke.clone()],
            action: "palette.open".to_owned(),
            priority: 10,
        };
        let b2 = KeyBinding {
            context: KeyContextScope::Global.as_str().to_owned(),
            chords: vec![stroke],
            action: "search.files".to_owned(),
            priority: 5,
        };
        let conflicts = detect_keymap_conflicts(&[b1, b2]);
        assert_eq!(conflicts.len(), 1);
        assert_eq!(conflicts[0].winner_action, "palette.open");
        assert_eq!(conflicts[0].shadowed_action, "search.files");
        Ok(())
    }
}
