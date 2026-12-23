//! Module `terminal_pty::multiplexer::multiplexer_types`.
//!
//! Domain responsibility: directional pane focus queries, split-ratio clamping,
//! and serializable pane-group presets for [`crate::multiplexer::multiplexer_engine`].

use serde::{Deserialize, Serialize};

use crate::error::{Result, TerminalPtyError};
use crate::multiplexer::multiplexer_engine::{PaneId, PaneRect, SplitAxis};

/// Directional query moving focus between adjacent multiplexed terminal panes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PaneNavDirection {
    Next,
    Previous,
    Left,
    Right,
    Up,
    Down,
}

/// Binary split ratio constraint ensuring neither terminal pane collapses below 10%.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SplitRatio {
    pub primary_fraction: f32,
    pub axis: SplitAxis,
}

impl Default for SplitRatio {
    fn default() -> Self {
        Self {
            primary_fraction: 0.5,
            axis: SplitAxis::Vertical,
        }
    }
}

impl SplitRatio {
    /// Constructs a validated split ratio clamped to `[0.1, 0.9]`.
    pub fn new(fraction: f32, axis: SplitAxis) -> Result<Self> {
        if !fraction.is_finite() {
            return Err(TerminalPtyError::InvalidState(
                "split ratio fraction must be finite".to_owned(),
            ));
        }
        Ok(Self {
            primary_fraction: fraction.clamp(0.1, 0.9),
            axis,
        })
    }

    /// Divides `container` into `(first, second)` normalized layout rectangles.
    #[must_use]
    pub fn split_rect(self, container: PaneRect, first_id: PaneId, second_id: PaneId) -> (PaneRect, PaneRect) {
        match self.axis {
            SplitAxis::Vertical => {
                let w1 = container.width * self.primary_fraction;
                let w2 = container.width - w1;
                (
                    PaneRect {
                        pane_id: first_id,
                        x: container.x,
                        y: container.y,
                        width: w1,
                        height: container.height,
                    },
                    PaneRect {
                        pane_id: second_id,
                        x: container.x + w1,
                        y: container.y,
                        width: w2,
                        height: container.height,
                    },
                )
            }
            SplitAxis::Horizontal => {
                let h1 = container.height * self.primary_fraction;
                let h2 = container.height - h1;
                (
                    PaneRect {
                        pane_id: first_id,
                        x: container.x,
                        y: container.y,
                        width: container.width,
                        height: h1,
                    },
                    PaneRect {
                        pane_id: second_id,
                        x: container.x,
                        y: container.y + h1,
                        width: container.width,
                        height: h2,
                    },
                )
            }
        }
    }
}

/// Finds the pane in `rects` whose center is nearest to `current` along `dir`.
#[must_use]
pub fn find_neighbor_pane(rects: &[PaneRect], current: PaneId, dir: PaneNavDirection) -> Option<PaneId> {
    let cur = rects.iter().find(|r| r.pane_id == current)?;
    let cx = cur.x + cur.width * 0.5;
    let cy = cur.y + cur.height * 0.5;

    rects
        .iter()
        .filter(|r| r.pane_id != current)
        .filter(|r| {
            let rx = r.x + r.width * 0.5;
            let ry = r.y + r.height * 0.5;
            match dir {
                PaneNavDirection::Left => rx < cx - 0.001,
                PaneNavDirection::Right => rx > cx + 0.001,
                PaneNavDirection::Up => ry < cy - 0.001,
                PaneNavDirection::Down => ry > cy + 0.001,
                PaneNavDirection::Next | PaneNavDirection::Previous => true,
            }
        })
        .min_by(|a, b| {
            let da = dist_sq(cx, cy, a);
            let db = dist_sq(cx, cy, b);
            da.total_cmp(&db)
        })
        .map(|r| r.pane_id)
}

fn dist_sq(cx: f32, cy: f32, r: &PaneRect) -> f32 {
    let rx = r.x + r.width * 0.5;
    let ry = r.y + r.height * 0.5;
    (rx - cx).powi(2) + (ry - cy).powi(2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_pane_rects_and_finds_directional_neighbors() -> Result<()> {
        let ratio = SplitRatio::new(0.4, SplitAxis::Vertical)?;
        let root = PaneRect {
            pane_id: PaneId(0),
            x: 0.0,
            y: 0.0,
            width: 1.0,
            height: 1.0,
        };
        let (left, right) = ratio.split_rect(root, PaneId(1), PaneId(2));
        assert!((left.width - 0.4).abs() < 0.001);
        assert!((right.width - 0.6).abs() < 0.001);

        let rects = [left, right];
        assert_eq!(
            find_neighbor_pane(&rects, PaneId(1), PaneNavDirection::Right),
            Some(PaneId(2))
        );
        assert_eq!(
            find_neighbor_pane(&rects, PaneId(2), PaneNavDirection::Left),
            Some(PaneId(1))
        );
        Ok(())
    }
}
