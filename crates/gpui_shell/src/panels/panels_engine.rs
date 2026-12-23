//! Dockable workspace panels, editor tab stacks, and command palette fuzzy matching.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{GpuiShellError, Result};

/// Workspace dock slot where auxiliary IDE panels can attach.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum DockZone {
    Left,
    Right,
    Bottom,
}

/// Registered auxiliary panel descriptor and runtime visibility/size state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DockPanel {
    pub id: String,
    pub title: String,
    pub zone: DockZone,
    pub visible: bool,
    pub size_px: u32,
    pub min_px: u32,
    pub max_px: u32,
}

/// Editor tab metadata tracked inside the central workspace pane.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditorTab {
    pub id: String,
    pub title: String,
    pub path: String,
    pub dirty: bool,
    pub pinned: bool,
}

/// Command entry surfaced in the interactive command palette.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaletteCommand {
    pub id: String,
    pub label: String,
    pub category: String,
}

/// Coordinates dockable panes, central editor tabs, and command palette search.
#[derive(Debug, Clone, Default)]
pub struct PanelsEngine {
    docks: BTreeMap<String, DockPanel>,
    tabs: Vec<EditorTab>,
    active_tab_id: Option<String>,
    commands: Vec<PaletteCommand>,
    palette_open: bool,
}

impl PanelsEngine {
    /// Creates an empty panel layout manager.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a dockable panel after clamping its initial size within `[min_px, max_px]`.
    pub fn register_dock(&mut self, mut panel: DockPanel) -> Result<()> {
        if panel.id.trim().is_empty() || panel.max_px < panel.min_px {
            return Err(GpuiShellError::InvalidState(
                "dock panel id must be non-empty and max_px >= min_px".to_owned(),
            ));
        }
        panel.size_px = panel.size_px.clamp(panel.min_px, panel.max_px);
        self.docks.insert(panel.id.clone(), panel);
        Ok(())
    }

    /// Toggles visibility of a registered dock panel, returning its new visibility.
    pub fn toggle_dock(&mut self, id: &str) -> Result<bool> {
        let panel = self.docks.get_mut(id).ok_or_else(|| {
            GpuiShellError::NotFound(format!("dock panel '{id}' not found"))
        })?;
        panel.visible = !panel.visible;
        debug!(target: "gpui_shell", panel = id, visible = panel.visible, "toggled dock panel");
        Ok(panel.visible)
    }

    /// Resizes a dock panel clamped to its declared `[min_px, max_px]` range.
    pub fn resize_dock(&mut self, id: &str, requested_px: u32) -> Result<u32> {
        let panel = self.docks.get_mut(id).ok_or_else(|| {
            GpuiShellError::NotFound(format!("dock panel '{id}' not found"))
        })?;
        panel.size_px = requested_px.clamp(panel.min_px, panel.max_px);
        Ok(panel.size_px)
    }

    /// Opens or focuses an editor tab in the central stack.
    pub fn open_tab(&mut self, tab: EditorTab) {
        let id = tab.id.clone();
        if !self.tabs.iter().any(|t| t.id == id) {
            self.tabs.push(tab);
        }
        self.active_tab_id = Some(id);
    }

    /// Closes an editor tab, preserving pinned tabs unless `force` is `true`.
    pub fn close_tab(&mut self, tab_id: &str, force: bool) -> Result<bool> {
        let Some(pos) = self.tabs.iter().position(|t| t.id == tab_id) else {
            return Err(GpuiShellError::NotFound(format!("tab '{tab_id}' not found")));
        };
        if self.tabs[pos].pinned && !force {
            return Ok(false);
        }
        self.tabs.remove(pos);
        if self.active_tab_id.as_deref() == Some(tab_id) {
            self.active_tab_id = self
                .tabs
                .get(pos.saturating_sub(1))
                .or_else(|| self.tabs.first())
                .map(|t| t.id.clone());
        }
        Ok(true)
    }

    /// Registers a command entry searchable from the command palette.
    pub fn register_command(&mut self, cmd: PaletteCommand) {
        self.commands.push(cmd);
    }

    /// Shows or hides the command palette overlay.
    pub fn set_palette_open(&mut self, open: bool) {
        self.palette_open = open;
    }

    /// Performs subsequence/substring scoring across registered palette commands.
    #[must_use]
    pub fn filter_commands(&self, query: &str) -> Vec<&PaletteCommand> {
        let needle = query.trim().to_lowercase();
        if needle.is_empty() {
            return self.commands.iter().collect();
        }
        let mut scored: Vec<(i32, &PaletteCommand)> = self
            .commands
            .iter()
            .filter_map(|cmd| {
                let text = format!("{} {}", cmd.category, cmd.label).to_lowercase();
                let score = fuzzy_score(&text, &needle)?;
                Some((score, cmd))
            })
            .collect();
        scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.label.cmp(&b.1.label)));
        scored.into_iter().map(|(_, cmd)| cmd).collect()
    }

    /// Returns the active central editor tab ID, if any.
    #[must_use]
    pub fn active_tab_id(&self) -> Option<&str> {
        self.active_tab_id.as_deref()
    }

    /// Returns the current ordered tab list.
    #[must_use]
    pub fn tabs(&self) -> &[EditorTab] {
        &self.tabs
    }

    /// Returns whether the command palette overlay is visible.
    #[must_use]
    pub fn is_palette_open(&self) -> bool {
        self.palette_open
    }
}

fn fuzzy_score(haystack: &str, needle: &str) -> Option<i32> {
    if let Some(pos) = haystack.find(needle) {
        return Some(100 - i32::try_from(pos.min(80)).unwrap_or(80));
    }
    let mut h_chars = haystack.chars().enumerate();
    let mut score = 0i32;
    let mut prev_pos: Option<usize> = None;
    for target in needle.chars() {
        let found = h_chars.find(|(_, ch)| *ch == target)?;
        let pos = found.0;
        score += match prev_pos {
            Some(p) if pos == p + 1 => 5,
            _ => 1,
        };
        prev_pos = Some(pos);
    }
    Some(score)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manages_docks_tabs_and_fuzzy_command_palette() -> Result<()> {
        let mut panels = PanelsEngine::new();
        panels.register_dock(DockPanel {
            id: "explorer".to_owned(),
            title: "Files".to_owned(),
            zone: DockZone::Left,
            visible: true,
            size_px: 260,
            min_px: 180,
            max_px: 480,
        })?;
        assert_eq!(panels.resize_dock("explorer", 900)?, 480);
        assert!(!panels.toggle_dock("explorer")?);

        panels.open_tab(EditorTab {
            id: "t1".to_owned(),
            title: "lib.rs".to_owned(),
            path: "src/lib.rs".to_owned(),
            dirty: false,
            pinned: true,
        });
        panels.open_tab(EditorTab {
            id: "t2".to_owned(),
            title: "main.rs".to_owned(),
            path: "src/main.rs".to_owned(),
            dirty: false,
            pinned: false,
        });
        assert!(!panels.close_tab("t1", false)?);
        assert!(panels.close_tab("t2", false)?);
        assert_eq!(panels.active_tab_id(), Some("t1"));

        panels.register_command(PaletteCommand {
            id: "cmd.save".to_owned(),
            label: "Save Active File".to_owned(),
            category: "File".to_owned(),
        });
        panels.register_command(PaletteCommand {
            id: "cmd.theme".to_owned(),
            label: "Toggle Dark Theme".to_owned(),
            category: "View".to_owned(),
        });
        assert_eq!(panels.filter_commands("saf").len(), 1);
        assert_eq!(panels.filter_commands("theme")[0].id, "cmd.theme");
        Ok(())
    }
}
