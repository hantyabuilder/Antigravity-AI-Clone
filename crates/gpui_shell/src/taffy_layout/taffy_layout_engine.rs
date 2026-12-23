//! Flexbox and Grid layout solver powered by `taffy`.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use taffy::prelude::*;

use crate::error::{GpuiShellError, Result};

/// Computed absolute screen-space box attached to every laid-out UI element.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LayoutBounds {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// Wrapper managing a retained `TaffyTree` keyed by semantic string element IDs.
#[derive(Debug)]
pub struct TaffyLayoutEngine {
    tree: TaffyTree<()>,
    nodes_by_key: HashMap<String, NodeId>,
    keys_by_node: HashMap<NodeId, String>,
}

impl Default for TaffyLayoutEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl TaffyLayoutEngine {
    /// Creates an empty `taffy` layout tree.
    #[must_use]
    pub fn new() -> Self {
        Self {
            tree: TaffyTree::new(),
            nodes_by_key: HashMap::new(),
            keys_by_node: HashMap::new(),
        }
    }

    /// Clears all existing nodes to prepare a fresh layout frame.
    pub fn clear(&mut self) {
        self.tree.clear();
        self.nodes_by_key.clear();
        self.keys_by_node.clear();
    }

    /// Inserts a leaf element node with the supplied `taffy` [`Style`].
    pub fn insert_leaf(&mut self, key: impl Into<String>, style: Style) -> Result<NodeId> {
        let key_str = key.into();
        let node = self
            .tree
            .new_leaf(style)
            .map_err(|err| GpuiShellError::InvalidState(format!("taffy leaf error: {err}")))?;
        self.nodes_by_key.insert(key_str.clone(), node);
        self.keys_by_node.insert(node, key_str);
        Ok(node)
    }

    /// Inserts a container node owning ordered `children`.
    pub fn insert_container(
        &mut self,
        key: impl Into<String>,
        style: Style,
        children: &[NodeId],
    ) -> Result<NodeId> {
        let key_str = key.into();
        let node = self
            .tree
            .new_with_children(style, children)
            .map_err(|err| GpuiShellError::InvalidState(format!("taffy container error: {err}")))?;
        self.nodes_by_key.insert(key_str.clone(), node);
        self.keys_by_node.insert(node, key_str);
        Ok(node)
    }

    /// Solves layout constraints for `root` inside `(width, height)` and returns absolute bounds.
    pub fn compute_bounds(
        &mut self,
        root: NodeId,
        width: f32,
        height: f32,
    ) -> Result<HashMap<String, LayoutBounds>> {
        if width <= 0.0 || height <= 0.0 {
            return Err(GpuiShellError::InvalidState(
                "layout root dimensions must be strictly positive".to_owned(),
            ));
        }

        self.tree
            .compute_layout(
                root,
                Size {
                    width: AvailableSpace::Definite(width),
                    height: AvailableSpace::Definite(height),
                },
            )
            .map_err(|err| GpuiShellError::InvalidState(format!("taffy compute failed: {err}")))?;

        let mut results = HashMap::with_capacity(self.nodes_by_key.len());
        self.collect_absolute_bounds(root, 0.0, 0.0, &mut results)?;
        Ok(results)
    }

    fn collect_absolute_bounds(
        &self,
        node: NodeId,
        parent_x: f32,
        parent_y: f32,
        out: &mut HashMap<String, LayoutBounds>,
    ) -> Result<()> {
        let layout = self
            .tree
            .layout(node)
            .map_err(|err| GpuiShellError::InvalidState(format!("taffy layout read failed: {err}")))?;

        let abs_x = parent_x + layout.location.x;
        let abs_y = parent_y + layout.location.y;

        if let Some(key) = self.keys_by_node.get(&node) {
            out.insert(
                key.clone(),
                LayoutBounds {
                    x: abs_x,
                    y: abs_y,
                    width: layout.size.width,
                    height: layout.size.height,
                },
            );
        }

        let children = self
            .tree
            .children(node)
            .map_err(|err| GpuiShellError::InvalidState(format!("taffy children read failed: {err}")))?;
        for child in children {
            self.collect_absolute_bounds(child, abs_x, abs_y, out)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solves_sidebar_and_main_pane_flexbox_layout() -> Result<()> {
        let mut engine = TaffyLayoutEngine::new();
        let sidebar = engine.insert_leaf(
            "sidebar",
            Style {
                size: Size {
                    width: Dimension::length(260.0),
                    height: Dimension::percent(1.0),
                },
                ..Style::default()
            },
        )?;
        let editor = engine.insert_leaf(
            "editor",
            Style {
                flex_grow: 1.0,
                size: Size {
                    width: Dimension::auto(),
                    height: Dimension::percent(1.0),
                },
                ..Style::default()
            },
        )?;
        let root = engine.insert_container(
            "root",
            Style {
                display: Display::Flex,
                flex_direction: FlexDirection::Row,
                size: Size {
                    width: Dimension::length(1280.0),
                    height: Dimension::length(720.0),
                },
                ..Style::default()
            },
            &[sidebar, editor],
        )?;

        let bounds = engine.compute_bounds(root, 1280.0, 720.0)?;
        assert_eq!(bounds["sidebar"].width, 260.0);
        assert_eq!(bounds["editor"].x, 260.0);
        assert_eq!(bounds["editor"].width, 1020.0);
        Ok(())
    }
}
