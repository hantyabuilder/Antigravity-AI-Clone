//! DOM Accessibility Tree snapshot compaction for token-budgeted browser sub-agent reasoning.

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{BrowserSubagentError, Result};

/// Subset of ARIA/CDP accessibility roles prioritized during tree compaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AxRole {
    Document,
    Button,
    Link,
    TextBox,
    CheckBox,
    ComboBox,
    Heading,
    List,
    ListItem,
    Image,
    StaticText,
    Generic,
}

impl AxRole {
    /// Returns `true` when the browser sub-agent can directly click, toggle, or type into this role.
    #[must_use]
    pub fn is_interactive(self) -> bool {
        matches!(
            self,
            Self::Button | Self::Link | Self::TextBox | Self::CheckBox | Self::ComboBox
        )
    }

    /// Lowercase ARIA role label used in prompt outlines.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Document => "document",
            Self::Button => "button",
            Self::Link => "link",
            Self::TextBox => "textbox",
            Self::CheckBox => "checkbox",
            Self::ComboBox => "combobox",
            Self::Heading => "heading",
            Self::List => "list",
            Self::ListItem => "listitem",
            Self::Image => "image",
            Self::StaticText => "text",
            Self::Generic => "generic",
        }
    }
}

/// Raw accessibility node received from CDP `Accessibility.getFullAXTree`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RawAxNode {
    pub backend_node_id: u64,
    pub role: AxRole,
    pub name: String,
    pub value: Option<String>,
    pub ignored: bool,
    pub disabled: bool,
    pub children: Vec<RawAxNode>,
}

/// Compaction budgets protecting agent context windows on complex web pages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AxTreeConfig {
    pub max_nodes: usize,
    pub max_depth: usize,
    pub max_name_chars: usize,
    pub include_static_text: bool,
}

impl Default for AxTreeConfig {
    fn default() -> Self {
        Self {
            max_nodes: 400,
            max_depth: 10,
            max_name_chars: 96,
            include_static_text: true,
        }
    }
}

/// Retained node inside a compacted [`AxSnapshot`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompactAxNode {
    /// Short deterministic element tag (e.g. `@e1`, `@e2`) assigned to interactive elements.
    pub ref_id: Option<String>,
    pub backend_node_id: u64,
    pub role: AxRole,
    pub name: String,
    pub value: Option<String>,
    pub disabled: bool,
    pub depth: usize,
}

/// Compacted Accessibility Tree snapshot with interactive element lookup.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AxSnapshot {
    pub nodes: Vec<CompactAxNode>,
    pub interactive_count: usize,
    pub truncated: bool,
}

impl AxSnapshot {
    /// Resolves a short prompt reference (e.g. `@e3`) back to its CDP `backend_node_id`.
    #[must_use]
    pub fn resolve_ref(&self, ref_id: &str) -> Option<u64> {
        self.nodes
            .iter()
            .find(|n| n.ref_id.as_deref() == Some(ref_id))
            .map(|n| n.backend_node_id)
    }

    /// Formats the compacted snapshot as a concise indented outline for agent prompts.
    #[must_use]
    pub fn render_outline(&self) -> String {
        let mut out = String::new();
        for node in &self.nodes {
            for _ in 0..node.depth {
                out.push_str("  ");
            }
            if let Some(ref_tag) = &node.ref_id {
                out.push('[');
                out.push_str(ref_tag);
                out.push_str("] ");
            }
            out.push_str(node.role.as_str());
            if !node.name.is_empty() {
                out.push_str(" \"");
                out.push_str(&node.name);
                out.push('"');
            }
            if let Some(val) = &node.value {
                if !val.is_empty() {
                    out.push_str(" value=\"");
                    out.push_str(val);
                    out.push('"');
                }
            }
            if node.disabled {
                out.push_str(" [disabled]");
            }
            out.push('\n');
        }
        if self.truncated {
            out.push_str("... [truncated]\n");
        }
        out
    }
}

/// Compacts raw CDP accessibility trees into deterministic, ref-tagged outlines.
#[derive(Debug, Clone)]
pub struct AxTreeEngine {
    config: AxTreeConfig,
}

impl AxTreeEngine {
    /// Validates budgets and constructs a new [`AxTreeEngine`].
    pub fn new(config: AxTreeConfig) -> Result<Self> {
        if config.max_nodes == 0 || config.max_name_chars == 0 {
            return Err(BrowserSubagentError::InvalidState(
                "ax_tree max_nodes and max_name_chars must be greater than zero".to_owned(),
            ));
        }
        Ok(Self { config })
    }

    /// Prunes ignored/wrapper nodes, assigns `@eN` tags to interactive nodes, and enforces budgets.
    #[must_use]
    pub fn compact(&self, root: &RawAxNode) -> AxSnapshot {
        let mut nodes = Vec::new();
        let mut next_ref: u64 = 1;
        let mut truncated = false;

        self.visit(root, 0, &mut nodes, &mut next_ref, &mut truncated);
        let interactive_count = usize::try_from(next_ref.saturating_sub(1)).unwrap_or(usize::MAX);

        debug!(
            target: "browser_subagent",
            retained_nodes = nodes.len(),
            interactive_count,
            truncated,
            "compacted accessibility tree"
        );
        AxSnapshot {
            nodes,
            interactive_count,
            truncated,
        }
    }

    fn visit(
        &self,
        node: &RawAxNode,
        depth: usize,
        out: &mut Vec<CompactAxNode>,
        next_ref: &mut u64,
        truncated: &mut bool,
    ) {
        if out.len() >= self.config.max_nodes {
            *truncated = true;
            return;
        }
        if depth > self.config.max_depth {
            *truncated = true;
            return;
        }

        let name = truncate_chars(node.name.trim(), self.config.max_name_chars);
        let value = node
            .value
            .as_deref()
            .map(|v| truncate_chars(v.trim(), self.config.max_name_chars));

        let skip_self = node.ignored
            || (node.role == AxRole::Generic && name.is_empty())
            || (node.role == AxRole::StaticText && (!self.config.include_static_text || name.is_empty()));

        let next_depth = if skip_self {
            depth
        } else {
            let ref_id = if node.role.is_interactive() && !node.disabled {
                let tag = format!("@e{next_ref}");
                *next_ref = next_ref.saturating_add(1);
                Some(tag)
            } else {
                None
            };
            out.push(CompactAxNode {
                ref_id,
                backend_node_id: node.backend_node_id,
                role: node.role,
                name,
                value,
                disabled: node.disabled,
                depth,
            });
            depth.saturating_add(1)
        };

        for child in &node.children {
            self.visit(child, next_depth, out, next_ref, truncated);
            if *truncated && out.len() >= self.config.max_nodes {
                return;
            }
        }
    }
}

fn truncate_chars(input: &str, max_chars: usize) -> String {
    let mut iter = input.chars();
    let collected: String = iter.by_ref().take(max_chars).collect();
    if iter.next().is_some() {
        format!("{collected}...")
    } else {
        collected
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prunes_wrappers_tags_interactive_nodes_and_renders_outline() -> Result<()> {
        let tree = RawAxNode {
            backend_node_id: 1,
            role: AxRole::Document,
            name: "Login".to_owned(),
            value: None,
            ignored: false,
            disabled: false,
            children: vec![RawAxNode {
                backend_node_id: 2,
                role: AxRole::Generic,
                name: String::new(),
                value: None,
                ignored: false,
                disabled: false,
                children: vec![
                    RawAxNode {
                        backend_node_id: 10,
                        role: AxRole::TextBox,
                        name: "Email".to_owned(),
                        value: Some("dev@example.com".to_owned()),
                        ignored: false,
                        disabled: false,
                        children: Vec::new(),
                    },
                    RawAxNode {
                        backend_node_id: 11,
                        role: AxRole::Button,
                        name: "Sign in".to_owned(),
                        value: None,
                        ignored: false,
                        disabled: false,
                        children: Vec::new(),
                    },
                    RawAxNode {
                        backend_node_id: 12,
                        role: AxRole::Button,
                        name: "Disabled".to_owned(),
                        value: None,
                        ignored: false,
                        disabled: true,
                        children: Vec::new(),
                    },
                ],
            }],
        };

        let engine = AxTreeEngine::new(AxTreeConfig::default())?;
        let snap = engine.compact(&tree);
        assert_eq!(snap.interactive_count, 2);
        assert_eq!(snap.resolve_ref("@e1"), Some(10));
        assert_eq!(snap.resolve_ref("@e2"), Some(11));
        assert_eq!(snap.resolve_ref("@e3"), None);
        let outline = snap.render_outline();
        assert!(outline.contains("[@e1] textbox \"Email\" value=\"dev@example.com\""));
        assert!(outline.contains("[@e2] button \"Sign in\""));
        assert!(outline.contains("button \"Disabled\" [disabled]"));
        Ok(())
    }
}
