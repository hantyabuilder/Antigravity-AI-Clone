//! Module `browser_subagent::som_annotator::som_annotator_types`.
//!
//! Domain responsibility: Set-of-Mark (SoM) badge placement policies, visual
//! palette styling, overlapping bounding-box IoU deduplication, and mark-to-CDP
//! interaction intent descriptors.

use serde::{Deserialize, Serialize};

use crate::error::{BrowserSubagentError, Result};

use super::som_annotator_engine::{ElementBounds, SomMark};

/// Anchor corner used when positioning numbered SoM pills around an element.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SomBadgePlacement {
    #[default]
    TopLeftInside,
    TopLeftOutside,
    TopRightInside,
    CenterOverlay,
}

/// Visual theme applied to SVG bounding boxes and mark pills.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SomPaletteTheme {
    pub stroke_hex: String,
    pub badge_fill_hex: String,
    pub text_hex: String,
    pub font_size_px: f32,
}

impl Default for SomPaletteTheme {
    fn default() -> Self {
        Self {
            stroke_hex: "#FF3B30".to_owned(),
            badge_fill_hex: "#111827".to_owned(),
            text_hex: "#FFFFFF".to_owned(),
            font_size_px: 11.0,
        }
    }
}

/// Configuration bounds governing Set-of-Mark element filtering and SVG generation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SomAnnotatorConfig {
    pub max_marks: usize,
    pub min_element_px: f32,
    pub placement: SomBadgePlacement,
    pub include_disabled: bool,
    pub dedupe_overlap_iou: f32,
    pub palette: SomPaletteTheme,
}

impl Default for SomAnnotatorConfig {
    fn default() -> Self {
        Self {
            max_marks: 150,
            min_element_px: 4.0,
            placement: SomBadgePlacement::TopLeftInside,
            include_disabled: false,
            dedupe_overlap_iou: 0.90,
            palette: SomPaletteTheme::default(),
        }
    }
}

impl SomAnnotatorConfig {
    /// Validates finite thresholds, positive mark cap, and `[0.0, 1.0]` IoU range.
    pub fn validate(&self) -> Result<()> {
        if self.max_marks == 0 {
            return Err(BrowserSubagentError::InvalidState(
                "SoM max_marks must be greater than zero".to_owned(),
            ));
        }
        if !self.min_element_px.is_finite() || self.min_element_px < 1.0 {
            return Err(BrowserSubagentError::InvalidState(
                "SoM min_element_px must be finite and >= 1.0".to_owned(),
            ));
        }
        if !self.dedupe_overlap_iou.is_finite()
            || self.dedupe_overlap_iou <= 0.0
            || self.dedupe_overlap_iou > 1.0
        {
            return Err(BrowserSubagentError::InvalidState(
                "SoM dedupe_overlap_iou must be within (0.0, 1.0]".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Action chosen by the vision QA sub-agent referencing a numeric SoM mark ID.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SomInteractionIntent {
    ClickMark { mark_id: u32 },
    TypeIntoMark {
        mark_id: u32,
        text: String,
        submit_enter: bool,
    },
    HoverMark { mark_id: u32 },
    ScrollIntoView { mark_id: u32 },
}

/// Resolved click coordinate and mark metadata ready for CDP `Input.dispatchMouseEvent`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SomMarkLookupResult {
    pub mark: SomMark,
    pub safe_click_x: f32,
    pub safe_click_y: f32,
}

/// Computes Intersection-over-Union (`IoU` in `[0.0, 1.0]`) between two element boxes.
#[must_use]
pub fn compute_bounds_iou(a: ElementBounds, b: ElementBounds) -> f32 {
    let a_x2 = a.x + a.width.max(0.0);
    let a_y2 = a.y + a.height.max(0.0);
    let b_x2 = b.x + b.width.max(0.0);
    let b_y2 = b.y + b.height.max(0.0);

    let inter_w = (a_x2.min(b_x2) - a.x.max(b.x)).max(0.0);
    let inter_h = (a_y2.min(b_y2) - a.y.max(b.y)).max(0.0);
    let inter_area = inter_w * inter_h;
    if inter_area <= 0.0 {
        return 0.0;
    }

    let area_a = a.width.max(0.0) * a.height.max(0.0);
    let area_b = b.width.max(0.0) * b.height.max(0.0);
    let union = area_a + area_b - inter_area;
    if union <= 0.0 {
        0.0
    } else {
        (inter_area / union).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_config_and_computes_bounds_iou() -> Result<()> {
        SomAnnotatorConfig::default().validate()?;
        let bad = SomAnnotatorConfig {
            dedupe_overlap_iou: 1.5,
            ..SomAnnotatorConfig::default()
        };
        assert!(bad.validate().is_err());

        let box_a = ElementBounds {
            x: 0.0,
            y: 0.0,
            width: 100.0,
            height: 100.0,
        };
        let box_same = box_a;
        assert!((compute_bounds_iou(box_a, box_same) - 1.0).abs() < 1e-5);

        let box_disjoint = ElementBounds {
            x: 200.0,
            y: 200.0,
            width: 50.0,
            height: 50.0,
        };
        assert!((compute_bounds_iou(box_a, box_disjoint) - 0.0).abs() < 1e-5);

        let box_half = ElementBounds {
            x: 50.0,
            y: 0.0,
            width: 100.0,
            height: 100.0,
        };
        // intersection = 50*100 = 5000, union = 10000 + 10000 - 5000 = 15000 => 1/3
        assert!((compute_bounds_iou(box_a, box_half) - (1.0 / 3.0)).abs() < 1e-4);
        Ok(())
    }
}
