//! Module `editor_core::syntax::theme_scope`.
//!
//! Domain responsibility: hierarchical TextMate/Tree-sitter syntax scope
//! resolution matching dotted capture paths (`keyword.control.rust`) against
//! theme style rules by specificity.

use crate::error::{EditorCoreError, Result};
use serde::{Deserialize, Serialize};
use tracing::debug;

/// Font styling attributes attached to a syntax theme rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ScopeStyle {
    pub foreground_rgb: Option<u32>,
    pub background_rgb: Option<u32>,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
}

/// Single theme rule mapping a dotted scope selector to a [`ScopeStyle`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeScopeRule {
    pub selector: String,
    pub style: ScopeStyle,
}

/// Compiled syntax scope resolver supporting hierarchical fallback.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ThemeScopeResolver {
    rules: Vec<ThemeScopeRule>,
    default_style: ScopeStyle,
}

impl ThemeScopeResolver {
    /// Creates a resolver with a fallback default style.
    #[must_use]
    pub fn new(default_style: ScopeStyle) -> Self {
        Self {
            rules: Vec::new(),
            default_style,
        }
    }

    /// Creates a resolver preloaded with standard IDE syntax rules.
    #[must_use]
    pub fn with_defaults() -> Self {
        let mut r = Self::new(ScopeStyle {
            foreground_rgb: Some(0xE2E8F0),
            ..ScopeStyle::default()
        });
        let _ = r.add_rule(
            "comment",
            ScopeStyle {
                foreground_rgb: Some(0x64748B),
                italic: true,
                ..ScopeStyle::default()
            },
        );
        let _ = r.add_rule(
            "string",
            ScopeStyle {
                foreground_rgb: Some(0x34D399),
                ..ScopeStyle::default()
            },
        );
        let _ = r.add_rule(
            "keyword",
            ScopeStyle {
                foreground_rgb: Some(0xF472B6),
                bold: true,
                ..ScopeStyle::default()
            },
        );
        let _ = r.add_rule(
            "keyword.control",
            ScopeStyle {
                foreground_rgb: Some(0xC084FC),
                bold: true,
                ..ScopeStyle::default()
            },
        );
        let _ = r.add_rule(
            "function",
            ScopeStyle {
                foreground_rgb: Some(0x38BDF8),
                ..ScopeStyle::default()
            },
        );
        let _ = r.add_rule(
            "type",
            ScopeStyle {
                foreground_rgb: Some(0xFBBF24),
                ..ScopeStyle::default()
            },
        );
        r
    }

    /// Validates and appends a theme scope rule.
    pub fn add_rule(&mut self, selector: &str, style: ScopeStyle) -> Result<()> {
        let trimmed = selector.trim();
        if trimmed.is_empty() || trimmed.split('.').any(str::is_empty) {
            return Err(EditorCoreError::InvalidState(format!(
                "invalid dotted syntax scope selector '{selector}'"
            )));
        }
        self.rules.push(ThemeScopeRule {
            selector: trimmed.to_owned(),
            style,
        });
        debug!(target: "editor_core", selector = trimmed, "registered ThemeScopeRule");
        Ok(())
    }

    /// Resolves the highest-specificity [`ScopeStyle`] matching `scope`
    /// (e.g., `"keyword.control.rust"` matches `"keyword.control"` over `"keyword"`).
    #[must_use]
    pub fn resolve(&self, scope: &str) -> ScopeStyle {
        let target_parts: Vec<&str> = scope.trim().split('.').collect();
        let mut best_score = 0usize;
        let mut matched_style: Option<&ScopeStyle> = None;

        for rule in &self.rules {
            if let Some(score) = match_specificity(&rule.selector, &target_parts) {
                if score >= best_score {
                    best_score = score;
                    matched_style = Some(&rule.style);
                }
            }
        }

        match matched_style {
            Some(found) => ScopeStyle {
                foreground_rgb: found.foreground_rgb.or(self.default_style.foreground_rgb),
                background_rgb: found.background_rgb.or(self.default_style.background_rgb),
                bold: found.bold,
                italic: found.italic,
                underline: found.underline,
            },
            None => self.default_style,
        }
    }

    /// Number of registered rules.
    #[must_use]
    pub fn rule_count(&self) -> usize {
        self.rules.len()
    }
}

fn match_specificity(selector: &str, target_parts: &[&str]) -> Option<usize> {
    let sel_parts: Vec<&str> = selector.split('.').collect();
    if sel_parts.len() > target_parts.len() {
        return None;
    }
    for (s, t) in sel_parts.iter().zip(target_parts.iter()) {
        if s != t {
            return None;
        }
    }
    // Exact segment prefix match — score by selector depth to rank more specific rules higher.
    Some(sel_parts.len() * 100)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_most_specific_scope_prefix() -> Result<()> {
        let mut resolver = ThemeScopeResolver::with_defaults();
        resolver.add_rule(
            "comment.doc",
            ScopeStyle {
                foreground_rgb: Some(0x94A3B8),
                italic: true,
                bold: true,
                ..ScopeStyle::default()
            },
        )?;

        let kw = resolver.resolve("keyword.control.rust");
        assert_eq!(kw.foreground_rgb, Some(0xC084FC));
        assert!(kw.bold);

        let doc = resolver.resolve("comment.doc.rust");
        assert_eq!(doc.foreground_rgb, Some(0x94A3B8));
        assert!(doc.bold && doc.italic);

        let unknown = resolver.resolve("punctuation.bracket");
        assert_eq!(unknown.foreground_rgb, Some(0xE2E8F0));
        Ok(())
    }
}
