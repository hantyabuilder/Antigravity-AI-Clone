//! Module `llm_router::streaming::utf8_line_buf`.
//!
//! Domain responsibility: bounded, packet-split-safe incremental UTF-8 line
//! decoder handling multi-byte codepoints spanning arbitrary chunk boundaries.

use crate::error::{LlmRouterError, Result};
use tracing::debug;

/// Default maximum buffered bytes allowed per streaming line (1 MiB).
pub const DEFAULT_MAX_LINE_BYTES: usize = 1024 * 1024;

/// Streaming line decoder preserving incomplete UTF-8 sequences between chunks.
#[derive(Debug, Clone)]
pub struct Utf8LineBuffer {
    max_line_bytes: usize,
    pending: Vec<u8>,
    last_was_cr: bool,
    emitted_lines: u64,
}

impl Default for Utf8LineBuffer {
    fn default() -> Self {
        Self::new(DEFAULT_MAX_LINE_BYTES)
    }
}

impl Utf8LineBuffer {
    /// Creates a bounded line decoder enforcing `max_line_bytes`.
    #[must_use]
    pub fn new(max_line_bytes: usize) -> Self {
        Self {
            max_line_bytes: max_line_bytes.max(128),
            pending: Vec::with_capacity(512),
            last_was_cr: false,
            emitted_lines: 0,
        }
    }

    /// Feeds raw bytes from an async stream chunk and returns completed UTF-8 lines.
    pub fn push_bytes(&mut self, chunk: &[u8]) -> Result<Vec<String>> {
        let mut lines = Vec::new();
        for &byte in chunk {
            if self.last_was_cr {
                self.last_was_cr = false;
                if byte == b'\n' {
                    continue;
                }
            }

            if byte == b'\r' {
                self.last_was_cr = true;
                let line = self.drain_valid_line()?;
                lines.push(line);
            } else if byte == b'\n' {
                let line = self.drain_valid_line()?;
                lines.push(line);
            } else {
                if self.pending.len() >= self.max_line_bytes {
                    return Err(LlmRouterError::Protocol(format!(
                        "streaming line exceeded max_line_bytes ({})",
                        self.max_line_bytes
                    )));
                }
                self.pending.push(byte);
                self.verify_valid_utf8_prefix()?;
            }
        }
        Ok(lines)
    }

    /// Flushes any trailing buffered line at EOF, failing if truncated UTF-8 remains.
    pub fn finish(&mut self) -> Result<Option<String>> {
        if self.pending.is_empty() {
            return Ok(None);
        }
        let line = self.drain_valid_line()?;
        Ok(Some(line))
    }

    /// Total number of complete lines emitted so far.
    #[must_use]
    pub fn emitted_lines(&self) -> u64 {
        self.emitted_lines
    }

    fn drain_valid_line(&mut self) -> Result<String> {
        let raw = std::mem::take(&mut self.pending);
        let decoded = String::from_utf8(raw).map_err(|err| {
            LlmRouterError::Protocol(format!("invalid UTF-8 sequence in stream line: {err}"))
        })?;
        self.emitted_lines = self.emitted_lines.saturating_add(1);
        debug!(
            target: "llm_router",
            line_num = self.emitted_lines,
            bytes = decoded.len(),
            "decoded streaming UTF-8 line"
        );
        Ok(decoded)
    }

    fn verify_valid_utf8_prefix(&self) -> Result<()> {
        match std::str::from_utf8(&self.pending) {
            Ok(_) => Ok(()),
            Err(err) => {
                // None means incomplete multi-byte trailing sequence waiting for more bytes.
                if err.error_len().is_none() {
                    Ok(())
                } else {
                    Err(LlmRouterError::Protocol(format!(
                        "malformed UTF-8 byte at offset {}",
                        err.valid_up_to()
                    )))
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_multibyte_emoji_split_across_packet_chunks() -> Result<()> {
        let mut buf = Utf8LineBuffer::default();
        let line_bytes = "hello 🚀 world\r\nsecond".as_bytes();
        // Split right inside the 4-byte rocket emoji (bytes 6..10).
        let first = buf.push_bytes(&line_bytes[..8])?;
        assert!(first.is_empty());

        let second = buf.push_bytes(&line_bytes[8..])?;
        assert_eq!(second, vec!["hello 🚀 world"]);

        let tail = buf.finish()?;
        assert_eq!(tail.as_deref(), Some("second"));
        assert_eq!(buf.emitted_lines(), 2);
        Ok(())
    }

    #[test]
    fn rejects_invalid_utf8_or_oversized_line() {
        let mut bad_utf8 = Utf8LineBuffer::default();
        assert!(bad_utf8.push_bytes(&[0xff, 0xfe]).is_err());

        let mut capped = Utf8LineBuffer::new(128);
        assert!(capped.push_bytes(&[b'a'; 200]).is_err());
    }
}
