//! Module `editor_core::btree::node`.
//!
//! Domain responsibility: persistent copy-on-write `Arc`-backed B-tree node
//! parameterized by item and associative monoid summary traits.

use std::sync::Arc;

/// Maximum branching factor for internal and leaf nodes in the persistent B-tree.
pub const TREE_BASE: usize = 8;

/// Associative monoid summarizing a contiguous span of B-tree items.
pub trait NodeSummary: Clone + Default + Eq + Send + Sync + 'static {
    /// Combines `self` with a subsequent summary in left-to-right order.
    fn combine(&self, other: &Self) -> Self;
}

/// Leaf item stored inside a persistent B-tree node.
pub trait TreeItem: Clone + Send + Sync + 'static {
    type Summary: NodeSummary;

    /// Returns the summary representing this single item.
    fn item_summary(&self) -> Self::Summary;
}

/// Copy-on-write node backing the persistent SumTree / B-tree.
#[derive(Debug, Clone)]
pub enum BTreeNode<T: TreeItem> {
    Leaf {
        summary: T::Summary,
        items: Vec<T>,
        item_summaries: Vec<T::Summary>,
    },
    Internal {
        height: u8,
        summary: T::Summary,
        children: Vec<Arc<BTreeNode<T>>>,
        child_summaries: Vec<T::Summary>,
    },
}

impl<T: TreeItem> BTreeNode<T> {
    /// Constructs a leaf node from a non-empty or empty slice of items.
    #[must_use]
    pub fn leaf(items: Vec<T>) -> Self {
        let mut item_summaries = Vec::with_capacity(items.len());
        let mut summary = T::Summary::default();
        for item in &items {
            let s = item.item_summary();
            summary = summary.combine(&s);
            item_summaries.push(s);
        }
        Self::Leaf {
            summary,
            items,
            item_summaries,
        }
    }

    /// Constructs an internal node wrapping the provided child nodes.
    #[must_use]
    pub fn internal(children: Vec<Arc<Self>>) -> Self {
        let height = children
            .first()
            .map_or(1, |c| c.height().saturating_add(1));
        let mut child_summaries = Vec::with_capacity(children.len());
        let mut summary = T::Summary::default();
        for child in &children {
            let s = child.summary().clone();
            summary = summary.combine(&s);
            child_summaries.push(s);
        }
        Self {
            height,
            summary,
            children,
            child_summaries,
        }
    }

    /// Returns the cached aggregate summary of this subtree.
    #[must_use]
    pub fn summary(&self) -> &T::Summary {
        match self {
            Self::Leaf { summary, .. } | Self::Internal { summary, .. } => summary,
        }
    }

    /// Height of the subtree (`0` for leaves).
    #[must_use]
    pub fn height(&self) -> u8 {
        match self {
            Self::Leaf { .. } => 0,
            Self::Internal { height, .. } => *height,
        }
    }

    /// Number of direct entries (items in a leaf, children in an internal node).
    #[must_use]
    pub fn len(&self) -> usize {
        match self {
            Self::Leaf { items, .. } => items.len(),
            Self::Internal { children, .. } => children.len(),
        }
    }

    /// Returns true if this node holds zero entries.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Returns true if this node exceeds the branching factor threshold.
    #[must_use]
    pub fn is_overflowing(&self) -> bool {
        self.len() > 2 * TREE_BASE
    }

    /// Appends an item onto a leaf or descends into the rightmost child, splitting
    /// if the node overflows and returning an optional right sibling.
    #[must_use]
    pub fn push_item(node: &Arc<Self>, item: T) -> (Arc<Self>, Option<Arc<Self>>) {
        match node.as_ref() {
            Self::Leaf { items, .. } => {
                let mut next_items = items.clone();
                next_items.push(item);
                if next_items.len() > 2 * TREE_BASE {
                    let mid = next_items.len() / 2;
                    let right_items = next_items.split_off(mid);
                    (
                        Arc::new(Self::leaf(next_items)),
                        Some(Arc::new(Self::leaf(right_items))),
                    )
                } else {
                    (Arc::new(Self::leaf(next_items)), None)
                }
            }
            Self::Internal { children, .. } => {
                let Some((last, prefix)) = children.split_last() else {
                    return (Arc::new(Self::leaf(vec![item])), None);
                };
                let (updated_last, split_right) = Self::push_item(last, item);
                let mut next_children = prefix.to_vec();
                next_children.push(updated_last);
                if let Some(right) = split_right {
                    next_children.push(right);
                }
                if next_children.len() > 2 * TREE_BASE {
                    let mid = next_children.len() / 2;
                    let right_children = next_children.split_off(mid);
                    (
                        Arc::new(Self::internal(next_children)),
                        Some(Arc::new(Self::internal(right_children))),
                    )
                } else {
                    (Arc::new(Self::internal(next_children)), None)
                }
            }
        }
    }

    /// Collects all leaf items in left-to-right order.
    pub fn collect_items(&self, out: &mut Vec<T>) {
        match self {
            Self::Leaf { items, .. } => out.extend(items.iter().cloned()),
            Self::Internal { children, .. } => {
                for child in children {
                    child.collect_items(out);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
    struct LenSummary {
        count: usize,
        bytes: usize,
    }

    impl NodeSummary for LenSummary {
        fn combine(&self, other: &Self) -> Self {
            Self {
                count: self.count + other.count,
                bytes: self.bytes + other.bytes,
            }
        }
    }

    #[derive(Debug, Clone)]
    struct Span(String);

    impl TreeItem for Span {
        type Summary = LenSummary;
        fn item_summary(&self) -> Self::Summary {
            LenSummary {
                count: 1,
                bytes: self.0.len(),
            }
        }
    }

    #[test]
    fn copy_on_write_push_splits_and_preserves_old_root() {
        let mut root = Arc::new(BTreeNode::leaf(Vec::<Span>::new()));
        let mut total_bytes = 0usize;
        let mut snapshot = Arc::clone(&root);

        for i in 0..40 {
            let s = format!("item-{i}");
            total_bytes += s.len();
            let (left, right) = BTreeNode::push_item(&root, Span(s));
            root = match right {
                Some(r) => Arc::new(BTreeNode::internal(vec![left, r])),
                None => left,
            };
            if i == 5 {
                snapshot = Arc::clone(&root);
            }
        }

        assert_eq!(snapshot.summary().count, 6);
        assert_eq!(root.summary().count, 40);
        assert_eq!(root.summary().bytes, total_bytes);
        assert!(root.height() >= 1);
    }
}
