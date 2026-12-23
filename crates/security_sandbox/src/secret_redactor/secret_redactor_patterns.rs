//! Module `security_sandbox::secret_redactor::secret_redactor_patterns`.
//!
//! Domain responsibility: zero-regex byte-level pattern scanning for well-known
//! API token prefixes (OpenAI, Anthropic, Google, GitHub, AWS, Slack), Bearer
//! authorization headers, and PEM private-key blocks prior to external LLM egress.

use serde::{Deserialize, Serialize};
use tracing::debug;

/// Category of credential detected during structural prefix scanning.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SecretPatternKind {
    OpenAiKey,
    AnthropicKey,
    GoogleApiKey,
    GitHubToken,
    AwsAccessKeyId,
    SlackToken,
    BearerHeader,
    PemPrivateKeyBlock,
}

/// Byte range `[start, end)` inside scanned text identifying a detected secret.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecretPatternMatch {
    pub kind: SecretPatternKind,
    pub start: usize,
    pub end: usize,
}

#[derive(Debug, Clone, Copy)]
struct PrefixSpec {
    kind: SecretPatternKind,
    prefix: &'static str,
    min_total_len: usize,
}

const PREFIX_SPECS: &[PrefixSpec] = &[
    PrefixSpec {
        kind: SecretPatternKind::AnthropicKey,
        prefix: "sk-ant-",
        min_total_len: 24,
    },
    PrefixSpec {
        kind: SecretPatternKind::OpenAiKey,
        prefix: "sk-proj-",
        min_total_len: 24,
    },
    PrefixSpec {
        kind: SecretPatternKind::OpenAiKey,
        prefix: "sk-",
        min_total_len: 24,
    },
    PrefixSpec {
        kind: SecretPatternKind::GoogleApiKey,
        prefix: "AIza",
        min_total_len: 35,
    },
    PrefixSpec {
        kind: SecretPatternKind::GitHubToken,
        prefix: "ghp_",
        min_total_len: 24,
    },
    PrefixSpec {
        kind: SecretPatternKind::GitHubToken,
        prefix: "github_pat_",
        min_total_len: 32,
    },
    PrefixSpec {
        kind: SecretPatternKind::AwsAccessKeyId,
        prefix: "AKIA",
        min_total_len: 20,
    },
    PrefixSpec {
        kind: SecretPatternKind::SlackToken,
        prefix: "xoxb-",
        min_total_len: 24,
    },
    PrefixSpec {
        kind: SecretPatternKind::SlackToken,
        prefix: "xoxp-",
        min_total_len: 24,
    },
];

/// Scans `input` for known API token prefixes, Bearer headers, and PEM key envelopes.
#[must_use]
pub fn scan_builtin_patterns(input: &str, scan_pem: bool) -> Vec<SecretPatternMatch> {
    let mut matches = Vec::new();
    let bytes = input.as_bytes();
    let mut i = 0usize;

    while i < bytes.len() {
        if scan_pem && input[i..].starts_with("-----BEGIN ") {
            if let Some(end) = find_pem_block_end(input, i) {
                matches.push(SecretPatternMatch {
                    kind: SecretPatternKind::PemPrivateKeyBlock,
                    start: i,
                    end,
                });
                i = end;
                continue;
            }
        }

        if let Some((tok_start, tok_end)) = match_bearer_header(input, i) {
            matches.push(SecretPatternMatch {
                kind: SecretPatternKind::BearerHeader,
                start: tok_start,
                end: tok_end,
            });
            i = tok_end;
            continue;
        }

        if is_token_boundary(bytes, i) {
            let mut matched_here: Option<SecretPatternMatch> = None;
            for spec in PREFIX_SPECS {
                if input[i..].starts_with(spec.prefix) {
                    let end = extend_token_bytes(bytes, i);
                    if end.saturating_sub(i) >= spec.min_total_len {
                        matched_here = Some(SecretPatternMatch {
                            kind: spec.kind,
                            start: i,
                            end,
                        });
                        break;
                    }
                }
            }
            if let Some(m) = matched_here {
                matches.push(m);
                i = m.end;
                continue;
            }
        }

        i = i.saturating_add(1);
    }

    debug!(
        target: "security_sandbox",
        match_count = matches.len(),
        "completed built-in secret pattern scan"
    );
    matches
}

/// Replaces all matched spans in `input` using `[REDACTED]`.
#[must_use]
pub fn mask_pattern_matches(input: &str, matches: &[SecretPatternMatch], tag: &str) -> String {
    if matches.is_empty() {
        return input.to_owned();
    }
    let mut sorted = matches.to_vec();
    sorted.sort_by_key(|m| (m.start, m.end));

    let mut out = String::with_capacity(input.len());
    let mut cursor = 0usize;
    for m in sorted {
        let start = m.start.min(input.len());
        let end = m.end.min(input.len());
        if start < cursor || start >= end {
            continue;
        }
        out.push_str(&input[cursor..start]);
        out.push_str(tag);
        cursor = end;
    }
    out.push_str(&input[cursor..]);
    out
}

fn is_token_boundary(bytes: &[u8], idx: usize) -> bool {
    if idx == 0 {
        return true;
    }
    let prev = bytes[idx - 1];
    !(prev.is_ascii_alphanumeric() || prev == b'_' || prev == b'-')
}

fn extend_token_bytes(bytes: &[u8], start: usize) -> usize {
    let mut i = start;
    while i < bytes.len() {
        let b = bytes[i];
        if b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.') {
            i = i.saturating_add(1);
        } else {
            break;
        }
    }
    i
}

fn match_bearer_header(input: &str, idx: usize) -> Option<(usize, usize)> {
    let rest = &input[idx..];
    if rest.len() < 7 {
        return None;
    }
    let prefix = &rest[..7];
    if !prefix.eq_ignore_ascii_case("bearer ") {
        return None;
    }
    let mut tok_start = idx + 7;
    let bytes = input.as_bytes();
    while tok_start < bytes.len() && bytes[tok_start].is_ascii_whitespace() {
        if bytes[tok_start] == b'\n' || bytes[tok_start] == b'\r' {
            return None;
        }
        tok_start = tok_start.saturating_add(1);
    }
    let tok_end = extend_token_bytes(bytes, tok_start);
    if tok_end.saturating_sub(tok_start) >= 16 {
        Some((tok_start, tok_end))
    } else {
        None
    }
}

fn find_pem_block_end(input: &str, start: usize) -> Option<usize> {
    let header_end = input[start..].find("-----")?;
    let after_first = start + header_end + 5;
    let line_end = input[after_first..].find('\n')?;
    let header_line = &input[start..after_first + line_end];
    if !header_line.contains("PRIVATE KEY") {
        return None;
    }
    let footer_rel = input[start..].find("-----END ")?;
    let after_footer = start + footer_rel;
    let end_dashes = input[after_footer + 9..].find("-----")?;
    Some(after_footer + 9 + end_dashes + 5)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_and_masks_keys_headers_and_pem_blocks() {
        let sample = "Authorization: Bearer tok_supersecretvalue123\n\
                      OPENAI=sk-proj-1234567890abcdefghijklmnop\n\
                      -----BEGIN PRIVATE KEY-----\nMIIEvQIBADANBgkqhkiG9w0BAQEF\n-----END PRIVATE KEY-----";
        let found = scan_builtin_patterns(sample, true);
        assert_eq!(found.len(), 3);
        assert_eq!(found[0].kind, SecretPatternKind::BearerHeader);
        assert_eq!(found[1].kind, SecretPatternKind::OpenAiKey);
        assert_eq!(found[2].kind, SecretPatternKind::PemPrivateKeyBlock);

        let masked = mask_pattern_matches(sample, &found, "[REDACTED]");
        assert!(!masked.contains("tok_supersecretvalue123"));
        assert!(!masked.contains("sk-proj-1234567890"));
        assert!(!masked.contains("MIIEvQIBADANBgkqhkiG9w0BAQEF"));
    }
}
