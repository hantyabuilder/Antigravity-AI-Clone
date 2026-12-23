//! Module `browser_subagent::cdp::cdp_dom`.
//!
//! Domain responsibility: Chrome DevTools Protocol (`DOM.*`) command builders and
//! box-model quad geometry parsers computing viewport-relative click centers for
//! Set-of-Mark (SoM) browser sub-agent targeting.

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::cdp::cdp_protocol::{CdpCommand, CdpProtocol};
use crate::error::{BrowserSubagentError, Result};

/// Viewport bounding rectangle computed from a CDP `DOM.getBoxModel` quad.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DomBoundingBox {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl DomBoundingBox {
    /// Parses a CDP 8-float quad `[x1, y1, x2, y2, x3, y3, x4, y4]` into an axis-aligned box.
    pub fn from_cdp_quad(quad: &[f64]) -> Result<Self> {
        if quad.len() != 8 || quad.iter().any(|v| !v.is_finite()) {
            return Err(BrowserSubagentError::Protocol(
                "CDP box-model quad must contain exactly 8 finite numbers".to_owned(),
            ));
        }
        let mut min_x = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_y = f64::NEG_INFINITY;

        for pair in quad.chunks_exact(2) {
            min_x = min_x.min(pair[0]);
            max_x = max_x.max(pair[0]);
            min_y = min_y.min(pair[1]);
            max_y = max_y.max(pair[1]);
        }

        Ok(Self {
            x: min_x,
            y: min_y,
            width: (max_x - min_x).max(0.0),
            height: (max_y - min_y).max(0.0),
        })
    }

    /// Returns the `(cx, cy)` center coordinate suitable for `Input.dispatchMouseEvent`.
    #[must_use]
    pub fn click_center(&self) -> (f64, f64) {
        (self.x + self.width * 0.5, self.y + self.height * 0.5)
    }

    /// Returns `true` if the bounding box has positive non-zero visual area.
    #[must_use]
    pub fn is_visible_area(&self) -> bool {
        self.width > 0.5 && self.height > 0.5
    }
}

/// Builds a `DOM.getDocument` command with explicit tree traversal `depth`.
#[must_use]
pub fn build_get_document(
    proto: &CdpProtocol,
    depth: i32,
    pierce: bool,
    session_id: Option<&str>,
) -> CdpCommand {
    CdpCommand {
        id: proto.allocate_id(),
        method: "DOM.getDocument".to_owned(),
        params: Some(json!({ "depth": depth, "pierce": pierce })),
        session_id: session_id.map(str::to_owned),
    }
}

/// Builds a `DOM.querySelector` command targeting `selector` beneath `node_id`.
pub fn build_query_selector(
    proto: &CdpProtocol,
    node_id: i64,
    selector: &str,
    session_id: Option<&str>,
) -> Result<CdpCommand> {
    if selector.trim().is_empty() {
        return Err(BrowserSubagentError::InvalidState(
            "DOM.querySelector CSS selector cannot be empty".to_owned(),
        ));
    }
    Ok(CdpCommand {
        id: proto.allocate_id(),
        method: "DOM.querySelector".to_owned(),
        params: Some(json!({ "nodeId": node_id, "selector": selector })),
        session_id: session_id.map(str::to_owned),
    })
}

/// Builds a `DOM.getBoxModel` command for a resolved `node_id`.
#[must_use]
pub fn build_get_box_model(
    proto: &CdpProtocol,
    node_id: i64,
    session_id: Option<&str>,
) -> CdpCommand {
    CdpCommand {
        id: proto.allocate_id(),
        method: "DOM.getBoxModel".to_owned(),
        params: Some(json!({ "nodeId": node_id })),
        session_id: session_id.map(str::to_owned),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_cdp_quad_center_and_builds_dom_commands() -> Result<()> {
        let bbox = DomBoundingBox::from_cdp_quad(&[100.0, 200.0, 220.0, 200.0, 220.0, 240.0, 100.0, 240.0])?;
        assert!(bbox.is_visible_area());
        assert_eq!(bbox.click_center(), (160.0, 220.0));

        let proto = CdpProtocol::new();
        let qs = build_query_selector(&proto, 1, "button[type='submit']", None)?;
        assert_eq!(qs.method, "DOM.querySelector");
        assert!(build_query_selector(&proto, 1, "   ", None).is_err());
        Ok(())
    }
}
