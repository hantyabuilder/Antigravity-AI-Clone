//! Module `editor_core::btree::split`.
//!
//! Domain responsibility: copy-on-write B-tree node splitting policies,
//! arbitrary index splits, multi-way overflow splitting, and monotone
//! predicate tree partitioning preserving monoid summaries.

use std::sync::Arc;

use tracing::debug;

use crate::error::{EditorCoreError, Result};

use super::node::{BTreeNode, NodeSummary, TREE_BASE, TreeItem};

/// Determines pivot selection when splitting an overflowing node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SplitBias {
    /// Splits evenly (`len / 2`).
    #[default]
    Balanced,
    /// Retains ~2/3 of entries in the left node (ideal for append-heavy workloads).
    LeftHeavy,
    /// Retains ~1/3 of entries in the left node (ideal for prepend-heavy workloads).
    RightHeavy,
}

/// Configurable occupancy bounds governing B-tree split operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SplitPolicy {
    pub min_entries: usize,
    pub max_entries: usize,
    pub bias: SplitBias,
}

impl Default for SplitPolicy {
    fn default() -> Self {
        Self {
            min_entries: TREE_BASE,
            max_entries: 2 * TREE_BASE,
            bias: SplitBias::Balanced,
        }
    }
}

impl SplitPolicy {
    /// Validates `min_entries` and `max_entries` against standard B-tree invariants (`max >= 2 * min`).
    pub fn validate(&self) -> Result<()> {
        if self.min_entries < 2 {
            return Err(EditorCoreError::InvalidState(
                "B-tree split policy min_entries must be >= 2".to_owned(),
            ));
        }
        if self.max_entries < self.min_entries.saturating_mul(2) {
            return Err(EditorCoreError::InvalidState(
                "B-tree split policy max_entries must be >= 2 * min_entries".to_owned(),
            ));
        }
        Ok(())
    }

    /// Computes a clamped split pivot index in `[1, len - 1]` for an overflowing node.
    #[must_use]
    pub fn choose_pivot(&self, len: usize) -> usize {
        if len <= 1 {
            return len;
        }
        let raw = match self.bias {
            SplitBias::Balanced => len / 2,
            SplitBias::LeftHeavy => (len.saturating_mul(2)) / 3,
            SplitBias::RightHeavy => len / 3,
        };
        let min_side = 1.max(self.min_entries.min(len / 2));
        raw.clamp(min_side, len - min_side)
    }
}

/// Output of splitting a single B-tree node at an explicit entry boundary.
#[derive(Debug, Clone)]
pub struct SplitOutcome<T: TreeItem> {
    pub left: Arc<BTreeNode<T>>,
    pub right: Option<Arc<BTreeNode<T>>>,
    pub split_occurred: bool,
}

/// Output of recursively splitting a heavily oversized node into balanced chunks.
#[derive(Debug, Clone)]
pub struct MultiSplitResult<T: TreeItem> {
    pub nodes: Vec<Arc<BTreeNode<T>>>,
    pub height: u8,
}

/// Splits `node` at direct entry index `index` (`0..=node.len()`).
///
/// When `index == 0` or `index == node.len()`, returns a single cloned node with
/// `split_occurred = false`.
pub fn split_node_at<T: TreeItem>(
    node: &Arc<BTreeNode<T>>,
    index: usize,
) -> Result<SplitOutcome<T>> {
    let total = node.len();
    if index > total {
        return Err(EditorCoreError::InvalidState(format!(
            "split index {index} out of bounds for node len {total}"
        )));
    }
    if index == 0 || index == total {
        return Ok(SplitOutcome {
            left: Arc::clone(node),
            right: None,
            split_occurred: false,
        });
    }

    match node.as_ref() {
        BTreeNode::Leaf { items, .. } => {
            let left_items = items[..index].to_vec();
            let right_items = items[index..].to_vec();
            Ok(SplitOutcome {
                left: Arc::new(BTreeNode::leaf(left_items)),
                right: Some(Arc::new(BTreeNode::leaf(right_items))),
                split_occurred: true,
            })
        }
        BTreeNode::Internal { children, .. } => {
            let left_children = children[..index].to_vec();
            let right_children = children[index..].to_vec();
            Ok(SplitOutcome {
                left: Arc::new(BTreeNode::internal(left_children)),
                right: Some(Arc::new(BTreeNode::internal(right_children))),
                split_occurred: true,
            })
        }
    }
}

/// Splits an overflowing node into one or more nodes whose lengths respect `policy`.
pub fn split_overflowing<T: TreeItem>(
    node: &Arc<BTreeNode<T>>,
    policy: SplitPolicy,
) -> Result<MultiSplitResult<T>> {
    policy.validate()?;
    let height = node.height();
    let total = node.len();

    if total <= policy.max_entries {
        return Ok(MultiSplitResult {
            nodes: vec![Arc::clone(node)],
            height,
        });
    }

    let mut chunks = Vec::new();
    let mut start = 0usize;
    while start < total {
        let remaining = total - start;
        let take = if remaining <= policy.max_entries {
            remaining
        } else {
            let pivot = policy.choose_pivot(remaining);
            if remaining - pivot < policy.min_entries && remaining > policy.min_entries {
                remaining - policy.min_entries
            } else {
                pivot
            }
        };
        let end = start + take;
        match node.as_ref() {
            BTreeNode::Leaf { items, .. } => {
                chunks.push(Arc::new(BTreeNode::leaf(items[start..end].to_vec())));
            }
            BTreeNode::Internal { children, .. } => {
                chunks.push(Arc::new(BTreeNode::internal(children[start..end].to_vec())));
            }
        }
        start = end;
    }

    debug!(
        target: "editor_core",
        original_len = total,
        chunk_count = chunks.len(),
        height,
        "split overflowing B-tree node"
    );

    Ok(MultiSplitResult {
        nodes: chunks,
        height,
    })
}

/// Partitions a persistent B-tree into `(prefix, suffix)` at the first item where
/// `predicate(prefix_summary)` becomes `true`.
pub fn split_tree_at_predicate<T, F>(
    node: &Arc<BTreeNode<T>>,
    predicate: &F,
) -> (Option<Arc<BTreeNode<T>>>, Option<Arc<BTreeNode<T>>>)
where
    T: TreeItem,
    F: Fn(&T::Summary) -> bool,
{
    let mut acc = T::Summary::default();
    split_recursive(node, &mut acc, predicate)
}

fn split_recursive<T, F>(
    node: &Arc<BTreeNode<T>>,
    acc: &mut T::Summary,
    predicate: &F,
) -> (Option<Arc<BTreeNode<T>>>, Option<Arc<BTreeNode<T>>>)
where
    T: TreeItem,
    F: Fn(&T::Summary) -> bool,
{
    let full = acc.combine(node.summary());
    if !predicate(&full) {
        *acc = full;
        return (Some(Arc::clone(node)), None);
    }

    match node.as_ref() {
        BTreeNode::Leaf {
            items,
            item_summaries,
            ..
        } => {
            for (idx, item_sum) in item_summaries.iter().enumerate() {
                let candidate = acc.combine(item_sum);
                if predicate(&candidate) {
                    let left = if idx == 0 {
                        None
                    } else {
                        Some(Arc::new(BTreeNode::leaf(items[..idx].to_vec())))
                    };
                    let right = Some(Arc::new(BTreeNode::leaf(items[idx..].to_vec())));
                    return (left, right);
                }
                *acc = candidate;
            }
            (Some(Arc::clone(node)), None)
        }
        BTreeNode::Internal {
            children,
            child_summaries,
            ..
        } => {
            for (idx, child_sum) in child_summaries.iter().enumerate() {
                let candidate = acc.combine(child_sum);
                if predicate(&candidate) {
                    let (sub_left, sub_right) = split_recursive(&children[idx], acc, predicate);

                    let mut left_children = children[..idx].to_vec();
                    if let Some(sl) = sub_left {
                        left_children.push(sl);
                    }
                    let mut right_children = Vec::new();
                    if let Some(sr) = sub_right {
                        right_children.push(sr);
                    }
                    right_children.extend(children[idx + 1..].iter().cloned());

                    let left_node = wrap_children(left_children);
                    let right_node = wrap_children(right_children);
                    return (left_node, right_node);
                }
                *acc = candidate;
            }
            (Some(Arc::clone(node)), None)
        }
    }
}

fn wrap_children<T: TreeItem>(children: Vec<Arc<BTreeNode<T>>>) -> Option<Arc<BTreeNode<T>>> {
    if children.is_empty() {
        None
    } else if children.len() == 1 {
        children.into_iter().next()
    } else {
        Some(Arc::new(BTreeNode::internal(children)))
    }
}

/// Recursively verifies node fanout bounds and cached summary consistency.
pub fn verify_node_balance<T: TreeItem>(
    node: &BTreeNode<T>,
    policy: SplitPolicy,
    is_root: bool,
) -> Result<()> {
    policy.validate()?;
    let len = node.len();
    if !is_root && (len < policy.min_entries || len > policy.max_entries) {
        return Err(EditorCoreError::InvalidState(format!(
            "non-root node len {len} outside [{}, {}]",
            policy.min_entries, policy.max_entries
        )));
    }
    if is_root && len > policy.max_entries {
        return Err(EditorCoreError::InvalidState(format!(
            "root node len {len} exceeds max_entries {}",
            policy.max_entries
        )));
    }

    match node {
        BTreeNode::Leaf { items, summary, .. } => {
            let mut recomputed = T::Summary::default();
            for item in items {
                recomputed = recomputed.combine(&item.item_summary());
            }
            if &recomputed != summary {
                return Err(EditorCoreError::InvalidState(
                    "leaf cached summary diverged from items".to_owned(),
                ));
            }
        }
        BTreeNode::Internal {
            children, summary, ..
        } => {
            let mut recomputed = T::Summary::default();
            for child in children {
                recomputed = recomputed.combine(child.summary());
                verify_node_balance(child.as_ref(), policy, false)?;
            }
            if &recomputed != summary {
                return Err(EditorCoreError::InvalidState(
                    "internal cached summary diverged from children".to_owned(),
                ));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
    struct ByteCount(usize);

    impl NodeSummary for ByteCount {
        fn combine(&self, other: &Self) -> Self {
            Self(self.0 + other.0)
        }
    }

    #[derive(Debug, Clone)]
    struct Piece(String);

    impl TreeItem for Piece {
        type Summary = ByteCount;
        fn item_summary(&self) -> Self::Summary {
            ByteCount(self.0.len())
        }
    }

    #[test]
    fn overflow_split_produces_valid_balanced_leaves() -> Result<()> {
        let items: Vec<Piece> = (0..37).map(|i| Piece(format!("p{i:02}"))).collect();
        let oversized = Arc::new(BTreeNode::leaf(items));
        let policy = SplitPolicy::default();
        let res = split_overflowing(&oversized, policy)?;
        assert!(res.nodes.len() >= 3);
        let mut total = 0usize;
        for chunk in &res.nodes {
            assert!(chunk.len() >= policy.min_entries && chunk.len() <= policy.max_entries);
            verify_node_balance(chunk.as_ref(), policy, false)?;
            total += chunk.len();
        }
        assert_eq!(total, 37);
        Ok(())
    }

    #[test]
    fn predicate_split_preserves_total_summary_and_order() {
        let mut root = Arc::new(BTreeNode::leaf(Vec::<Piece>::new()));
        for i in 0..30 {
            let (l, r) = BTreeNode::push_item(&root, Piece(format!("{i:02}_")));
            root = match r {
                Some(right) => Arc::new(BTreeNode::internal(vec![l, right])),
                None => l,
            };
        }

        let total_bytes = root.summary().0;
        let (left, right) = split_tree_at_predicate(&root, &|sum| sum.0 > 20);
        let left_bytes = left.as_ref().map_or(0, |n| n.summary().0);
        let right_bytes = right.as_ref().map_or(0, |n| n.summary().0);
        assert_eq!(left_bytes + right_bytes, total_bytes);
        assert!(left_bytes <= 20);
        assert!(right_bytes > 0);
    }
}
