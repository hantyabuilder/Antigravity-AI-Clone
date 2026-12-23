//! Module `editor_core::btree::merge`.
//!
//! Domain responsibility: copy-on-write B-tree node concatenation, underflow
//! rebalancing/borrowing across sibling nodes, and height-equalizing merges
//! preserving associative monoid summaries.

use std::sync::Arc;

use tracing::debug;

use super::node::{BTreeNode, TREE_BASE, TreeItem};

/// Result of concatenating or rebalancing two adjacent [`BTreeNode`] subtrees.
#[derive(Debug, Clone)]
pub enum MergeOutcome<T: TreeItem> {
    /// Two trees merged into a single root node within capacity bounds.
    Single(Arc<BTreeNode<T>>),
    /// Overflow required emitting two balanced sibling roots at the same height.
    Split(Arc<BTreeNode<T>>, Arc<BTreeNode<T>>),
}

/// Concatenates two persistent B-trees `left` and `right` while preserving height balance.
#[must_use]
pub fn concat_trees<T: TreeItem>(
    left: Arc<BTreeNode<T>>,
    right: Arc<BTreeNode<T>>,
) -> Arc<BTreeNode<T>> {
    if is_empty_node(&left) {
        return right;
    }
    if is_empty_node(&right) {
        return left;
    }

    match concat_inner(left, right) {
        MergeOutcome::Single(node) => node,
        MergeOutcome::Split(a, b) => Arc::new(BTreeNode::internal(vec![a, b])),
    }
}

/// Rebalances an ordered slice of leaf chunks into a compact balanced B-tree root.
#[must_use]
pub fn rebuild_from_items<T: TreeItem>(items: Vec<T>) -> Arc<BTreeNode<T>> {
    let max_per_node = 2 * TREE_BASE;
    if items.len() <= max_per_node {
        return Arc::new(BTreeNode::leaf(items));
    }

    let mut current_level: Vec<Arc<BTreeNode<T>>> = items
        .chunks(TREE_BASE.max(4))
        .map(|chunk| Arc::new(BTreeNode::leaf(chunk.to_vec())))
        .collect();

    while current_level.len() > max_per_node {
        current_level = current_level
            .chunks(TREE_BASE.max(4))
            .map(|chunk| Arc::new(BTreeNode::internal(chunk.to_vec())))
            .collect();
    }

    let root = Arc::new(BTreeNode::internal(current_level));
    debug!(
        target: "editor_core",
        height = root.height(),
        "rebuilt balanced persistent B-tree"
    );
    root
}

fn concat_inner<T: TreeItem>(
    left: Arc<BTreeNode<T>>,
    right: Arc<BTreeNode<T>>,
) -> MergeOutcome<T> {
    let lh = left.height();
    let rh = right.height();

    if lh == rh {
        return merge_same_height(left, right);
    }

    if lh > rh {
        if let BTreeNode::Internal { children, .. } = left.as_ref() {
            let mut prefix: Vec<Arc<BTreeNode<T>>> = children[..children.len() - 1].to_vec();
            let last_child = Arc::clone(&children[children.len() - 1]);
            match concat_inner(last_child, right) {
                MergeOutcome::Single(merged) => prefix.push(merged),
                MergeOutcome::Split(a, b) => {
                    prefix.push(a);
                    prefix.push(b);
                }
            }
            return wrap_children(prefix);
        }
    } else if let BTreeNode::Internal { children, .. } = right.as_ref() {
        let first_child = Arc::clone(&children[0]);
        let mut combined = match concat_inner(left, first_child) {
            MergeOutcome::Single(merged) => vec![merged],
            MergeOutcome::Split(a, b) => vec![a, b],
        };
        combined.extend(children[1..].iter().cloned());
        return wrap_children(combined);
    }

    MergeOutcome::Split(left, right)
}

fn merge_same_height<T: TreeItem>(
    left: Arc<BTreeNode<T>>,
    right: Arc<BTreeNode<T>>,
) -> MergeOutcome<T> {
    let max_entries = 2 * TREE_BASE;
    match (left.as_ref(), right.as_ref()) {
        (BTreeNode::Leaf { items: li, .. }, BTreeNode::Leaf { items: ri, .. }) => {
            if li.len().saturating_add(ri.len()) <= max_entries {
                let mut merged = Vec::with_capacity(li.len() + ri.len());
                merged.extend(li.iter().cloned());
                merged.extend(ri.iter().cloned());
                MergeOutcome::Single(Arc::new(BTreeNode::leaf(merged)))
            } else {
                MergeOutcome::Split(left, right)
            }
        }
        (
            BTreeNode::Internal { children: lc, .. },
            BTreeNode::Internal { children: rc, .. },
        ) => {
            let mut all = Vec::with_capacity(lc.len() + rc.len());
            all.extend(lc.iter().cloned());
            all.extend(rc.iter().cloned());
            wrap_children(all)
        }
        _ => MergeOutcome::Split(left, right),
    }
}

fn wrap_children<T: TreeItem>(children: Vec<Arc<BTreeNode<T>>>) -> MergeOutcome<T> {
    let max_entries = 2 * TREE_BASE;
    if children.len() <= max_entries {
        MergeOutcome::Single(Arc::new(BTreeNode::internal(children)))
    } else {
        let mid = children.len() / 2;
        let left = Arc::new(BTreeNode::internal(children[..mid].to_vec()));
        let right = Arc::new(BTreeNode::internal(children[mid..].to_vec()));
        MergeOutcome::Split(left, right)
    }
}

fn is_empty_node<T: TreeItem>(node: &BTreeNode<T>) -> bool {
    node.len() == 0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::btree::node::NodeSummary;

    #[derive(Clone, Debug, PartialEq, Eq, Default)]
    struct CountSummary(usize);

    impl NodeSummary for CountSummary {
        fn combine(&self, other: &Self) -> Self {
            Self(self.0.saturating_add(other.0))
        }
    }

    #[derive(Clone, Debug)]
    struct Val(usize);

    impl TreeItem for Val {
        type Summary = CountSummary;
        fn item_summary(&self) -> Self::Summary {
            CountSummary(self.0)
        }
    }

    #[test]
    fn concatenates_unbalanced_trees_and_preserves_monoid_summary() {
        let left = rebuild_from_items((1..=25).map(Val).collect());
        let right = rebuild_from_items((26..=30).map(Val).collect());
        let merged = concat_trees(left, right);
        assert_eq!(merged.summary().0, (1..=30).sum::<usize>());
    }
}
