//! Module `gpui_shell::elements::elements_engine`.
//!
//! Domain responsibility: retained UI element tree, ancestor clip propagation,
//! z-ordered pointer hit-testing, and hover transition diffing.

use crate::error::{GpuiShellError, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tracing::debug;

/// Axis-aligned rectangle used for layout bounds and clipping.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ElementRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl ElementRect {
    /// Returns true if point `(px, py)` lies inside `[x, x+width) x [y, y+height)`.
    #[must_use]
    pub fn contains(&self, px: f32, py: f32) -> bool {
        px >= self.x && px < self.x + self.width && py >= self.y && py < self.y + self.height
    }

    /// Computes intersection of two rectangles, or `None` if disjoint.
    #[must_use]
    pub fn intersect(&self, other: &Self) -> Option<Self> {
        let x0 = self.x.max(other.x);
        let y0 = self.y.max(other.y);
        let x1 = (self.x + self.width).min(other.x + other.width);
        let y1 = (self.y + self.height).min(other.y + other.height);
        if x1 <= x0 || y1 <= y0 {
            None
        } else {
            Some(Self {
                x: x0,
                y: y0,
                width: x1 - x0,
                height: y1 - y0,
            })
        }
    }
}

/// Semantic kind of a retained UI element node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ElementKind {
    Container,
    Text,
    Button,
    EditorSurface,
    ScrollView,
    Divider,
}

/// Node stored inside [`ElementsEngine`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ElementNode {
    pub id: u64,
    pub parent: Option<u64>,
    pub kind: ElementKind,
    pub label: String,
    pub bounds: ElementRect,
    pub z_index: i32,
    pub clips_children: bool,
    pub accepts_pointer: bool,
    pub visible: bool,
    pub children: Vec<u64>,
}

/// Result of computing hover changes across pointer movement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HoverDiff {
    pub entered: Vec<u64>,
    pub exited: Vec<u64>,
    pub active_target: Option<u64>,
}

/// Manages a retained tree of positioned elements and performs clipped hit-testing.
#[derive(Debug, Clone)]
pub struct ElementsEngine {
    nodes: BTreeMap<u64, ElementNode>,
    roots: Vec<u64>,
    hovered_chain: Vec<u64>,
    max_nodes: usize,
}

impl ElementsEngine {
    /// Creates an empty element tree with an explicit node cap.
    pub fn new(max_nodes: usize) -> Result<Self> {
        if max_nodes == 0 {
            return Err(GpuiShellError::InvalidState(
                "elements max_nodes must be greater than zero".to_owned(),
            ));
        }
        debug!(target: "gpui_shell", max_nodes, "initialized ElementsEngine");
        Ok(Self {
            nodes: BTreeMap::new(),
            roots: Vec::new(),
            hovered_chain: Vec::new(),
            max_nodes,
        })
    }

    /// Inserts an element node under an optional parent container.
    pub fn insert_node(&mut self, mut node: ElementNode) -> Result<()> {
        if self.nodes.len() >= self.max_nodes && !self.nodes.contains_key(&node.id) {
            return Err(GpuiShellError::InvalidState(format!(
                "element tree reached max_nodes ({})",
                self.max_nodes
            )));
        }
        if self.nodes.contains_key(&node.id) {
            return Err(GpuiShellError::InvalidState(format!(
                "duplicate element id {}",
                node.id
            )));
        }
        node.children.clear();
        if let Some(pid) = node.parent {
            let parent = self
                .nodes
                .get_mut(&pid)
                .ok_or_else(|| GpuiShellError::NotFound(format!("parent element {pid}")))?;
            parent.children.push(node.id);
        } else {
            self.roots.push(node.id);
        }
        self.nodes.insert(node.id, node);
        Ok(())
    }

    /// Clears the element tree before building the next frame.
    pub fn clear(&mut self) {
        self.nodes.clear();
        self.roots.clear();
    }

    /// Performs front-to-back hit-testing respecting visibility, z-index, and clip rects.
    #[must_use]
    pub fn hit_test(&self, px: f32, py: f32) -> Option<u64> {
        let chain = self.hit_chain(px, py);
        chain.last().copied()
    }

    /// Returns the ancestor-to-target chain of pointer-accepting elements under `(px, py)`.
    #[must_use]
    pub fn hit_chain(&self, px: f32, py: f32) -> Vec<u64> {
        let mut sorted_roots = self.roots.clone();
        sorted_roots.sort_by_key(|id| self.nodes.get(id).map_or(0, |n| n.z_index));
        for root_id in sorted_roots.into_iter().rev() {
            let mut chain = Vec::new();
            if self.hit_visit(root_id, px, py, None, &mut chain) {
                return chain;
            }
        }
        Vec::new()
    }

    /// Computes entered/exited hover transitions for a pointer position.
    pub fn update_hover(&mut self, px: f32, py: f32) -> HoverDiff {
        let next = self.hit_chain(px, py);
        let exited: Vec<u64> = self
            .hovered_chain
            .iter()
            .copied()
            .filter(|id| !next.contains(id))
            .collect();
        let entered: Vec<u64> = next
            .iter()
            .copied()
            .filter(|id| !self.hovered_chain.contains(id))
            .collect();
        let active_target = next.last().copied();
        self.hovered_chain = next;
        HoverDiff {
            entered,
            exited,
            active_target,
        }
    }

    /// Total number of nodes currently registered in the tree.
    #[must_use]
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    fn hit_visit(
        &self,
        id: u64,
        px: f32,
        py: f32,
        clip: Option<ElementRect>,
        chain: &mut Vec<u64>,
    ) -> bool {
        let Some(node) = self.nodes.get(&id) else {
            return false;
        };
        if !node.visible {
            return false;
        }
        let effective = match clip {
            Some(parent_clip) => match node.bounds.intersect(&parent_clip) {
                Some(rect) => rect,
                None => return false,
            },
            None => node.bounds,
        };
        let inside = effective.contains(px, py);
        if node.clips_children && !inside {
            return false;
        }

        let child_clip = if node.clips_children {
            Some(effective)
        } else {
            clip
        };

        let mut children = node.children.clone();
        children.sort_by_key(|cid| self.nodes.get(cid).map_or(0, |n| n.z_index));
        for cid in children.into_iter().rev() {
            let mut sub = Vec::new();
            if self.hit_visit(cid, px, py, child_clip, &mut sub) {
                if node.accepts_pointer {
                    chain.push(node.id);
                }
                chain.extend(sub);
                return true;
            }
        }

        if inside && node.accepts_pointer {
            chain.push(node.id);
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(id: u64, parent: Option<u64>, rect: ElementRect, z: i32, clip: bool) -> ElementNode {
        ElementNode {
            id,
            parent,
            kind: ElementKind::Container,
            label: format!("el-{id}"),
            bounds: rect,
            z_index: z,
            clips_children: clip,
            accepts_pointer: true,
            visible: true,
            children: Vec::new(),
        }
    }

    #[test]
    fn respects_z_order_and_clipping_during_hit_test() -> Result<()> {
        let mut tree = ElementsEngine::new(64)?;
        tree.insert_node(node(1, None, ElementRect { x: 0.0, y: 0.0, width: 100.0, height: 100.0 }, 0, true))?;
        tree.insert_node(node(2, Some(1), ElementRect { x: 80.0, y: 10.0, width: 60.0, height: 40.0 }, 1, false))?;
        tree.insert_node(node(3, Some(1), ElementRect { x: 10.0, y: 10.0, width: 50.0, height: 50.0 }, 5, false))?;

        // Outside parent clip box — child 2 must not be hit.
        assert_eq!(tree.hit_test(120.0, 20.0), None);
        // Inside child 3.
        assert_eq!(tree.hit_test(20.0, 20.0), Some(3));
        // Hover diff tracks enter/exit.
        let d1 = tree.update_hover(20.0, 20.0);
        assert_eq!(d1.entered, vec![1, 3]);
        let d2 = tree.update_hover(90.0, 20.0);
        assert_eq!(d2.exited, vec![3]);
        assert_eq!(d2.entered, vec![2]);
        Ok(())
    }
}
