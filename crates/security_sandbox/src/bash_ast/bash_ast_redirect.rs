//! Module `security_sandbox::bash_ast::bash_ast_redirect`.
//!
//! Domain responsibility: static safety inspection of parsed shell I/O redirections,
//! blocking destructive device/system writes (`/dev/sd*`, `/etc/*`, `/proc/*`) and
//! verifying workspace containment for file redirection targets.

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::bash_ast::bash_ast_types::{RedirectOp, ShellRedirection};

/// Risk classification emitted when inspecting a single [`ShellRedirection`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RedirectVerdict {
    Allow,
    AllowDiscardSink,
    Deny { reason: String },
}

const SENSITIVE_WRITE_PREFIXES: &[&str] = &[
    "/etc/",
    "/boot/",
    "/sbin/",
    "/usr/bin/",
    "/usr/sbin/",
    "/proc/",
    "/sys/",
    "/dev/sd",
    "/dev/nvme",
    "/dev/disk",
];

/// Evaluates whether a shell redirection is safe to execute inside the workspace sandbox.
#[must_use]
pub fn evaluate_redirection(redir: &ShellRedirection) -> RedirectVerdict {
    let target = redir.target.trim();
    if target.is_empty() {
        return RedirectVerdict::Deny {
            reason: "empty redirection target".to_owned(),
        };
    }

    if target == "/dev/null" {
        return RedirectVerdict::AllowDiscardSink;
    }

    if !redir.op.is_write_target() {
        if target.starts_with("/etc/shadow") || target.starts_with("/etc/sudoers") {
            return RedirectVerdict::Deny {
                reason: format!("reading protected credential file '{target}' is forbidden"),
            };
        }
        return RedirectVerdict::Allow;
    }

    if redir.targets_system_device && target != "/dev/stdout" && target != "/dev/stderr" {
        return RedirectVerdict::Deny {
            reason: format!("write redirection to system device '{target}' is blocked"),
        };
    }

    for prefix in SENSITIVE_WRITE_PREFIXES {
        if target.starts_with(prefix) {
            return RedirectVerdict::Deny {
                reason: format!("write redirection into protected path '{target}' is blocked"),
            };
        }
    }

    if target.contains("../") || target.starts_with("..") {
        return RedirectVerdict::Deny {
            reason: format!("write redirection '{target}' escapes workspace via parent traversal"),
        };
    }

    RedirectVerdict::Allow
}

/// Evaluates all redirections in a command slice, returning the first denial reason if any.
#[must_use]
pub fn inspect_redirections(redirections: &[ShellRedirection]) -> Option<String> {
    for redir in redirections {
        if let RedirectVerdict::Deny { reason } = evaluate_redirection(redir) {
            debug!(
                target: "security_sandbox",
                target_path = %redir.target,
                op = ?redir.op,
                "blocked unsafe shell redirection"
            );
            return Some(reason);
        }
    }
    None
}

/// Returns `true` when `op` truncates an existing file rather than appending or reading.
#[must_use]
pub const fn is_truncating_redirect(op: RedirectOp) -> bool {
    matches!(
        op,
        RedirectOp::StdoutTruncate | RedirectOp::StderrTruncate | RedirectOp::CombinedStdoutStderr
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn permits_dev_null_and_blocks_system_write_redirections() {
        let null_sink = ShellRedirection {
            fd: Some(2),
            op: RedirectOp::StderrTruncate,
            target: "/dev/null".to_owned(),
            targets_system_device: true,
        };
        assert_eq!(
            evaluate_redirection(&null_sink),
            RedirectVerdict::AllowDiscardSink
        );

        let etc_write = ShellRedirection {
            fd: Some(1),
            op: RedirectOp::StdoutAppend,
            target: "/etc/passwd".to_owned(),
            targets_system_device: false,
        };
        assert!(matches!(
            evaluate_redirection(&etc_write),
            RedirectVerdict::Deny { .. }
        ));
        assert!(inspect_redirections(&[null_sink, etc_write]).is_some());
    }
}
