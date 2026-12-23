//! Persistent copy-on-write B-Tree [`SumTree`] parameterized by monoid summaries.

use std::fmt::Debug;
use std::sync::Arc;

/// Branching factor controlling internal node fanout and leaf capacity.
const TREE_BASE: usize = 8;

/// Associative monoid summarizing a contiguous span of tree items.
pub trait Summary: Clone + Default + Debug + Send + Sync {
    /// Combines two adjacent summaries left-to-right.
    #[must_use]
    fn add(&self, other: &Self) -> Self;
}

/// Element stored in [`SumTree`] leaves with a deterministic summary projection.
pub trait Item: Clone + Debug + Send + Sync {
    type Summary: Summary;

    /// Computes this item's summary contribution.
    fn summary(&self) -> Self::Summary;
}

/// Ordered projection extracted from a [`Summary`] for O(log n) seeking.
pub trait Dimension<S: Summary>: Clone + Default + Ord + Debug {
    /// Projects a full summary into this dimension.
    fn from_summary(summary: &S) -> Self;

    /// Accumulates two dimensional offsets.
    #[must_use]
    fn add(&self, other: &Self) -> Self;
}

#[derive(Debug, Clone)]
enum Node<T: Item> {
    Internal {
        height: u8,
        summary: T::Summary,
        children: Vec<Arc<Node<T>>>,
        child_summaries: Vec<T::Summary>,
    },
    Leaf {
        summary: T::Summary,
        items: Vec<T>,
        item_summaries: Vec<T::Summary>,
    },
}

impl<T: Item> Node<T> {
    fn summary(&self) -> &T::Summary {
        match self {
            Self::Internal { summary, .. } | Self::Leaf { summary, .. } => summary,
        }
    }

    fn new_leaf(items: Vec<T>) -> Arc<Self> {
        let mut summary = T::Summary::default();
        let mut item_summaries = Vec::with_capacity(items.len());
        for item in &items {
            let item_sum = item.summary();
            summary = summary.add(&item_sum);
            item_summaries.push(item_sum);
        }
        Arc::new(Self::Leaf {
            summary,
            items,
            item_summaries,
        })
    }

    fn new_internal(height: u8, children: Vec<Arc<Node<T>>>) -> Arc<Self> {
        let mut summary = T::Summary::default();
        let mut child_summaries = Vec::with_capacity(children.len());
        for child in &children {
            let child_sum = child.summary().clone();
            summary = summary.add(&child_sum);
            child_summaries.push(child_sum);
        }
        Arc::new(Self::Internal {
            height,
            summary,
            children,
            child_summaries,
        })
    }

    fn collect_items(&self, out: &mut Vec<T>) {
        match self {
            Self::Leaf { items, .. } => {
                out.extend(items.iter().cloned());
            }
            Self::Internal { children, .. } => {
                for child in children {
                    child.collect_items(out);
                }
            }
        }
    }
}

/// Result returned when seeking a [`SumTree`] along a [`Dimension`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeekResult<T: Item, D> {
    pub item: Option<T>,
    pub item_start: D,
    pub item_index: usize,
}

/// Immutable persistent B-Tree supporting O(1) cloning and O(log n) dimensional seeks.
#[derive(Debug, Clone)]
pub struct SumTree<T: Item> {
    root: Arc<Node<T>>,
    len: usize,
}

impl<T: Item> Default for SumTree<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Item> SumTree<T> {
    /// Constructs an empty [`SumTree`].
    #[must_use]
    pub fn new() -> Self {
        Self {
            root: Node::new_leaf(Vec::new()),
            len: 0,
        }
    }

    /// Builds a balanced [`SumTree`] bottom-up from an ordered slice of items.
    #[must_use]
    pub fn from_items(items: Vec<T>) -> Self {
        let len = items.len();
        if items.is_empty() {
            return Self::new();
        }

        let mut level: Vec<Arc<Node<T>>> = items
            .chunks(TREE_BASE)
            .map(|chunk| Node::new_leaf(chunk.to_vec()))
            .collect();
        let mut height = 1u8;

        while level.len() > 1 {
            level = level
                .chunks(TREE_BASE)
                .map(|chunk| Node::new_internal(height, chunk.to_vec()))
                .collect();
            height = height.saturating_add(1);
        }

        let root = level
            .into_iter()
            .next()
            .unwrap_or_else(|| Node::new_leaf(Vec::new()));
        Self { root, len }
    }

    /// Returns the total item count stored across all leaves.
    #[must_use]
    pub fn len(&self) -> usize {
        self.len
    }

    /// Returns true when the tree contains zero items.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Returns the aggregate monoid summary covering the whole tree.
    #[must_use]
    pub fn summary(&self) -> T::Summary {
        self.root.summary().clone()
    }

    /// Materializes all items in left-to-right order.
    #[must_use]
    pub fn items(&self) -> Vec<T> {
        let mut out = Vec::with_capacity(self.len);
        self.root.collect_items(&mut out);
        out
    }

    /// Seeks the first item whose cumulative span covers `target`.
    #[must_use]
    pub fn seek<D: Dimension<T::Summary>>(&self, target: &D) -> SeekResult<T, D> {
        let mut node = Arc::clone(&self.root);
        let mut offset = D::default();
        let mut index = 0usize;

        loop {
            match node.as_ref() {
                Node::Leaf {
                    items,
                    item_summaries,
                    ..
                } => {
                    for (local_idx, (item, item_sum)) in
                        items.iter().zip(item_summaries.iter()).enumerate()
                    {
                        let end = offset.add(&D::from_summary(item_sum));
                        if &end > target {
                            return SeekResult {
                                item: Some(item.clone()),
                                item_start: offset,
                                item_index: index.saturating_add(local_idx),
                            };
                        }
                        offset = end;
                    }
                    return SeekResult {
                        item: None,
                        item_start: offset,
                        item_index: self.len,
                    };
                }
                Node::Internal {
                    children,
                    child_summaries,
                    ..
                } => {
                    let mut descended = false;
                    for (child, child_sum) in children.iter().zip(child_summaries.iter()) {
                        let end = offset.add(&D::from_summary(child_sum));
                        if &end > target {
                            node = Arc::clone(child);
                            descended = true;
                            break;
                        }
                        offset = end;
                        index = index.saturating_add(count_leaves(child));
                    }
                    if !descended {
                        return SeekResult {
                            item: None,
                            item_start: offset,
                            item_index: self.len,
                        };
                    }
                }
            }
        }
    }
}

fn count_leaves<T: Item>(node: &Node<T>) -> usize {
    match node {
        Node::Leaf { items, .. } => items.len(),
        Node::Internal { children, .. } => children.iter().map(|c| count_leaves(c)).sum(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
    struct CountSum {
        weight: usize,
    }

    impl Summary for CountSum {
        fn add(&self, other: &Self) -> Self {
            Self {
                weight: self.weight.saturating_add(other.weight),
            }
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
    struct WeightDim(usize);

    impl Dimension<CountSum> for WeightDim {
        fn from_summary(summary: &CountSum) -> Self {
            Self(summary.weight)
        }

        fn add(&self, other: &Self) -> Self {
            Self(self.0.saturating_add(other.0))
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    struct WeightedVal(usize);

    impl Item for WeightedVal {
        type Summary = CountSum;

        fn summary(&self) -> Self::Summary {
            CountSum { weight: self.0 }
        }
    }

    #[test]
    fn builds_multi_level_tree_and_seeks_accurately() {
        let items: Vec<WeightedVal> = (1..=25).map(WeightedVal).collect();
        let tree = SumTree::from_items(items);
        assert_eq!(tree.len(), 25);
        assert_eq!(tree.summary().weight, 325);

        let seek = tree.seek(&WeightDim(5));
        assert_eq!(seek.item, Some(WeightedVal(3)));
        assert_eq!(seek.item_start, WeightDim(3));
        assert_eq!(seek.item_index, 2);
    }
}
