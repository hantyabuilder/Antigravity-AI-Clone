//! Module `gpui_shell::taffy_layout::taffy_layout_types`.
//!
//! Domain responsibility: Flexbox/Grid constraint descriptors, pixel edge insets,
//! box dimensions, alignment enums, and resolved layout geometry boxes for GPUI
//! element trees.

use serde::{Deserialize, Serialize};

use crate::error::{GpuiShellError, Result};

/// Main-axis direction for Flex containers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FlexDirection {
    #[default]
    Row,
    Column,
    RowReverse,
    ColumnReverse,
}

/// Cross-axis item alignment inside a layout container.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AlignItems {
    #[default]
    Stretch,
    Start,
    Center,
    End,
    Baseline,
}

/// Main-axis distribution across free space inside a layout container.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JustifyContent {
    #[default]
    Start,
    Center,
    End,
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
}

/// Length constraint unit for element width, height, and track sizing.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LengthConstraint {
    #[default]
    Auto,
    Px(f32),
    Percent(f32),
    MinContent,
    MaxContent,
}

impl LengthConstraint {
    /// Validates finite non-negative dimensions (`Percent` must be within `[0.0, 100.0]`).
    pub fn validate(self) -> Result<()> {
        match self {
            Self::Auto | Self::MinContent | Self::MaxContent => Ok(()),
            Self::Px(px) => {
                if !px.is_finite() || px < 0.0 {
                    return Err(GpuiShellError::InvalidState(
                        "pixel length constraint must be finite and >= 0".to_owned(),
                    ));
                }
                Ok(())
            }
            Self::Percent(pct) => {
                if !pct.is_finite() || pct < 0.0 || pct > 100.0 {
                    return Err(GpuiShellError::InvalidState(
                        "percent length constraint must be finite within [0.0, 100.0]".to_owned(),
                    ));
                }
                Ok(())
            }
        }
    }
}

/// Four-sided pixel spacing applied to padding, margin, or border widths.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct EdgeInsets {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

impl EdgeInsets {
    /// Uniform spacing on all four edges.
    #[must_use]
    pub const fn uniform(px: f32) -> Self {
        Self {
            top: px,
            right: px,
            bottom: px,
            left: px,
        }
    }

    /// Horizontal (`left + right`) inset sum.
    #[must_use]
    pub fn horizontal_sum(self) -> f32 {
        self.left + self.right
    }

    /// Vertical (`top + bottom`) inset sum.
    #[must_use]
    pub fn vertical_sum(self) -> f32 {
        self.top + self.bottom
    }

    /// Validates that all four edge insets are finite and non-negative.
    pub fn validate(self) -> Result<()> {
        for val in [self.top, self.right, self.bottom, self.left] {
            if !val.is_finite() || val < 0.0 {
                return Err(GpuiShellError::InvalidState(
                    "edge inset values must be finite and >= 0".to_owned(),
                ));
            }
        }
        Ok(())
    }
}

/// Complete style specification consumed by the Taffy layout pass.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LayoutStyleSpec {
    pub direction: FlexDirection,
    pub align_items: AlignItems,
    pub justify_content: JustifyContent,
    pub width: LengthConstraint,
    pub height: LengthConstraint,
    pub flex_grow: f32,
    pub flex_shrink: f32,
    pub gap_px: f32,
    pub padding: EdgeInsets,
    pub margin: EdgeInsets,
}

impl Default for LayoutStyleSpec {
    fn default() -> Self {
        Self {
            direction: FlexDirection::Row,
            align_items: AlignItems::Stretch,
            justify_content: JustifyContent::Start,
            width: LengthConstraint::Auto,
            height: LengthConstraint::Auto,
            flex_grow: 0.0,
            flex_shrink: 1.0,
            gap_px: 0.0,
            padding: EdgeInsets::default(),
            margin: EdgeInsets::default(),
        }
    }
}

impl LayoutStyleSpec {
    /// Validates all nested dimension constraints, flex weights, and spacing insets.
    pub fn validate(&self) -> Result<()> {
        self.width.validate()?;
        self.height.validate()?;
        self.padding.validate()?;
        self.margin.validate()?;
        if !self.flex_grow.is_finite() || self.flex_grow < 0.0 {
            return Err(GpuiShellError::InvalidState(
                "flex_grow must be finite and >= 0".to_owned(),
            ));
        }
        if !self.flex_shrink.is_finite() || self.flex_shrink < 0.0 {
            return Err(GpuiShellError::InvalidState(
                "flex_shrink must be finite and >= 0".to_owned(),
            ));
        }
        if !self.gap_px.is_finite() || self.gap_px < 0.0 {
            return Err(GpuiShellError::InvalidState(
                "gap_px must be finite and >= 0".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Resolved axis-aligned bounding box produced by layout computation.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ComputedLayoutBox {
    pub node_id: u64,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl ComputedLayoutBox {
    /// Returns `true` when point `(px, py)` falls inside `[x, x + width) x [y, y + height)`.
    #[must_use]
    pub fn contains_point(self, px: f32, py: f32) -> bool {
        px >= self.x && px < (self.x + self.width) && py >= self.y && py < (self.y + self.height)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_layout_styles_and_hit_testing() -> Result<()> {
        let style = LayoutStyleSpec {
            width: LengthConstraint::Percent(50.0),
            padding: EdgeInsets::uniform(8.0),
            gap_px: 4.0,
            ..LayoutStyleSpec::default()
        };
        style.validate()?;
        assert!((style.padding.horizontal_sum() - 16.0).abs() < f32::EPSILON);

        let bad_pct = LayoutStyleSpec {
            width: LengthConstraint::Percent(120.0),
            ..LayoutStyleSpec::default()
        };
        assert!(bad_pct.validate().is_err());

        let box_rect = ComputedLayoutBox {
            node_id: 7,
            x: 10.0,
            y: 20.0,
            width: 100.0,
            height: 40.0,
        };
        assert!(box_rect.contains_point(10.0, 20.0));
        assert!(!box_rect.contains_point(110.0, 20.0));
        Ok(())
    }
}
