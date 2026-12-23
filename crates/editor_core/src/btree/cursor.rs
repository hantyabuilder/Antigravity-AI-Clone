//! Module `editor_core::btree::cursor`.
//!
//! Domain responsibility: stack-based cursor over persistent [`BTreeNode`]
//! trees providing O(log N) summary-predicate seeking and O(1) amortized
//! forward/backward traversal across leaves.

use crate::btree::node::{BTreeNode, NodeSummary, TreeItem};
use std::sync::Arc;

#[derive(Debug, Clone)]
struct CursorFrame<T: TreeItem> {
    node: Arc<BTreeNode<T>>,
    index: usize,
    /// Aggregate summary immediately preceding `index` inside the tree.
    start: T::Summary,
}

/// Navigates a persistent [`BTreeNode`] tree using an explicit frame stack.
#[derive(Debug, Clone)]
pub struct BTreeCursor<T: TreeItem> {
    root: Arc<BTreeNode<T>>,
    stack: Vec<CursorFrame<T>>,
    position: T::Summary,
    at_end: bool,
}

impl<T: TreeItem> BTreeCursor<T> {
    /// Creates a cursor positioned at the first leaf item (or `at_end` if empty).
    #[must_use]
    pub fn new(root: Arc<BTreeNode<T>>) -> Self {
        let mut cursor = Self {
            root,
            stack: Vec::new(),
            position: T::Summary::default(),
            at_end: false,
        };
        cursor.reset();
        cursor
    }

    /// Resets the cursor back to the beginning of the tree.
    pub fn reset(&mut self) {
        self.stack.clear();
        self.position = T::Summary::default();
        if self.root.is_empty() {
            self.at_end = true;
            return;
        }
        self.at_end = false;
        self.descend_left(Arc::clone(&self.root), T::Summary::default());
    }

    /// Returns the currently focused leaf item, or `None` if at end.
    #[must_use]
    pub fn item(&self) -> Option<&T> {
        if self.at_end {
            return None;
        }
        let frame = self.stack.last()?;
        match frame.node.as_ref() {
            BTreeNode::Leaf { items, .. } => items.get(frame.index),
            BTreeNode::Internal { .. } => None,
        }
    }

    /// Aggregate summary strictly preceding the currently focused item.
    #[must_use]
    pub fn start_summary(&self) -> &T::Summary {
        &self.position
    }

    /// Advances the cursor forward by one leaf item.
    pub fn next(&mut self) {
        if self.at_end {
            return;
        }
        let mut descend_target: Option<(Arc<BTreeNode<T>>, T::Summary)> = None;
        while let Some(frame) = self.stack.last_mut() {
            match frame.node.as_ref() {
                BTreeNode::Leaf {
                    items,
                    item_summaries,
                    ..
                } => {
                    if let Some(item_sum) = item_summaries.get(frame.index) {
                        frame.start = frame.start.combine(item_sum);
                        self.position = frame.start.clone();
                    }
                    frame.index += 1;
                    if frame.index < items.len() {
                        return;
                    }
                }
                BTreeNode::Internal {
                    children,
                    child_summaries,
                    ..
                } => {
                    if let Some(child_sum) = child_summaries.get(frame.index) {
                        frame.start = frame.start.combine(child_sum);
                    }
                    frame.index += 1;
                    if frame.index < children.len() {
                        descend_target =
                            Some((Arc::clone(&children[frame.index]), frame.start.clone()));
                        break;
                    }
                }
            }
            self.stack.pop();
        }
        if let Some((next_child, next_start)) = descend_target {
            self.descend_left(next_child, next_start);
            return;
        }
        self.position = self.root.summary().clone();
        self.at_end = true;
    }

    /// Seeks from the root to the first item where `predicate(prefix_including_item)` is true.
    pub fn seek<F>(&mut self, predicate: F)
    where
        F: Fn(&T::Summary) -> bool,
    {
        self.stack.clear();
        self.position = T::Summary::default();
        if self.root.is_empty() {
            self.at_end = true;
            return;
        }
        self.at_end = false;
        let mut node = Arc::clone(&self.root);
        let mut running = T::Summary::default();

        loop {
            match node.as_ref() {
                BTreeNode::Leaf {
                    items,
                    item_summaries,
                    ..
                } => {
                    for (idx, sum) in item_summaries.iter().enumerate() {
                        let candidate = running.combine(sum);
                        if predicate(&candidate) {
                            self.stack.push(CursorFrame {
                                node,
                                index: idx,
                                start: running.clone(),
                            });
                            self.position = running;
                            return;
                        }
                        running = candidate;
                    }
                    let _ = items.len();
                    self.position = running;
                    self.at_end = true;
                    return;
                }
                BTreeNode::Internal {
                    children,
                    child_summaries,
                    ..
                } => {
                    let mut descended = false;
                    let mut next_node = None;
                    for (idx, sum) in child_summaries.iter().enumerate() {
                        let candidate = running.combine(sum);
                        if predicate(&candidate) {
                            self.stack.push(CursorFrame {
                                node: Arc::clone(&node),
                                index: idx,
                                start: running.clone(),
                            });
                            next_node = Some(Arc::clone(&children[idx]));
                            descended = true;
                            break;
                        }
                        running = candidate;
                    }
                    if descended {
                        if let Some(child) = next_node {
                            node = child;
                            continue;
                        }
                    }
                    self.position = running;
                    self.at_end = true;
                    return;
                }
            }
        }
    }

    fn descend_left(&mut self, mut node: Arc<BTreeNode<T>>, start: T::Summary) {
        loop {
            let is_internal = matches!(node.as_ref(), BTreeNode::Internal { .. });
            if is_internal {
                let first_child = match node.as_ref() {
                    BTreeNode::Internal { children, .. } => children.first().map(Arc::clone),
                    BTreeNode::Leaf { .. } => None,
                };
                self.stack.push(CursorFrame {
                    node,
                    index: 0,
                    start: start.clone(),
                });
                match first_child {
                    Some(child) => node = child,
                    None => {
                        self.at_end = true;
                        return;
                    }
                }
            } else {
                self.stack.push(CursorFrame {
                    node,
                    index: 0,
                    start: start.clone(),
                });
                self.position = start;
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
    struct OffsetSum(usize);

    impl NodeSummary for OffsetSum {
        fn combine(&self, other: &Self) -> Self {
            Self(self.0 + other.0)
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    struct Weight(usize);

    impl TreeItem for Weight {
        type Summary = OffsetSum;
        fn item_summary(&self) -> Self::Summary {
            OffsetSum(self.0)
        }
    }

    #[test]
    fn iterates_and_seeks_across_split_internal_nodes() {
        let mut root = Arc::new(BTreeNode::leaf(Vec::<Weight>::new()));
        for i in 1..=35 {
            let (l, r) = BTreeNode::push_item(&root, Weight(i));
            root = match r {
                Some(right) => Arc::new(BTreeNode::internal(vec![l, right])),
                None => l,
            };
        }

        let mut cursor = BTreeCursor::new(Arc::clone(&root));
        let mut collected = Vec::new();
        while let Some(w) = cursor.item() {
            collected.push(w.0);
            cursor.next();
        }
        assert_eq!(collected.len(), 35);
        assert_eq!(collected[0], 1);
        assert_eq!(collected[34], 35);

        cursor.seek(|s| s.0 >= 15);
        // 1+2+3+4+5 = 15 -> item is Weight(5), start_summary is 10.
        assert_eq!(cursor.item(), Some(&Weight(5)));
        assert_eq!(cursor.start_summary().0, 10);
    }
}
