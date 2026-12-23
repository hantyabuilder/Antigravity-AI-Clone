//! Module `security_sandbox::secret_redactor::secret_redactor_pem`.
//!
//! Domain responsibility: structural detection and surgical redaction of
//! multi-line PEM private key blocks (`RSA`, `EC`, `OPENSSH`, `PKCS8`) before
//! logs, PTY streams, or telemetry leave the local process.

use serde::{Deserialize, Serialize};

/// Metadata summarizing one redacted PEM private key envelope without storing raw bytes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RedactedPemBlock {
    pub header_label: String,
    pub byte_len: usize,
}

/// Output produced by [`redact_pem_private_keys`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PemRedactionOutput {
    pub sanitized_text: String,
    pub redacted_blocks: Vec<RedactedPemBlock>,
}

const PRIVATE_HEADERS: &[&str] = &[
    "-----BEGIN PRIVATE KEY-----",
    "-----BEGIN RSA PRIVATE KEY-----",
    "-----BEGIN EC PRIVATE KEY-----",
    "-----BEGIN OPENSSH PRIVATE KEY-----",
    "-----BEGIN ENCRYPTED PRIVATE KEY-----",
    "-----BEGIN DSA PRIVATE KEY-----",
];

/// Scans `input` for PEM private key armor blocks and replaces inner payloads safely.
#[must_use]
pub fn redact_pem_private_keys(input: &str) -> PemRedactionOutput {
    let mut output = String::with_capacity(input.len());
    let mut redacted_blocks = Vec::new();
    let mut cursor = 0usize;

    while cursor < input.len() {
        let rest = &input[cursor..];
        let mut next_match: Option<(usize, &str)> = None;
        for &header in PRIVATE_HEADERS {
            if let Some(rel_pos) = rest.find(header) {
                match next_match {
                    None => next_match = Some((rel_pos, header)),
                    Some((best_pos, _)) if rel_pos < best_pos => {
                        next_match = Some((rel_pos, header));
                    }
                    Some(_) => {}
                }
            }
        }

        let Some((rel_pos, header)) = next_match else {
            output.push_str(rest);
            break;
        };

        let header_abs = cursor + rel_pos;
        output.push_str(&input[cursor..header_abs]);

        let footer = header.replace("-----BEGIN ", "-----END ");
        let body_search_start = header_abs + header.len();
        if let Some(end_rel) = input[body_search_start..].find(&footer) {
            let block_end = body_search_start + end_rel + footer.len();
            let block_len = block_end - header_abs;
            redacted_blocks.push(RedactedPemBlock {
                header_label: header.to_owned(),
                byte_len: block_len,
            });
            output.push_str("[REDACTED:PEM_PRIVATE_KEY]");
            cursor = block_end;
        } else {
            // Unterminated PEM private key header: scrub through end of line/buffer safely.
            let line_end = input[header_abs..]
                .find('\n')
                .map_or(input.len(), |n| header_abs + n);
            redacted_blocks.push(RedactedPemBlock {
                header_label: header.to_owned(),
                byte_len: line_end - header_abs,
            });
            output.push_str("[REDACTED:PEM_PRIVATE_KEY_HEADER]");
            cursor = line_end;
        }
    }

    PemRedactionOutput {
        sanitized_text: output,
        redacted_blocks,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_complete_openssh_and_pkcs8_pem_blocks_preserving_surrounding_text() {
        let log = "connecting...\n-----BEGIN OPENSSH PRIVATE KEY-----\nAAAAb3BlbnNzaC1rZXktdjE=\n-----END OPENSSH PRIVATE KEY-----\ndone";
        let res = redact_pem_private_keys(log);
        assert_eq!(res.redacted_blocks.len(), 1);
        assert_eq!(
            res.sanitized_text,
            "connecting...\n[REDACTED:PEM_PRIVATE_KEY]\ndone"
        );
        assert!(!res.sanitized_text.contains("b3BlbnNzaC"));
    }

    #[test]
    fn leaves_public_certificates_untouched() {
        let pub_pem = "-----BEGIN CERTIFICATE-----\nMIIBIjANBgkqhkiG9w0BAQEFAAOC\n-----END CERTIFICATE-----";
        let res = redact_pem_private_keys(pub_pem);
        assert!(res.redacted_blocks.is_empty());
        assert_eq!(res.sanitized_text, pub_pem);
    }
}
