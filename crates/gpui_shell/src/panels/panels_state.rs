//! Module `gpui_shell::panels::panels_state`.
//!
//! Domain responsibility: runtime dock visibility, per-dock active panel IDs,
//! active layout preset, and command-palette open/query state.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::panels::panels_engine::DockZone;
use crate::panels::panels_types::WorkspaceLayoutPreset;

/// Runtime workspace panel & dock visibility state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PanelsState {
    pub preset: WorkspaceLayoutPreset,
    pub active_panel_by_zone: BTreeMap<DockZone, String>,
    pub zone_visible: BTreeMap<DockZone, bool>,
    pub command_palette_open: bool,
    pub palette_query: String,
}

impl Default for PanelsState {
    fn default() -> Self {
        let mut zone_visible = BTreeMap::new();
        zone_visible.insert(DockZone::Left, true);
        zone_visible.insert(DockZone::Right, true);
        zone_visible.insert(DockZone::Bottom, false);

        let mut active_panel_by_zone = BTreeMap::new();
        active_panel_by_zone.insert(DockZone::Left, "file_tree".to_owned());
        active_panel_by_zone.insert(DockZone::Right, "mission_control".to_owned());
        active_panel_by_zone.insert(DockZone::Bottom, "terminal".to_owned());

        Self {
            preset: WorkspaceLayoutPreset::IdeStandard,
            active_panel_by_zone,
            zone_visible,
            command_palette_open: false,
            palette_query: String::new(),
        }
    }
}

impl PanelsState {
    /// Applies a named [`WorkspaceLayoutPreset`], toggling auxiliary dock visibility.
    pub fn apply_preset(&mut self, preset: WorkspaceLayoutPreset) {
        self.preset = preset;
        match preset {
            WorkspaceLayoutPreset::IdeStandard => {
                self.zone_visible.insert(DockZone::Left, true);
                self.zone_visible.insert(DockZone::Right, true);
                self.zone_visible.insert(DockZone::Bottom, false);
            }
            WorkspaceLayoutPreset::ZenEditor => {
                self.zone_visible.insert(DockZone::Left, false);
                self.zone_visible.insert(DockZone::Right, false);
                self.zone_visible.insert(DockZone::Bottom, false);
            }
            WorkspaceLayoutPreset::AgentMissionControl => {
                self.zone_visible.insert(DockZone::Left, true);
                self.zone_visible.insert(DockZone::Right, true);
                self.zone_visible.insert(DockZone::Bottom, true);
                self.active_panel_by_zone
                    .insert(DockZone::Right, "mission_control".to_owned());
            }
        }
    }

    /// Toggles visibility of a dock zone and returns its new visible boolean.
    pub fn toggle_zone(&mut self, zone: DockZone) -> bool {
        let current = self.zone_visible.get(&zone).copied().unwrap_or(false);
        let next = !current;
        self.zone_visible.insert(zone, next);
        next
    }

    /// Opens or closes the global command palette, clearing stale query on close.
    pub fn set_command_palette_open(&mut self, open: bool) {
        self.command_palette_open = open;
        if !open {
            self.palette_query.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zen_preset_hides_docks_and_toggle_restores_them() {
        let mut st = PanelsState::default();
        st.apply_preset(WorkspaceLayoutPreset::ZenEditor);
        assert_eq!(st.zone_visible.get(&DockZone::Left), Some(&false));
        assert!(st.toggle_zone(DockZone::Left));
        assert_eq!(st.zone_visible.get(&DockZone::Left), Some(&true));
    }
}
