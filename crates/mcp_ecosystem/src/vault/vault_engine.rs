//! Scoped MCP credential vault with envelope masking, expiry enforcement, and redacted `Debug`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{McpEcosystemError, Result};

/// Access scope constraining where a stored MCP credential may be attached.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CredentialScope {
    ServerGlobal,
    ToolScoped(String),
}

/// Non-secret metadata exposed safely to UI listings and diagnostics.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CredentialMetadata {
    pub key_id: String,
    pub server_id: String,
    pub scope: CredentialScope,
    pub created_at_s: u64,
    pub expires_at_s: Option<u64>,
}

impl CredentialMetadata {
    /// Returns `true` if this credential has expired as of `now_epoch_s`.
    #[must_use]
    pub fn is_expired(&self, now_epoch_s: u64) -> bool {
        self.expires_at_s.is_some_and(|exp| now_epoch_s >= exp)
    }
}

struct SealedEntry {
    meta: CredentialMetadata,
    ciphertext: Vec<u8>,
    tag: u64,
}

/// Masked in-memory MCP secret store ready to back OS-keychain adapters.
pub struct VaultEngine {
    master_key: [u8; 32],
    entries: BTreeMap<String, SealedEntry>,
}

impl std::fmt::Debug for VaultEngine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VaultEngine")
            .field("master_key", &"[REDACTED]")
            .field("entry_count", &self.entries.len())
            .finish()
    }
}

impl VaultEngine {
    /// Constructs a new vault keyed with a 256-bit envelope key.
    pub fn new(master_key: [u8; 32]) -> Result<Self> {
        if master_key.iter().all(|&b| b == 0) {
            return Err(McpEcosystemError::InvalidState(
                "vault master key cannot be all zeroes".to_owned(),
            ));
        }
        Ok(Self {
            master_key,
            entries: BTreeMap::new(),
        })
    }

    /// Seals and stores a secret value under `key_id`, refusing empty secrets.
    pub fn store(
        &mut self,
        meta: CredentialMetadata,
        secret: &[u8],
    ) -> Result<()> {
        if meta.key_id.trim().is_empty() || meta.server_id.trim().is_empty() {
            return Err(McpEcosystemError::InvalidState(
                "credential key_id and server_id cannot be empty".to_owned(),
            ));
        }
        if secret.is_empty() {
            return Err(McpEcosystemError::InvalidState(
                "cannot store an empty credential secret".to_owned(),
            ));
        }

        let ciphertext = apply_keystream(&self.master_key, &meta.key_id, secret);
        let tag = compute_tag(&self.master_key, &meta.key_id, &ciphertext);
        debug!(
            target: "mcp_ecosystem",
            key_id = %meta.key_id,
            server = %meta.server_id,
            "stored sealed MCP credential"
        );
        self.entries.insert(
            meta.key_id.clone(),
            SealedEntry {
                meta,
                ciphertext,
                tag,
            },
        );
        Ok(())
    }

    /// Unseals a credential after verifying its integrity tag, server scope, and expiration.
    pub fn retrieve(
        &self,
        key_id: &str,
        expected_server: &str,
        tool_name: Option<&str>,
        now_epoch_s: u64,
    ) -> Result<Vec<u8>> {
        let entry = self.entries.get(key_id).ok_or_else(|| {
            McpEcosystemError::NotFound(format!("credential '{key_id}' not found in vault"))
        })?;
        if entry.meta.server_id != expected_server {
            return Err(McpEcosystemError::InvalidState(format!(
                "credential '{key_id}' is not scoped to server '{expected_server}'"
            )));
        }
        if let CredentialScope::ToolScoped(ref allowed_tool) = entry.meta.scope {
            if tool_name != Some(allowed_tool.as_str()) {
                return Err(McpEcosystemError::InvalidState(format!(
                    "credential '{key_id}' restricted to tool '{allowed_tool}'"
                )));
            }
        }
        if entry.meta.is_expired(now_epoch_s) {
            return Err(McpEcosystemError::Timeout(format!(
                "credential '{key_id}' has expired"
            )));
        }

        let expected_tag = compute_tag(&self.master_key, key_id, &entry.ciphertext);
        if !constant_time_eq_u64(entry.tag, expected_tag) {
            return Err(McpEcosystemError::Protocol(format!(
                "credential '{key_id}' integrity verification failed"
            )));
        }

        Ok(apply_keystream(&self.master_key, key_id, &entry.ciphertext))
    }

    /// Deletes a stored credential and zeroes its retained ciphertext buffer.
    pub fn revoke(&mut self, key_id: &str) -> bool {
        if let Some(mut entry) = self.entries.remove(key_id) {
            entry.ciphertext.fill(0);
            true
        } else {
            false
        }
    }

    /// Lists safe metadata for all active credentials without exposing secret bytes.
    #[must_use]
    pub fn list_metadata(&self) -> Vec<&CredentialMetadata> {
        self.entries.values().map(|e| &e.meta).collect()
    }
}

/// Deterministic envelope stream mask scoped by `(master_key, key_id)`.
///
/// Replace with platform keychain / AEAD (e.g. AES-256-GCM) for disk persistence.
fn apply_keystream(master_key: &[u8; 32], key_id: &str, data: &[u8]) -> Vec<u8> {
    let mut state = compute_tag(master_key, key_id, b"stream-init");
    let mut out = Vec::with_capacity(data.len());
    for (idx, &byte) in data.iter().enumerate() {
        let key_byte = master_key[idx % master_key.len()];
        state = state.rotate_left(7).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ u64::from(key_byte);
        let mask = (state & 0xFF) as u8;
        out.push(byte ^ mask);
    }
    out
}

fn compute_tag(master_key: &[u8; 32], key_id: &str, data: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in master_key.iter().chain(key_id.as_bytes()).chain(data.iter()) {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

fn constant_time_eq_u64(a: u64, b: u64) -> bool {
    (a ^ b) == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_server_tool_scoping_expiry_and_redacted_debug() -> Result<()> {
        let mut key = [0u8; 32];
        key[0] = 0x42;
        key[15] = 0x99;

        let mut vault = VaultEngine::new(key)?;
        vault.store(
            CredentialMetadata {
                key_id: "gh-token".to_owned(),
                server_id: "github".to_owned(),
                scope: CredentialScope::ToolScoped("create_pr".to_owned()),
                created_at_s: 100,
                expires_at_s: Some(500),
            },
            b"super-secret-value",
        )?;

        let dbg = format!("{vault:?}");
        assert!(dbg.contains("[REDACTED]"));
        assert!(!dbg.contains("super-secret-value"));

        let ok = vault.retrieve("gh-token", "github", Some("create_pr"), 200)?;
        assert_eq!(ok, b"super-secret-value");
        assert!(vault.retrieve("gh-token", "slack", Some("create_pr"), 200).is_err());
        assert!(vault.retrieve("gh-token", "github", Some("list_repos"), 200).is_err());
        assert!(vault.retrieve("gh-token", "github", Some("create_pr"), 600).is_err());
        assert!(vault.revoke("gh-token"));
        assert!(vault.list_metadata().is_empty());
        Ok(())
    }
}
