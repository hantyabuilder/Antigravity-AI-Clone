//! Module `editor_core::encoding::bom_detect`.
//!
//! Domain responsibility: byte-order mark (BOM) sniffing, binary buffer
//! detection, and zero-unwrap UTF-8 / UTF-16 LE / UTF-16 BE decoding for
//! workspace file loading.

use crate::error::{EditorCoreError, Result};
use serde::{Deserialize, Serialize};
use tracing::debug;

/// Detected character encoding variant for a loaded buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextEncoding {
    Utf8,
    Utf8Bom,
    Utf16Le,
    Utf16Be,
    Utf32Le,
    Utf32Be,
}

/// BOM inspection report emitted by [`detect_bom`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BomDetection {
    pub encoding: TextEncoding,
    pub bom_bytes: usize,
}

/// Decoded UTF-8 text coupled with its original detected encoding metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DecodedText {
    pub encoding: TextEncoding,
    pub bom_bytes: usize,
    pub text: String,
}

/// Inspects the leading bytes of a file buffer for UTF BOM signatures.
#[must_use]
pub fn detect_bom(bytes: &[u8]) -> BomDetection {
    if bytes.starts_with(&[0xFF, 0xFE, 0x00, 0x00]) {
        BomDetection {
            encoding: TextEncoding::Utf32Le,
            bom_bytes: 4,
        }
    } else if bytes.starts_with(&[0x00, 0x00, 0xFE, 0xFF]) {
        BomDetection {
            encoding: TextEncoding::Utf32Be,
            bom_bytes: 4,
        }
    } else if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        BomDetection {
            encoding: TextEncoding::Utf8Bom,
            bom_bytes: 3,
        }
    } else if bytes.starts_with(&[0xFF, 0xFE]) {
        BomDetection {
            encoding: TextEncoding::Utf16Le,
            bom_bytes: 2,
        }
    } else if bytes.starts_with(&[0xFE, 0xFF]) {
        BomDetection {
            encoding: TextEncoding::Utf16Be,
            bom_bytes: 2,
        }
    } else {
        BomDetection {
            encoding: TextEncoding::Utf8,
            bom_bytes: 0,
        }
    }
}

/// Strips a leading UTF-8 BOM if present, returning a borrowed subslice.
#[must_use]
pub fn strip_utf8_bom(bytes: &[u8]) -> (&[u8], bool) {
    if let Some(rest) = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        (rest, true)
    } else {
        (bytes, false)
    }
}

/// Heuristically classifies a byte buffer as binary when it contains NUL bytes
/// outside a UTF-16/UTF-32 BOM context.
#[must_use]
pub fn is_likely_binary(bytes: &[u8]) -> bool {
    let det = detect_bom(bytes);
    if !matches!(det.encoding, TextEncoding::Utf8 | TextEncoding::Utf8Bom) {
        return false;
    }
    let sample_len = bytes.len().min(8192);
    bytes[det.bom_bytes..sample_len].contains(&0)
}

/// Decodes UTF-8, UTF-8 BOM, UTF-16 LE, or UTF-16 BE byte slices into a UTF-8 `String`.
pub fn decode_bytes(bytes: &[u8]) -> Result<DecodedText> {
    let det = detect_bom(bytes);
    let payload = &bytes[det.bom_bytes..];
    debug!(target: "editor_core", encoding = ?det.encoding, bytes = bytes.len(), "decoding buffer");

    let text = match det.encoding {
        TextEncoding::Utf8 | TextEncoding::Utf8Bom => std::str::from_utf8(payload)
            .map(str::to_owned)
            .map_err(|err| EditorCoreError::InvalidState(format!("invalid UTF-8 sequence: {err}")))?,
        TextEncoding::Utf16Le => decode_utf16(payload, true)?,
        TextEncoding::Utf16Be => decode_utf16(payload, false)?,
        TextEncoding::Utf32Le | TextEncoding::Utf32Be => {
            return Err(EditorCoreError::InvalidState(format!(
                "encoding {:?} requires transcoding before editing",
                det.encoding
            )));
        }
    };

    Ok(DecodedText {
        encoding: det.encoding,
        bom_bytes: det.bom_bytes,
        text,
    })
}

/// Encodes UTF-8 `text` back to bytes prepending the original BOM when applicable.
#[must_use]
pub fn encode_with_bom(text: &str, encoding: TextEncoding) -> Vec<u8> {
    match encoding {
        TextEncoding::Utf8 => text.as_bytes().to_vec(),
        TextEncoding::Utf8Bom => {
            let mut out = Vec::with_capacity(3 + text.len());
            out.extend_from_slice(&[0xEF, 0xBB, 0xBF]);
            out.extend_from_slice(text.as_bytes());
            out
        }
        TextEncoding::Utf16Le => {
            let units: Vec<u16> = text.encode_utf16().collect();
            let mut out = Vec::with_capacity(2 + units.len() * 2);
            out.extend_from_slice(&[0xFF, 0xFE]);
            for u in units {
                out.extend_from_slice(&u.to_le_bytes());
            }
            out
        }
        TextEncoding::Utf16Be => {
            let units: Vec<u16> = text.encode_utf16().collect();
            let mut out = Vec::with_capacity(2 + units.len() * 2);
            out.extend_from_slice(&[0xFE, 0xFF]);
            for u in units {
                out.extend_from_slice(&u.to_be_bytes());
            }
            out
        }
        TextEncoding::Utf32Le | TextEncoding::Utf32Be => text.as_bytes().to_vec(),
    }
}

fn decode_utf16(payload: &[u8], little_endian: bool) -> Result<String> {
    if payload.len() % 2 != 0 {
        return Err(EditorCoreError::InvalidState(
            "UTF-16 byte stream has odd byte length".to_owned(),
        ));
    }
    let mut units = Vec::with_capacity(payload.len() / 2);
    for pair in payload.chunks_exact(2) {
        let code = if little_endian {
            u16::from_le_bytes([pair[0], pair[1]])
        } else {
            u16::from_be_bytes([pair[0], pair[1]])
        };
        units.push(code);
    }
    String::from_utf16(&units)
        .map_err(|err| EditorCoreError::InvalidState(format!("invalid UTF-16 surrogate pair: {err}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_and_roundtrips_utf8_bom_and_utf16() -> Result<()> {
        let utf8_bom = b"\xEF\xBB\xBFhello";
        let dec = decode_bytes(utf8_bom)?;
        assert_eq!(dec.encoding, TextEncoding::Utf8Bom);
        assert_eq!(dec.text, "hello");
        assert_eq!(encode_with_bom(&dec.text, dec.encoding), utf8_bom);

        let utf16_bytes = encode_with_bom("hi😀", TextEncoding::Utf16Le);
        let dec16 = decode_bytes(&utf16_bytes)?;
        assert_eq!(dec16.encoding, TextEncoding::Utf16Le);
        assert_eq!(dec16.text, "hi😀");
        assert!(!is_likely_binary(&utf16_bytes));
        assert!(is_likely_binary(b"abc\x00def"));
        Ok(())
    }
}
