//! Module `editor_core::encoding::utf16_codec`.
//!
//! Domain responsibility: exact bidirectional UTF-8 byte offset <-> UTF-16 code
//! unit conversion required for LSP 3.17 positions and surrogate-pair safety.

use crate::error::{EditorCoreError, Result};
use serde::{Deserialize, Serialize};
use tracing::debug;

/// Paired byte and UTF-16 column coordinate along a single line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Utf16Mapping {
    pub utf8_byte: usize,
    pub utf16_units: usize,
}

/// Counts total UTF-16 code units needed to encode `text` (`len_utf16` sum).
#[must_use]
pub fn utf16_len(text: &str) -> usize {
    text.chars().map(char::len_utf16).sum()
}

/// Converts a UTF-8 byte offset inside `line` into a UTF-16 code-unit offset.
pub fn utf8_byte_to_utf16_col(line: &str, byte_offset: usize) -> Result<usize> {
    if byte_offset > line.len() {
        return Err(EditorCoreError::InvalidState(format!(
            "byte_offset {byte_offset} exceeds line length {}",
            line.len()
        )));
    }
    if !line.is_char_boundary(byte_offset) {
        return Err(EditorCoreError::InvalidState(format!(
            "byte_offset {byte_offset} is not on a UTF-8 character boundary"
        )));
    }
    Ok(utf16_len(&line[..byte_offset]))
}

/// Converts a UTF-16 code-unit offset inside `line` into a UTF-8 byte offset.
/// If `utf16_col` lands on the low surrogate of a 4-byte character, snaps cleanly
/// to the character boundary before that codepoint when `clamp_surrogate` is true.
pub fn utf16_col_to_utf8_byte(
    line: &str,
    utf16_col: usize,
    clamp_surrogate: bool,
) -> Result<usize> {
    let mut current_u16 = 0usize;
    for (byte_idx, ch) in line.char_indices() {
        if current_u16 == utf16_col {
            return Ok(byte_idx);
        }
        let step = ch.len_utf16();
        if current_u16 + step > utf16_col {
            if clamp_surrogate {
                return Ok(byte_idx);
            }
            return Err(EditorCoreError::InvalidState(format!(
                "utf16_col {utf16_col} splits a UTF-16 surrogate pair at byte {byte_idx}"
            )));
        }
        current_u16 += step;
    }

    if utf16_col == current_u16 || clamp_surrogate {
        return Ok(line.len());
    }

    Err(EditorCoreError::InvalidState(format!(
        "utf16_col {utf16_col} exceeds line UTF-16 length {current_u16}"
    )))
}

/// Converts a batch of UTF-8 byte columns along `line` into [`Utf16Mapping`] entries.
pub fn batch_utf8_to_utf16(line: &str, byte_offsets: &[usize]) -> Result<Vec<Utf16Mapping>> {
    let mut results = Vec::with_capacity(byte_offsets.len());
    for &offset in byte_offsets {
        let u16_col = utf8_byte_to_utf16_col(line, offset)?;
        results.push(Utf16Mapping {
            utf8_byte: offset,
            utf16_units: u16_col,
        });
    }
    debug!(
        target: "editor_core",
        count = results.len(),
        line_u16_len = utf16_len(line),
        "mapped UTF-8 offsets to UTF-16 code units"
    );
    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_astral_emojis_and_bmp_multibyte_roundtrip() -> Result<()> {
        let line = "a🦀βz";
        // 'a' (1B, 1u16), '🦀' (4B, 2u16), 'β' (2B, 1u16), 'z' (1B, 1u16)
        assert_eq!(utf16_len(line), 5);
        assert_eq!(utf8_byte_to_utf16_col(line, 5)?, 3);
        assert_eq!(utf16_col_to_utf8_byte(line, 3, false)?, 5);
        // Landing on low surrogate (utf16 index 2 inside '🦀') clamps safely when requested.
        assert_eq!(utf16_col_to_utf8_byte(line, 2, true)?, 1);
        assert!(utf16_col_to_utf8_byte(line, 2, false).is_err());
        Ok(())
    }

    #[test]
    fn rejects_split_utf8_byte_offset() {
        let line = "🦀";
        assert!(utf8_byte_to_utf16_col(line, 2).is_err());
    }
}
