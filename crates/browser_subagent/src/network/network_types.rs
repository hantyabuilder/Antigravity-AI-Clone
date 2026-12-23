//! Module `browser_subagent::network::network_types`.
//!
//! Domain responsibility: HTTP status classification, console/network failure
//! assertion thresholds, and origin allowlist rules for QA sub-agent runs.

use serde::{Deserialize, Serialize};

use crate::error::{BrowserSubagentError, Result};
use crate::network::network_engine::{NetworkLogEntry, ResourceType};

/// Assertion policy specifying which HTTP failures fail a browser QA check.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkAssertionPolicy {
    pub fail_on_5xx: bool,
    pub fail_on_4xx_document_or_fetch: bool,
    pub ignored_hosts: Vec<String>,
    pub max_allowed_failed_assets: usize,
}

impl Default for NetworkAssertionPolicy {
    fn default() -> Self {
        Self {
            fail_on_5xx: true,
            fail_on_4xx_document_or_fetch: true,
            ignored_hosts: vec!["favicon.ico".to_owned()],
            max_allowed_failed_assets: 0,
        }
    }
}

/// Summary report classifying HTTP/transport errors logged during a QA session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkAuditReport {
    pub total_requests: usize,
    pub blocked_requests: usize,
    pub critical_failures: Vec<String>,
    pub non_critical_failures: usize,
    pub passed: bool,
}

impl NetworkAuditReport {
    /// Evaluates recorded [`NetworkLogEntry`] items against `policy`.
    #[must_use]
    pub fn evaluate(entries: &[NetworkLogEntry], policy: &NetworkAssertionPolicy) -> Self {
        let mut blocked_requests = 0usize;
        let mut critical_failures = Vec::new();
        let mut non_critical_failures = 0usize;

        for entry in entries {
            if entry.blocked_by_rule.is_some() {
                blocked_requests = blocked_requests.saturating_add(1);
                continue;
            }
            if !entry.is_failure() {
                continue;
            }
            if policy
                .ignored_hosts
                .iter()
                .any(|ignored| entry.url.contains(ignored))
            {
                continue;
            }
            let status = entry.status.unwrap_or(0);
            let is_critical = (policy.fail_on_5xx && status >= 500)
                || entry.failed_reason.is_some()
                || (policy.fail_on_4xx_document_or_fetch
                    && status >= 400
                    && matches!(entry.resource, ResourceType::Document | ResourceType::Fetch));

            if is_critical {
                critical_failures.push(format!("{} ({})", entry.url, status));
            } else {
                non_critical_failures = non_critical_failures.saturating_add(1);
            }
        }

        let passed = critical_failures.is_empty()
            && non_critical_failures <= policy.max_allowed_failed_assets;
        Self {
            total_requests: entries.len(),
            blocked_requests,
            critical_failures,
            non_critical_failures,
            passed,
        }
    }
}

/// Normalizes an HTTP method label and rejects empty values.
pub fn validate_http_method(raw: &str) -> Result<String> {
    let upper = raw.trim().to_ascii_uppercase();
    if upper.is_empty() || !upper.chars().all(|c| c.is_ascii_alphabetic()) {
        return Err(BrowserSubagentError::InvalidState(format!(
            "invalid HTTP method '{raw}'"
        )));
    }
    Ok(upper)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_5xx_and_fetch_4xx_as_critical_failures() -> Result<()> {
        assert_eq!(validate_http_method("post")?, "POST");
        let logs = vec![
            NetworkLogEntry {
                url: "https://app.local/api/auth".to_owned(),
                method: "POST".to_owned(),
                resource: ResourceType::Fetch,
                status: Some(502),
                failed_reason: None,
                blocked_by_rule: None,
            },
            NetworkLogEntry {
                url: "https://analytics.bad/pixel.js".to_owned(),
                method: "GET".to_owned(),
                resource: ResourceType::Script,
                status: None,
                failed_reason: None,
                blocked_by_rule: Some("block-analytics".to_owned()),
            },
        ];

        let report = NetworkAuditReport::evaluate(&logs, &NetworkAssertionPolicy::default());
        assert!(!report.passed);
        assert_eq!(report.blocked_requests, 1);
        assert_eq!(report.critical_failures.len(), 1);
        Ok(())
    }
}
