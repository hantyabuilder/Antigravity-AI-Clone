//! Module `browser_subagent::cdp::cdp_page`.
//!
//! Domain responsibility: typed Chrome DevTools Protocol (`Page.*`) command
//! builders for navigation, reload, lifecycle events, viewport metrics, and
//! PNG/JPEG/WebP screenshot capture.

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::cdp::cdp_protocol::{CdpCommand, CdpProtocol};
use crate::error::{BrowserSubagentError, Result};

/// Image format options accepted by CDP `Page.captureScreenshot`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ScreenshotFormat {
    #[default]
    Png,
    Jpeg { quality: u8 },
    Webp { quality: u8 },
}

/// Request options controlling screenshot capture dimensions and clipping.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ScreenshotOptions {
    pub format: ScreenshotFormat,
    pub from_surface: bool,
    pub capture_beyond_viewport: bool,
}

/// Builds a validated `Page.captureScreenshot` CDP command.
pub fn build_capture_screenshot(
    proto: &CdpProtocol,
    opts: &ScreenshotOptions,
    session_id: Option<&str>,
) -> Result<CdpCommand> {
    let params = match opts.format {
        ScreenshotFormat::Png => json!({
            "format": "png",
            "fromSurface": opts.from_surface,
            "captureBeyondViewport": opts.capture_beyond_viewport,
        }),
        ScreenshotFormat::Jpeg { quality } => {
            if quality > 100 {
                return Err(BrowserSubagentError::InvalidState(
                    "JPEG screenshot quality must be within 0..=100".to_owned(),
                ));
            }
            json!({
                "format": "jpeg",
                "quality": quality,
                "fromSurface": opts.from_surface,
                "captureBeyondViewport": opts.capture_beyond_viewport,
            })
        }
        ScreenshotFormat::Webp { quality } => {
            if quality > 100 {
                return Err(BrowserSubagentError::InvalidState(
                    "WebP screenshot quality must be within 0..=100".to_owned(),
                ));
            }
            json!({
                "format": "webp",
                "quality": quality,
                "fromSurface": opts.from_surface,
                "captureBeyondViewport": opts.capture_beyond_viewport,
            })
        }
    };

    Ok(CdpCommand {
        id: proto.allocate_id(),
        method: "Page.captureScreenshot".to_owned(),
        params: Some(params),
        session_id: session_id.map(str::to_owned),
    })
}

/// Builds a `Page.reload` command optionally bypassing the browser cache.
#[must_use]
pub fn build_page_reload(
    proto: &CdpProtocol,
    ignore_cache: bool,
    session_id: Option<&str>,
) -> CdpCommand {
    CdpCommand {
        id: proto.allocate_id(),
        method: "Page.reload".to_owned(),
        params: Some(json!({ "ignoreCache": ignore_cache })),
        session_id: session_id.map(str::to_owned),
    }
}

/// Builds a `Page.setLifecycleEventsEnabled` toggle so QA runners can await `networkIdle`.
#[must_use]
pub fn build_enable_lifecycle_events(
    proto: &CdpProtocol,
    enabled: bool,
    session_id: Option<&str>,
) -> CdpCommand {
    CdpCommand {
        id: proto.allocate_id(),
        method: "Page.setLifecycleEventsEnabled".to_owned(),
        params: Some(json!({ "enabled": enabled })),
        session_id: session_id.map(str::to_owned),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_screenshot_reload_and_lifecycle_commands() -> Result<()> {
        let proto = CdpProtocol::new();
        let shot = build_capture_screenshot(
            &proto,
            &ScreenshotOptions {
                format: ScreenshotFormat::Jpeg { quality: 85 },
                from_surface: true,
                capture_beyond_viewport: false,
            },
            Some("tab-1"),
        )?;
        assert_eq!(shot.method, "Page.captureScreenshot");
        assert!(build_capture_screenshot(
            &proto,
            &ScreenshotOptions {
                format: ScreenshotFormat::Jpeg { quality: 105 },
                ..ScreenshotOptions::default()
            },
            None,
        )
        .is_err());

        let reload = build_page_reload(&proto, true, None);
        assert_eq!(reload.method, "Page.reload");
        Ok(())
    }
}
