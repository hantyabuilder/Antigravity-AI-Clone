//! Module `browser_subagent::ax_tree::ax_tree_types`.
//!
//! Domain responsibility: DOM accessibility node geometry (`AxBoundingBox`),
//! ARIA state flags, semantic landmarks, filter predicates, click targets,
//! and snapshot compaction telemetry.

use serde::{Deserialize, Serialize};

use crate::error::{BrowserSubagentError, Result};

use super::ax_tree_engine::AxRole;

/// CSS-pixel bounding box attached to a rendered DOM accessibility element.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AxBoundingBox {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl AxBoundingBox {
    /// Validates finite coordinates and non-negative dimensions.
    pub fn validate(&self) -> Result<()> {
        if !self.x.is_finite()
            || !self.y.is_finite()
            || !self.width.is_finite()
            || !self.height.is_finite()
        {
            return Err(BrowserSubagentError::InvalidState(
                "accessibility bounding box coordinates must be finite".to_owned(),
            ));
        }
        if self.width < 0.0 || self.height < 0.0 {
            return Err(BrowserSubagentError::InvalidState(
                "accessibility bounding box width and height must be non-negative".to_owned(),
            ));
        }
        Ok(())
    }

    /// Surface area in CSS square pixels.
    #[must_use]
    pub fn area(&self) -> f64 {
        (self.width.max(0.0)) * (self.height.max(0.0))
    }

    /// Geometric center `(cx, cy)` targeted by synthetic pointer clicks.
    #[must_use]
    pub fn center(&self) -> (f64, f64) {
        (self.x + self.width * 0.5, self.y + self.height * 0.5)
    }

    /// Returns `true` when the box has positive area and intersects `[0, vw] x [0, vh]`.
    #[must_use]
    pub fn is_visible_in_viewport(&self, viewport_width: f64, viewport_height: f64) -> bool {
        if self.width <= 0.0 || self.height <= 0.0 {
            return false;
        }
        let right = self.x + self.width;
        let bottom = self.y + self.height;
        right > 0.0 && bottom > 0.0 && self.x < viewport_width && self.y < viewport_height
    }
}

/// Interactive and ARIA state flags captured from CDP accessibility properties.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct AxStateFlags {
    pub focused: bool,
    pub disabled: bool,
    pub checked: Option<bool>,
    pub expanded: Option<bool>,
    pub selected: bool,
    pub required: bool,
    pub readonly: bool,
    pub hidden: bool,
}

/// Structural ARIA landmark classification aiding page region summarization.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AxLandmarkKind {
    Banner,
    Navigation,
    Main,
    Complementary,
    ContentInfo,
    Search,
    Form,
    Region,
}

/// Filtering rules deciding which accessibility nodes enter an agent snapshot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AxFilterRule {
    pub include_roles: Vec<AxRole>,
    pub exclude_roles: Vec<AxRole>,
    pub interactive_only: bool,
    pub require_visible: bool,
    pub viewport_width: f64,
    pub viewport_height: f64,
}

impl Default for AxFilterRule {
    fn default() -> Self {
        Self {
            include_roles: Vec::new(),
            exclude_roles: Vec::new(),
            interactive_only: false,
            require_visible: true,
            viewport_width: 1_280.0,
            viewport_height: 800.0,
        }
    }
}

impl AxFilterRule {
    /// Evaluates whether a node with `role`, `flags`, and optional `bbox` satisfies this rule.
    #[must_use]
    pub fn matches(&self, role: AxRole, flags: &AxStateFlags, bbox: Option<&AxBoundingBox>) -> bool {
        if flags.hidden {
            return false;
        }
        if self.interactive_only && !role.is_interactive() {
            return false;
        }
        if self.exclude_roles.contains(&role) {
            return false;
        }
        if !self.include_roles.is_empty() && !self.include_roles.contains(&role) {
            return false;
        }
        if self.require_visible {
            match bbox {
                Some(box_rect) => {
                    if !box_rect.is_visible_in_viewport(self.viewport_width, self.viewport_height) {
                        return false;
                    }
                }
                None => return false,
            }
        }
        true
    }
}

/// Resolved actionable target mapped from `@eN` reference ID to CDP coordinates.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AxActionTarget {
    pub ref_id: String,
    pub backend_node_id: u64,
    pub role: AxRole,
    pub label: String,
    pub click_point: (f64, f64),
    pub flags: AxStateFlags,
}

/// Compaction efficiency summary emitted after pruning a full CDP AX tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct AxCompactionStats {
    pub raw_nodes: usize,
    pub retained_nodes: usize,
    pub interactive_refs: usize,
    pub truncated_by_budget: bool,
    pub estimated_prompt_tokens: usize,
}

impl AxCompactionStats {
    /// Percentage of raw nodes pruned during compaction (`0..=100`).
    #[must_use]
    pub fn pruned_percent(&self) -> u8 {
        if self.raw_nodes == 0 || self.retained_nodes >= self.raw_nodes {
            return 0;
        }
        let dropped = self.raw_nodes.saturating_sub(self.retained_nodes);
        u8::try_from((dropped.saturating_mul(100)) / self.raw_nodes).unwrap_or(100)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounding_box_validates_center_and_viewport_visibility() -> Result<()> {
        let rect = AxBoundingBox {
            x: 100.0,
            y: 200.0,
            width: 80.0,
            height: 40.0,
        };
        rect.validate()?;
        assert_eq!(rect.center(), (140.0, 220.0));
        assert!(rect.is_visible_in_viewport(1280.0, 800.0));

        let offscreen = AxBoundingBox {
            x: -200.0,
            y: 10.0,
            width: 50.0,
            height: 20.0,
        };
        assert!(!offscreen.is_visible_in_viewport(1280.0, 800.0));

        let negative = AxBoundingBox {
            x: 0.0,
            y: 0.0,
            width: -1.0,
            height: 10.0,
        };
        assert!(negative.validate().is_err());
        Ok(())
    }

    #[test]
    fn filter_rule_and_compaction_stats_work_accurately() {
        let rule = AxFilterRule {
            interactive_only: true,
            ..AxFilterRule::default()
        };
        let rect = AxBoundingBox {
            x: 10.0,
            y: 10.0,
            width: 100.0,
            height: 30.0,
        };
        let flags = AxStateFlags::default();
        assert!(rule.matches(AxRole::Button, &flags, Some(&rect)));
        assert!(!rule.matches(AxRole::Heading, &flags, Some(&rect)));

        let stats = AxCompactionStats {
            raw_nodes: 200,
            retained_nodes: 40,
            interactive_refs: 12,
            truncated_by_budget: false,
            estimated_prompt_tokens: 450,
        };
        assert_eq!(stats.pruned_percent(), 80);
    }
}
