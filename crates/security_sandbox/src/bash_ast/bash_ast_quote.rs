//! Module `security_sandbox::bash_ast::bash_ast_quote`.
//!
//! Domain responsibility: POSIX/Bash shell quote-state tokenizer handling single
//! quotes (`'...'`), double quotes (`"..."`), backslash escapes, and ANSI-C
//! `$'...'` quoting so command risk analyzers never misread quoted strings as
//! shell metacharacters.

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{Result, SecuritySandboxError};

/// Quoting context surrounding a parsed shell word fragment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum QuoteContext {
    Unquoted,
    SingleQuoted,
    DoubleQuoted,
    AnsiCQuoted,
}

/// Decoded token segment preserving whether expansions/metacharacters were active.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuotedSegment {
    pub context: QuoteContext,
    pub raw: String,
    pub unescaped: String,
    pub allows_expansion: bool,
}

/// Parses a single shell argument word into [`QuotedSegment`] spans, rejecting unterminated quotes.
pub fn parse_shell_quotes(word: &str) -> Result<Vec<QuotedSegment>> {
    let bytes = word.as_bytes();
    let mut segments = Vec::new();
    let mut i = 0usize;

    while i < bytes.len() {
        if bytes[i] == b'\'' {
            let start = i;
            i += 1;
            let body_start = i;
            while i < bytes.len() && bytes[i] != b'\'' {
                i += 1;
            }
            if i >= bytes.len() {
                return Err(SecuritySandboxError::Protocol(
                    "unterminated single-quoted shell string".to_owned(),
                ));
            }
            let body = &word[body_start..i];
            i += 1;
            segments.push(QuotedSegment {
                context: QuoteContext::SingleQuoted,
                raw: word[start..i].to_owned(),
                unescaped: body.to_owned(),
                allows_expansion: false,
            });
        } else if bytes[i] == b'$' && i + 1 < bytes.len() && bytes[i + 1] == b'\'' {
            let start = i;
            i += 2;
            let mut decoded = String::new();
            let mut closed = false;
            while i < bytes.len() {
                if bytes[i] == b'\\' && i + 1 < bytes.len() {
                    decoded.push(decode_ansic_escape(bytes[i + 1]));
                    i += 2;
                } else if bytes[i] == b'\'' {
                    i += 1;
                    closed = true;
                    break;
                } else {
                    decoded.push(bytes[i] as char);
                    i += 1;
                }
            }
            if !closed {
                return Err(SecuritySandboxError::Protocol(
                    "unterminated ANSI-C $'...' shell string".to_owned(),
                ));
            }
            segments.push(QuotedSegment {
                context: QuoteContext::AnsiCQuoted,
                raw: word[start..i].to_owned(),
                unescaped: decoded,
                allows_expansion: false,
            });
        } else if bytes[i] == b'"' {
            let start = i;
            i += 1;
            let mut decoded = String::new();
            let mut closed = false;
            while i < bytes.len() {
                if bytes[i] == b'\\' && i + 1 < bytes.len() {
                    let next = bytes[i + 1];
                    if matches!(next, b'"' | b'\\' | b'$' | b'`') {
                        decoded.push(next as char);
                    } else {
                        decoded.push('\\');
                        decoded.push(next as char);
                    }
                    i += 2;
                } else if bytes[i] == b'"' {
                    i += 1;
                    closed = true;
                    break;
                } else {
                    decoded.push(bytes[i] as char);
                    i += 1;
                }
            }
            if !closed {
                return Err(SecuritySandboxError::Protocol(
                    "unterminated double-quoted shell string".to_owned(),
                ));
            }
            segments.push(QuotedSegment {
                context: QuoteContext::DoubleQuoted,
                raw: word[start..i].to_owned(),
                unescaped: decoded,
                allows_expansion: true,
            });
        } else {
            let start = i;
            let mut decoded = String::new();
            while i < bytes.len() && !matches!(bytes[i], b'\'' | b'"') {
                if bytes[i] == b'$' && i + 1 < bytes.len() && bytes[i + 1] == b'\'' {
                    break;
                }
                if bytes[i] == b'\\' && i + 1 < bytes.len() {
                    decoded.push(bytes[i + 1] as char);
                    i += 2;
                } else {
                    decoded.push(bytes[i] as char);
                    i += 1;
                }
            }
            segments.push(QuotedSegment {
                context: QuoteContext::Unquoted,
                raw: word[start..i].to_owned(),
                unescaped: decoded,
                allows_expansion: true,
            });
        }
    }

    debug!(
        target: "security_sandbox",
        segment_count = segments.len(),
        "parsed shell quote contexts"
    );
    Ok(segments)
}

const fn decode_ansic_escape(b: u8) -> char {
    match b {
        b'n' => '\n',
        b'r' => '\r',
        b't' => '\t',
        b'\\' => '\\',
        b'\'' => '\'',
        _ => b as char,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_mixed_single_double_and_ansic_quotes() -> Result<()> {
        let segs = parse_shell_quotes(r#"prefix-'lit$x'+"hi\n"$'\t'"#)?;
        assert_eq!(segs.len(), 5);
        assert_eq!(segs[1].context, QuoteContext::SingleQuoted);
        assert!(!segs[1].allows_expansion);
        assert_eq!(segs[1].unescaped, "lit$x");
        assert_eq!(segs[4].context, QuoteContext::AnsiCQuoted);
        assert_eq!(segs[4].unescaped, "\t");

        assert!(parse_shell_quotes("'unterminated").is_err());
        Ok(())
    }
}
