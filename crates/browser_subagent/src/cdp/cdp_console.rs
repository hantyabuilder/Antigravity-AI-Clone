//! Module `browser_subagent::cdp::cdp_console`.
//!
//! Domain responsibility: tracking CDP `Runtime.consoleAPICalled` and
//! `Runtime.exceptionThrown` telemetry during QA runs, classifying uncaught page
//! exceptions, and enforcing console error gates.

use serde::{Deserialize, Serialize};
use tracing::debug;

/// Severity level emitted by Chrome DevTools `Runtime.consoleAPICalled`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ConsoleSeverity {
    Debug,
    Log,
    Info,
    Warning,
    Error,
    UncaughtException,
}

impl ConsoleSeverity {
    /// Parses a CDP `consoleAPICalled` `type` label into [`ConsoleSeverity`].
    #[must_use]
    pub fn from_cdp_type(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "error" | "assert" => Self::Error,
            "warning" | "warn" => Self::Warning,
            "info" => Self::Info,
            "debug" | "trace" => Self::Debug,
            _ => Self::Log,
        }
    }

    /// Returns `true` when this severity represents a runtime failure for QA checks.
    #[must_use]
    pub const fn is_failure(self) -> bool {
        matches!(self, Self::Error | Self::UncaughtException)
    }
}

/// Captured browser console entry or uncaught JS exception.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrowserConsoleEntry {
    pub severity: ConsoleSeverity,
    pub text: String,
    pub url: Option<String>,
    pub line_number: Option<u32>,
    pub timestamp_ms: u64,
}

/// Bounded ring collector analyzing browser console output for QA pass/fail gates.
#[derive(Debug, Clone)]
pub struct ConsoleLogCollector {
    max_entries: usize,
    entries: Vec<BrowserConsoleEntry>,
    error_count: usize,
    exception_count: usize,
}

impl Default for ConsoleLogCollector {
    fn default() -> Self {
        Self::new(500)
    }
}

impl ConsoleLogCollector {
    /// Creates a bounded collector keeping up to `max_entries` recent records.
    #[must_use]
    pub fn new(max_entries: usize) -> Self {
        Self {
            max_entries: max_entries.max(1),
            entries: Vec::new(),
            error_count: 0,
            exception_count: 0,
        }
    }

    /// Appends a captured console message or uncaught exception.
    pub fn record(&mut self, entry: BrowserConsoleEntry) {
        match entry.severity {
            ConsoleSeverity::Error => self.error_count = self.error_count.saturating_add(1),
            ConsoleSeverity::UncaughtException => {
                self.exception_count = self.exception_count.saturating_add(1);
            }
            _ => {}
        }
        if self.entries.len() >= self.max_entries {
            self.entries.remove(0);
        }
        debug!(
            target: "browser_subagent",
            severity = ?entry.severity,
            "captured browser console entry"
        );
        self.entries.push(entry);
    }

    /// Returns `true` if zero console errors and zero uncaught JS exceptions occurred.
    #[must_use]
    pub const fn is_clean(&self) -> bool {
        self.error_count == 0 && self.exception_count == 0
    }

    /// Returns all entries matching failure severity (`Error` or `UncaughtException`).
    #[must_use]
    pub fn failure_entries(&self) -> Vec<&BrowserConsoleEntry> {
        self.entries
            .iter()
            .filter(|e| e.severity.is_failure())
            .collect()
    }

    /// Total failure count across console errors and uncaught exceptions.
    #[must_use]
    pub const fn total_failures(&self) -> usize {
        self.error_count.saturating_add(self.exception_count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_console_errors_and_uncaught_exceptions() {
        let mut collector = ConsoleLogCollector::new(10);
        collector.record(BrowserConsoleEntry {
            severity: ConsoleSeverity::from_cdp_type("info"),
            text: "Hydrated app".to_owned(),
            url: Some("https://app.local".to_owned()),
            line_number: Some(12),
            timestamp_ms: 100,
        });
        assert!(collector.is_clean());

        collector.record(BrowserConsoleEntry {
            severity: ConsoleSeverity::UncaughtException,
            text: "TypeError: cannot read properties of undefined".to_owned(),
            url: Some("https://app.local/main.js".to_owned()),
            line_number: Some(44),
            timestamp_ms: 200,
        });
        assert!(!collector.is_clean());
        assert_eq!(collector.total_failures(), 1);
        assert_eq!(collector.failure_entries().len(), 1);
    }
}
