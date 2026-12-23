//! Module `editor_core::encoding::bom_strip`.
//!
//! Domain responsibility: detection, removal, and re-emission of Unicode Byte
//! Order Marks (`UTF-8`, `UTF-16 LE`, `UTF-16 BE`, `UTF-32 LE/BE`) when loading
//! and saving files with strict round-trip fidelity.

use serde::{Deserialize, Serialize};

/// Recognized Unicode Byte Order Mark variants preserved for file saving.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BomKind {
    #[default]
    None,
    Utf8,
    Utf16Le,
    Utf16Be,
    Utf32Le,
    Utf32Be,
}

impl BomKind {
    /// Raw leading byte sequence corresponding to this BOM variant.
    #[must_use]
    pub const fn bytes(self) -> &'static [u8] {
        match self {
            Self::None => &[],
            Self::Utf8 => &[0xEF, 0xBB, 0xBF],
            Self::Utf16Le => &[0xFF, 0xFE],
            Self::Utf16Be => &[0xFE, 0xFF],
            Self::Utf32Le => &[0xFF, 0xFE, 0x00, 0x00],
            Self::Utf32Be => &[0x00, 0x00, 0xFE, 0xFF],
        }
    }

    /// Length of the BOM header in bytes (`0` when [`BomKind::None`]).
    #[must_use]
    pub const fn len(self) -> usize {
        self.bytes().len()
    }

    /// Returns `true` when no BOM header is present.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        matches!(self, Self::None)
    }
}

/// Inspects raw file bytes, returning detected [`BomKind`] and the body slice without BOM.
#[must_use]
pub fn strip_bom_bytes(raw: &[u8]) -> (BomKind, &[u8]) {
    if raw.starts_with(BomKind::Utf32Le.bytes()) {
        return (BomKind::Utf32Le, &raw[4..]);
    }
    if raw.starts_with(BomKind::Utf32Be.bytes()) {
        return (BomKind::Utf32Be, &raw[4..]);
    }
    if raw.starts_with(BomKind::Utf8.bytes()) {
        return (BomKind::Utf8, &raw[3..]);
    }
    if raw.starts_with(BomKind::Utf16Le.bytes()) {
        return (BomKind::Utf16Le, &raw[2..]);
    }
    if raw.starts_with(BomKind::Utf16Be.bytes()) {
        return (BomKind::Utf16Be, &raw[2..]);
    }
    (BomKind::None, raw)
}

/// Strips a leading UTF-8 BOM (`\u{FEFF}`) from an already decoded string slice.
#[must_use]
pub fn strip_utf8_bom_str(text: &str) -> (bool, &str) {
    match text.strip_prefix('\u{FEFF}') {
        Some(rest) => (true, rest),
        None => (false, text),
    }
}

/// Prepends `bom` bytes ahead of `payload` when persisting an edited buffer back to disk.
#[must_use]
pub fn prepend_bom_bytes(bom: BomKind, payload: &[u8]) -> Vec<u8> {
    let prefix = bom.bytes();
    let mut out = Vec::with_capacity(prefix.len().saturating_add(payload.len()));
    out.extend_from_slice(prefix);
    out.extend_from_slice(payload);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_strips_and_roundtrips_utf8_and_utf32_boms() {
        let utf8_file = b"\xEF\xBB\xBFfn main() {}";
        let (kind, body) = strip_bom_bytes(utf8_file);
        assert_eq!(kind, BomKind::Utf8);
        assert_eq!(body, b"fn main() {}");
        assert_eq!(prepend_bom_bytes(kind, body), utf8_file);

        // UTF-32 LE starts with FF FE 00 00 and must not be confused with UTF-16 LE (FF FE).
        let utf32_file = b"\xFF\xFE\x00\x00a\x00\x00\x00";
        let (kind32, body32) = strip_bom_bytes(utf32_file);
        assert_eq!(kind32, BomKind::Utf32Le);
        assert_eq!(body32.len(), 4);

        let (had_bom, clean) = strip_utf8_bom_str("\u{FEFF}hello");
        assert!(had_bom);
        assert_eq!(clean, "hello");
    }
}
