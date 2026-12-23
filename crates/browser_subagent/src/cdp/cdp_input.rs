//! Module `browser_subagent::cdp::cdp_input`.
//!
//! Domain responsibility: typed Chrome DevTools Protocol (`Input.*`) event builders
//! for synthetic mouse clicks, hover moves, wheel scrolling, key presses, and UTF-8
//! text insertion targeting headless/headed browser QA sessions.

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::cdp::cdp_protocol::{CdpCommand, CdpProtocol};
use crate::error::{BrowserSubagentError, Result};

/// Mouse button value expected by CDP `Input.dispatchMouseEvent`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum CdpMouseButton {
    #[default]
    Left,
    Right,
    Middle,
    None,
}

impl CdpMouseButton {
    /// Wire string representation expected by CDP.
    #[must_use]
    pub const fn as_cdp_str(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
            Self::Middle => "middle",
            Self::None => "none",
        }
    }
}

/// Bitmask encoding CDP `modifiers` (`Alt=1, Ctrl=2, Meta=4, Shift=8`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CdpKeyModifiers(pub u8);

impl CdpKeyModifiers {
    pub const ALT: u8 = 1;
    pub const CTRL: u8 = 2;
    pub const META: u8 = 4;
    pub const SHIFT: u8 = 8;
}

/// Builds a complete click sequence (`mouseMoved`, `mousePressed`, `mouseReleased`) at `(x, y)`.
pub fn build_click_sequence(
    proto: &CdpProtocol,
    x: f64,
    y: f64,
    button: CdpMouseButton,
    click_count: u8,
    modifiers: CdpKeyModifiers,
    session_id: Option<&str>,
) -> Result<Vec<CdpCommand>> {
    if !x.is_finite() || !y.is_finite() || x < 0.0 || y < 0.0 {
        return Err(BrowserSubagentError::InvalidState(format!(
            "invalid CDP mouse coordinate ({x}, {y})"
        )));
    }
    let sid = session_id.map(str::to_owned);
    let btn = button.as_cdp_str();
    let count = click_count.max(1);

    Ok(vec![
        CdpCommand {
            id: proto.allocate_id(),
            method: "Input.dispatchMouseEvent".to_owned(),
            params: Some(json!({
                "type": "mouseMoved",
                "x": x,
                "y": y,
                "modifiers": modifiers.0,
            })),
            session_id: sid.clone(),
        },
        CdpCommand {
            id: proto.allocate_id(),
            method: "Input.dispatchMouseEvent".to_owned(),
            params: Some(json!({
                "type": "mousePressed",
                "x": x,
                "y": y,
                "button": btn,
                "clickCount": count,
                "modifiers": modifiers.0,
            })),
            session_id: sid.clone(),
        },
        CdpCommand {
            id: proto.allocate_id(),
            method: "Input.dispatchMouseEvent".to_owned(),
            params: Some(json!({
                "type": "mouseReleased",
                "x": x,
                "y": y,
                "button": btn,
                "clickCount": count,
                "modifiers": modifiers.0,
            })),
            session_id: sid,
        },
    ])
}

/// Builds a CDP `Input.insertText` command for UTF-8 form input without keycode translation issues.
pub fn build_insert_text(
    proto: &CdpProtocol,
    text: &str,
    session_id: Option<&str>,
) -> Result<CdpCommand> {
    if text.is_empty() {
        return Err(BrowserSubagentError::InvalidState(
            "CDP Input.insertText text cannot be empty".to_owned(),
        ));
    }
    Ok(CdpCommand {
        id: proto.allocate_id(),
        method: "Input.insertText".to_owned(),
        params: Some(json!({ "text": text })),
        session_id: session_id.map(str::to_owned),
    })
}

/// Builds a `keyDown` + `keyUp` pair for named control keys (`Enter`, `Tab`, `Escape`).
pub fn build_key_press_pair(
    proto: &CdpProtocol,
    key: &str,
    modifiers: CdpKeyModifiers,
    session_id: Option<&str>,
) -> Result<[CdpCommand; 2]> {
    let trimmed = key.trim();
    if trimmed.is_empty() {
        return Err(BrowserSubagentError::InvalidState(
            "CDP key name cannot be empty".to_owned(),
        ));
    }
    let sid = session_id.map(str::to_owned);
    Ok([
        CdpCommand {
            id: proto.allocate_id(),
            method: "Input.dispatchKeyEvent".to_owned(),
            params: Some(json!({
                "type": "keyDown",
                "key": trimmed,
                "modifiers": modifiers.0,
            })),
            session_id: sid.clone(),
        },
        CdpCommand {
            id: proto.allocate_id(),
            method: "Input.dispatchKeyEvent".to_owned(),
            params: Some(json!({
                "type": "keyUp",
                "key": trimmed,
                "modifiers": modifiers.0,
            })),
            session_id: sid,
        },
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_valid_click_text_and_key_commands() -> Result<()> {
        let proto = CdpProtocol::new();
        let clicks = build_click_sequence(
            &proto,
            120.0,
            48.0,
            CdpMouseButton::Left,
            1,
            CdpKeyModifiers::default(),
            Some("sess-1"),
        )?;
        assert_eq!(clicks.len(), 3);
        assert_eq!(clicks[1].method, "Input.dispatchMouseEvent");

        let insert = build_insert_text(&proto, "hello@example.com", None)?;
        assert_eq!(insert.method, "Input.insertText");

        let pair = build_key_press_pair(&proto, "Enter", CdpKeyModifiers::default(), None)?;
        assert_eq!(pair[0].method, "Input.dispatchKeyEvent");
        assert!(build_click_sequence(&proto, -1.0, 5.0, CdpMouseButton::Left, 1, CdpKeyModifiers(0), None).is_err());
        Ok(())
    }
}
