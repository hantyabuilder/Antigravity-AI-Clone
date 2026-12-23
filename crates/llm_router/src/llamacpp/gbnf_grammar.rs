//! Module `llm_router::llamacpp::gbnf_grammar`.
//!
//! Domain responsibility: structured GBNF AST construction, rule reference
//! validation, escaping, and grammar rendering for constrained `llama.cpp` decoding.

use crate::error::{LlmRouterError, Result};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use tracing::debug;

/// Character range inside a GBNF character class `[a-z]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CharRange {
    pub start: char,
    pub end: char,
}

/// Recursive GBNF expression node.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GbnfTerm {
    Literal(String),
    CharClass {
        negated: bool,
        ranges: Vec<CharRange>,
        singles: Vec<char>,
    },
    RuleRef(String),
    Sequence(Vec<GbnfTerm>),
    Alternate(Vec<GbnfTerm>),
    Optional(Box<GbnfTerm>),
    ZeroOrMore(Box<GbnfTerm>),
    OneOrMore(Box<GbnfTerm>),
}

impl GbnfTerm {
    /// Collects all rule names referenced within this AST subtree.
    fn collect_refs(&self, out: &mut BTreeSet<String>) {
        match self {
            Self::Literal(_) | Self::CharClass { .. } => {}
            Self::RuleRef(name) => {
                out.insert(name.clone());
            }
            Self::Sequence(items) | Self::Alternate(items) => {
                for item in items {
                    item.collect_refs(out);
                }
            }
            Self::Optional(inner) | Self::ZeroOrMore(inner) | Self::OneOrMore(inner) => {
                inner.collect_refs(out);
            }
        }
    }

    /// Renders this term into valid GBNF syntax.
    #[must_use]
    pub fn render(&self) -> String {
        match self {
            Self::Literal(raw) => quote_gbnf_literal(raw),
            Self::CharClass {
                negated,
                ranges,
                singles,
            } => {
                let mut out = String::from("[");
                if *negated {
                    out.push('^');
                }
                for r in ranges {
                    push_escaped_class_char(&mut out, r.start);
                    out.push('-');
                    push_escaped_class_char(&mut out, r.end);
                }
                for &ch in singles {
                    push_escaped_class_char(&mut out, ch);
                }
                out.push(']');
                out
            }
            Self::RuleRef(name) => name.clone(),
            Self::Sequence(items) => items
                .iter()
                .map(Self::render)
                .collect::<Vec<_>>()
                .join(" "),
            Self::Alternate(items) => {
                let joined = items
                    .iter()
                    .map(Self::render)
                    .collect::<Vec<_>>()
                    .join(" | ");
                format!("({joined})")
            }
            Self::Optional(inner) => format!("({})?", inner.render()),
            Self::ZeroOrMore(inner) => format!("({})*", inner.render()),
            Self::OneOrMore(inner) => format!("({})+", inner.render()),
        }
    }
}

/// Validated GBNF document requiring a `root` entry production and closed references.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GbnfDocument {
    rules: BTreeMap<String, GbnfTerm>,
}

impl GbnfDocument {
    /// Creates an empty GBNF grammar document.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Inserts a named production rule, rejecting blank or duplicate identifiers.
    pub fn add_rule(&mut self, name: impl Into<String>, rhs: GbnfTerm) -> Result<()> {
        let name = name.into();
        if !is_valid_rule_name(&name) {
            return Err(LlmRouterError::InvalidGrammar(format!(
                "invalid GBNF rule identifier '{name}'"
            )));
        }
        if self.rules.contains_key(&name) {
            return Err(LlmRouterError::InvalidGrammar(format!(
                "duplicate GBNF rule '{name}'"
            )));
        }
        self.rules.insert(name, rhs);
        Ok(())
    }

    /// Validates that `root` exists and all `RuleRef` targets resolve cleanly.
    pub fn validate(&self) -> Result<()> {
        if !self.rules.contains_key("root") {
            return Err(LlmRouterError::InvalidGrammar(
                "GBNF grammar must define a 'root' rule".to_owned(),
            ));
        }

        let mut refs = BTreeSet::new();
        for rhs in self.rules.values() {
            rhs.collect_refs(&mut refs);
        }
        for referenced in refs {
            if !self.rules.contains_key(&referenced) {
                return Err(LlmRouterError::InvalidGrammar(format!(
                    "dangling GBNF rule reference '{referenced}'"
                )));
            }
        }
        Ok(())
    }

    /// Validates and renders the complete GBNF grammar text, placing `root` first.
    pub fn render(&self) -> Result<String> {
        self.validate()?;
        let mut out = String::new();
        if let Some(root_rhs) = self.rules.get("root") {
            let _ = writeln!(out, "root ::= {}", root_rhs.render());
        }
        for (name, rhs) in &self.rules {
            if name == "root" {
                continue;
            }
            let _ = writeln!(out, "{name} ::= {}", rhs.render());
        }
        debug!(target: "llm_router", rules = self.rules.len(), "rendered GbnfDocument");
        Ok(out)
    }

    /// Builds a validated yes/no decision grammar constraining output to `"yes" | "no"`.
    pub fn binary_choice(positive: &str, negative: &str) -> Result<Self> {
        let mut doc = Self::new();
        doc.add_rule(
            "root",
            GbnfTerm::Alternate(vec![
                GbnfTerm::Literal(positive.to_owned()),
                GbnfTerm::Literal(negative.to_owned()),
            ]),
        )?;
        Ok(doc)
    }
}

fn is_valid_rule_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

fn quote_gbnf_literal(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() + 2);
    out.push('"');
    for ch in raw.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn push_escaped_class_char(out: &mut String, ch: char) {
    match ch {
        '\\' | ']' | '-' | '^' => {
            out.push('\\');
            out.push(ch);
        }
        '\n' => out.push_str("\\n"),
        '\r' => out.push_str("\\r"),
        '\t' => out.push_str("\\t"),
        c => out.push(c),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_validates_and_renders_identifier_grammar() -> Result<()> {
        let mut doc = GbnfDocument::new();
        doc.add_rule(
            "ident",
            GbnfTerm::OneOrMore(Box::new(GbnfTerm::CharClass {
                negated: false,
                ranges: vec![CharRange { start: 'a', end: 'z' }],
                singles: vec!['_'],
            })),
        )?;
        doc.add_rule(
            "root",
            GbnfTerm::Sequence(vec![
                GbnfTerm::Literal("fn ".to_owned()),
                GbnfTerm::RuleRef("ident".to_owned()),
            ]),
        )?;

        let rendered = doc.render()?;
        assert!(rendered.starts_with("root ::= \"fn \" ident"));
        assert!(rendered.contains("ident ::= ([a-z_])+"));
        Ok(())
    }

    #[test]
    fn rejects_dangling_rule_ref_or_missing_root() -> Result<()> {
        let mut doc = GbnfDocument::new();
        doc.add_rule("root", GbnfTerm::RuleRef("undefined".to_owned()))?;
        assert!(doc.render().is_err());

        let mut no_root = GbnfDocument::new();
        no_root.add_rule("leaf", GbnfTerm::Literal("ok".to_owned()))?;
        assert!(no_root.render().is_err());
        Ok(())
    }
}
