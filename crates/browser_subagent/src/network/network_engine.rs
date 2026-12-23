//! Browser network request interceptor and HTTP failure recorder for QA verification.

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{BrowserSubagentError, Result};

/// Broad browser resource category attached to CDP network events.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResourceType {
    Document,
    Script,
    Stylesheet,
    Image,
    Font,
    Fetch,
    Other,
}

/// Request interception rule matching hosts or resource categories.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum InterceptRule {
    BlockHostSuffix { name: String, suffix: String },
    BlockResourceType { name: String, resource: ResourceType },
}

/// Decision emitted by [`NetworkEngine::evaluate_request`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum InterceptDecision {
    Allow,
    Block { rule: String },
}

/// Observed HTTP request/response outcome logged during a QA run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkLogEntry {
    pub url: String,
    pub method: String,
    pub resource: ResourceType,
    pub status: Option<u16>,
    pub failed_reason: Option<String>,
    pub blocked_by_rule: Option<String>,
}

impl NetworkLogEntry {
    /// Returns `true` when the request failed due to transport error or HTTP 4xx/5xx status.
    #[must_use]
    pub fn is_failure(&self) -> bool {
        self.blocked_by_rule.is_none()
            && (self.failed_reason.is_some() || self.status.is_some_and(|code| code >= 400))
    }
}

/// Tracks request interception rules and logs HTTP traffic outcomes for browser QA assertions.
#[derive(Debug, Clone, Default)]
pub struct NetworkEngine {
    rules: Vec<InterceptRule>,
    log: Vec<NetworkLogEntry>,
}

impl NetworkEngine {
    /// Creates an empty network controller.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers an interception rule validated for non-empty rule metadata.
    pub fn add_rule(&mut self, rule: InterceptRule) -> Result<()> {
        match &rule {
            InterceptRule::BlockHostSuffix { name, suffix } => {
                if name.trim().is_empty() || suffix.trim().is_empty() {
                    return Err(BrowserSubagentError::InvalidState(
                        "host-blocking rule name and suffix cannot be empty".to_owned(),
                    ));
                }
            }
            InterceptRule::BlockResourceType { name, .. } => {
                if name.trim().is_empty() {
                    return Err(BrowserSubagentError::InvalidState(
                        "resource-blocking rule name cannot be empty".to_owned(),
                    ));
                }
            }
        }
        self.rules.push(rule);
        Ok(())
    }

    /// Evaluates whether an outbound browser request should proceed or be aborted.
    #[must_use]
    pub fn evaluate_request(&self, url: &str, resource: ResourceType) -> InterceptDecision {
        let host = extract_host(url).unwrap_or("");
        for rule in &self.rules {
            match rule {
                InterceptRule::BlockHostSuffix { name, suffix } => {
                    if host.ends_with(suffix.as_str()) {
                        return InterceptDecision::Block { rule: name.clone() };
                    }
                }
                InterceptRule::BlockResourceType {
                    name,
                    resource: blocked_kind,
                } => {
                    if *blocked_kind == resource {
                        return InterceptDecision::Block { rule: name.clone() };
                    }
                }
            }
        }
        InterceptDecision::Allow
    }

    /// Appends a completed, failed, or blocked request entry to the session log.
    pub fn record(&mut self, entry: NetworkLogEntry) {
        debug!(
            target: "browser_subagent",
            url = %entry.url,
            status = ?entry.status,
            blocked = ?entry.blocked_by_rule,
            "recorded browser network event"
        );
        self.log.push(entry);
    }

    /// Returns all non-blocked HTTP 4xx/5xx or transport failures observed in this session.
    #[must_use]
    pub fn failures(&self) -> Vec<&NetworkLogEntry> {
        self.log.iter().filter(|e| e.is_failure()).collect()
    }

    /// Returns the full recorded network log.
    #[must_use]
    pub fn log(&self) -> &[NetworkLogEntry] {
        &self.log
    }
}

fn extract_host(url: &str) -> Option<&str> {
    let after_scheme = url.split_once("://")?.1;
    let authority = after_scheme.split(['/', '?', '#']).next()?;
    let host = authority.split(':').next()?;
    if host.is_empty() { None } else { Some(host) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intercepts_blocked_hosts_and_surfaces_unblocked_failures() -> Result<()> {
        let mut net = NetworkEngine::new();
        net.add_rule(InterceptRule::BlockHostSuffix {
            name: "no-analytics".to_owned(),
            suffix: "analytics.example".to_owned(),
        })?;
        net.add_rule(InterceptRule::BlockResourceType {
            name: "skip-images".to_owned(),
            resource: ResourceType::Image,
        })?;

        assert_eq!(
            net.evaluate_request("https://cdn.analytics.example/p.js", ResourceType::Script),
            InterceptDecision::Block {
                rule: "no-analytics".to_owned()
            }
        );
        assert_eq!(
            net.evaluate_request("http://localhost:3000/logo.png", ResourceType::Image),
            InterceptDecision::Block {
                rule: "skip-images".to_owned()
            }
        );
        assert_eq!(
            net.evaluate_request("http://localhost:3000/api/data", ResourceType::Fetch),
            InterceptDecision::Allow
        );

        net.record(NetworkLogEntry {
            url: "http://localhost:3000/api/fail".to_owned(),
            method: "GET".to_owned(),
            resource: ResourceType::Fetch,
            status: Some(500),
            failed_reason: None,
            blocked_by_rule: None,
        });
        net.record(NetworkLogEntry {
            url: "https://cdn.analytics.example/p.js".to_owned(),
            method: "GET".to_owned(),
            resource: ResourceType::Script,
            status: None,
            failed_reason: Some("aborted".to_owned()),
            blocked_by_rule: Some("no-analytics".to_owned()),
        });
        assert_eq!(net.failures().len(), 1);
        assert_eq!(net.failures()[0].status, Some(500));
        Ok(())
    }
}
