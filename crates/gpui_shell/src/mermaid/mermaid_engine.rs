//! Inline Mermaid flowchart and sequence diagram parser for GPU Artifact Viewer panes.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{GpuiShellError, Result};

/// Layout orientation parsed from Mermaid flowchart headers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FlowDirection {
    TopDown,
    LeftRight,
}

/// Directed node inside a parsed Mermaid flowchart.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MermaidNode {
    pub id: String,
    pub label: String,
}

/// Directed edge linking two flowchart nodes with an optional label.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MermaidEdge {
    pub from: String,
    pub to: String,
    pub label: Option<String>,
}

/// Individual interaction arrow parsed from a Mermaid sequence diagram.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SequenceStep {
    pub from: String,
    pub to: String,
    pub message: String,
    pub dashed: bool,
}

/// Parsed Mermaid diagram AST ready for layout and WGSL rendering.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MermaidDiagram {
    Flowchart {
        direction: FlowDirection,
        nodes: Vec<MermaidNode>,
        edges: Vec<MermaidEdge>,
    },
    Sequence {
        participants: Vec<String>,
        steps: Vec<SequenceStep>,
    },
}

/// Zero-dependency parser converting Mermaid flowchart and sequence syntax into typed ASTs.
#[derive(Debug, Default, Clone, Copy)]
pub struct MermaidEngine;

impl MermaidEngine {
    /// Creates a new [`MermaidEngine`].
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// Parses Mermaid diagram source into a [`MermaidDiagram`].
    pub fn parse(&self, source: &str) -> Result<MermaidDiagram> {
        let mut lines = source
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with("%%"));
        let header = lines.next().ok_or_else(|| {
            GpuiShellError::Protocol("mermaid diagram source is empty".to_owned())
        })?;

        if header.starts_with("graph ") || header.starts_with("flowchart ") {
            let dir_token = header.split_whitespace().nth(1).unwrap_or("TD");
            let direction = match dir_token {
                "LR" | "RL" => FlowDirection::LeftRight,
                _ => FlowDirection::TopDown,
            };
            let diagram = parse_flowchart(direction, lines)?;
            debug!(target: "gpui_shell", ?direction, "parsed mermaid flowchart");
            return Ok(diagram);
        }

        if header.starts_with("sequenceDiagram") {
            let diagram = parse_sequence(lines)?;
            debug!(target: "gpui_shell", "parsed mermaid sequence diagram");
            return Ok(diagram);
        }

        Err(GpuiShellError::Protocol(format!(
            "unsupported mermaid diagram header: '{header}'"
        )))
    }
}

fn parse_flowchart<'a>(
    direction: FlowDirection,
    lines: impl Iterator<Item = &'a str>,
) -> Result<MermaidDiagram> {
    let mut nodes: BTreeMap<String, MermaidNode> = BTreeMap::new();
    let mut edges = Vec::new();

    for line in lines {
        let cleaned = line.trim_end_matches(';').trim();
        let Some((lhs, rhs_full)) = cleaned.split_once("-->") else {
            continue;
        };
        let (edge_label, rhs) = if let Some(after_pipe) = rhs_full.trim().strip_prefix('|') {
            if let Some((lbl, rest)) = after_pipe.split_once('|') {
                (Some(lbl.trim().to_owned()), rest.trim())
            } else {
                (None, rhs_full.trim())
            }
        } else {
            (None, rhs_full.trim())
        };

        let src = parse_node_token(lhs.trim())?;
        let dst = parse_node_token(rhs)?;
        let src_id = src.id.clone();
        let dst_id = dst.id.clone();

        nodes.entry(src_id.clone()).or_insert(src);
        nodes.entry(dst_id.clone()).or_insert(dst);
        edges.push(MermaidEdge {
            from: src_id,
            to: dst_id,
            label: edge_label,
        });
    }

    Ok(MermaidDiagram::Flowchart {
        direction,
        nodes: nodes.into_values().collect(),
        edges,
    })
}

fn parse_node_token(token: &str) -> Result<MermaidNode> {
    if token.is_empty() {
        return Err(GpuiShellError::Protocol(
            "empty mermaid flowchart node token".to_owned(),
        ));
    }
    for (open, close) in [('[', ']'), ('(', ')'), ('{', '}')] {
        if let Some(pos) = token.find(open) {
            let id = token[..pos].trim();
            let rest = &token[pos + 1..];
            let label = rest.trim_end_matches(close).trim();
            if !id.is_empty() {
                return Ok(MermaidNode {
                    id: id.to_owned(),
                    label: if label.is_empty() {
                        id.to_owned()
                    } else {
                        label.to_owned()
                    },
                });
            }
        }
    }
    Ok(MermaidNode {
        id: token.to_owned(),
        label: token.to_owned(),
    })
}

fn parse_sequence<'a>(lines: impl Iterator<Item = &'a str>) -> Result<MermaidDiagram> {
    let mut participants: Vec<String> = Vec::new();
    let mut steps = Vec::new();

    for line in lines {
        if let Some(rest) = line.strip_prefix("participant ") {
            let name = rest.trim();
            if !name.is_empty() && !participants.iter().any(|p| p == name) {
                participants.push(name.to_owned());
            }
            continue;
        }
        let parsed = if let Some((lhs, rhs)) = line.split_once("-->>") {
            Some((lhs, rhs, true))
        } else if let Some((lhs, rhs)) = line.split_once("->>") {
            Some((lhs, rhs, false))
        } else {
            None
        };
        if let Some((lhs, rhs, dashed)) = parsed {
            let (to, msg) = rhs.split_once(':').ok_or_else(|| {
                GpuiShellError::Protocol(format!("sequence step missing ':' label: '{line}'"))
            })?;
            let from_name = lhs.trim().to_owned();
            let to_name = to.trim().to_owned();
            if !participants.iter().any(|p| p == &from_name) {
                participants.push(from_name.clone());
            }
            if !participants.iter().any(|p| p == &to_name) {
                participants.push(to_name.clone());
            }
            steps.push(SequenceStep {
                from: from_name,
                to: to_name,
                message: msg.trim().to_owned(),
                dashed,
            });
        }
    }

    Ok(MermaidDiagram::Sequence {
        participants,
        steps,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_flowchart_and_sequence_diagrams() -> Result<()> {
        let flow = "flowchart LR\n  A[Planner] -->|DAG| B(Scheduler);\n  B --> C{Done}\n";
        let diagram = MermaidEngine::new().parse(flow)?;
        if let MermaidDiagram::Flowchart {
            direction,
            nodes,
            edges,
        } = diagram
        {
            assert_eq!(direction, FlowDirection::LeftRight);
            assert_eq!(nodes.len(), 3);
            assert_eq!(edges.len(), 2);
            assert_eq!(edges[0].label.as_deref(), Some("DAG"));
        } else {
            return Err(GpuiShellError::InvalidState("expected flowchart".to_owned()));
        }

        let seq = "sequenceDiagram\n  User->>Agent: build\n  Agent-->>User: ok\n";
        let parsed_seq = MermaidEngine::new().parse(seq)?;
        if let MermaidDiagram::Sequence {
            participants,
            steps,
        } = parsed_seq
        {
            assert_eq!(participants, vec!["User", "Agent"]);
            assert_eq!(steps.len(), 2);
            assert!(steps[1].dashed);
        } else {
            return Err(GpuiShellError::InvalidState("expected sequence".to_owned()));
        }
        Ok(())
    }
}
