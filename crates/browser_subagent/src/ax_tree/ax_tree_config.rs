//! Module `browser_subagent::ax_tree::ax_tree_config`.
//!
//! Domain responsibility: DOM accessibility tree snapshot pruning caps, max
//! depth limits, viewport visibility filtering, and text truncation thresholds.

use serde::{Deserialize, Serialize};

use crate::error::{BrowserSubagentError, Result};

/// Configuration governing CDP accessibility tree extraction and LLM compaction.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AxTreeConfig {
    pub max_nodes: usize,
    pub max_depth: usize,
    pub max_node_label_chars: usize,
    pub only_viewport_visible: bool,
    pub drop_decorative_nodes: bool,
    pub min_box_extent_px: f64,
}

impl Default for AxTreeConfig {
    fn default() -> Self {
        Self {
            max_nodes: 350,
            max_depth: 24,
            max_node_label_chars: 160,
            only_viewport_visible: true,
            drop_decorative_nodes: true,
            min_box_extent_px: 1.0,
        }
    }
}

impl AxTreeConfig {
    /// Validates non-zero node/depth/label caps and finite positive extent thresholds.
    pub fn validate(&self) -> Result<()> {
        if self.max_nodes == 0 || self.max_depth == 0 || self.max_node_label_chars == 0 {
            return Err(BrowserSubagentError::InvalidState(
                "AX tree max_nodes, max_depth, and max_node_label_chars must be > 0".to_owned(),
            ));
        }
        if !self.min_box_extent_px.is_finite() || self.min_box_extent_px < 0.0 {
            return Err(BrowserSubagentError::InvalidState(
                "AX tree min_box_extent_px must be finite and >= 0".to_owned(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_ax_tree_config_caps() -> Result<()> {
        AxTreeConfig::default().validate()?;
        let zero = AxTreeConfig {
            max_nodes: 0,
            ..AxTreeConfig::default()
        };
        assert!(zero.validate().is_err());
        Ok(())
    }
}
