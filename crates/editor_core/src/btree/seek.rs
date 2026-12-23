//! Module `editor_core::btree::seek`.
//!
//! Domain responsibility: generic B-tree seek step predicates, binary search over
//! child summary slices with [`Bias`], and bounded cursor seek outcomes.

use core::cmp::Ordering;

use crate::btree::dimension::Dimension;
use crate::rope::bias::Bias;

/// Outcome of locating a child slot inside a B-tree node during cursor descent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChildSeekMatch<D> {
    pub child_index: usize,
    pub start_dimension: D,
    pub end_dimension: D,
    pub exact_boundary: bool,
}

/// Searches cumulative child spans `child_dims` for `target` respecting `bias`.
///
/// Returns `None` only when `child_dims` is empty.
#[must_use]
pub fn select_child_for_target<D: Dimension>(
    child_dims: &[D],
    base: D,
    target: D,
    bias: Bias,
) -> Option<ChildSeekMatch<D>> {
    if child_dims.is_empty() {
        return None;
    }

    let mut running = base;
    for (idx, &child_dim) in child_dims.iter().enumerate() {
        let mut next = running;
        next.add_assign(child_dim);

        let cmp = target.cmp(&next);
        let is_last = idx + 1 == child_dims.len();

        let matched = match cmp {
            Ordering::Less => true,
            Ordering::Equal => match bias {
                Bias::Left => true,
                Bias::Right => is_last,
            },
            Ordering::Greater => is_last,
        };

        if matched {
            return Some(ChildSeekMatch {
                child_index: idx,
                start_dimension: running,
                end_dimension: next,
                exact_boundary: cmp == Ordering::Equal,
            });
        }

        running = next;
    }

    None
}

/// Checks whether a scalar `target` sits strictly inside `[start, end)` or on boundary.
#[must_use]
pub fn within_bias_interval<D: Ord>(target: D, start: D, end: D, bias: Bias) -> bool {
    match bias {
        Bias::Left => target >= start && target <= end,
        Bias::Right => target >= start && target < end,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::btree::dimension::ByteDimension;

    #[test]
    fn boundary_seek_branches_on_left_vs_right_bias() {
        let spans = [ByteDimension(10), ByteDimension(12), ByteDimension(8)];
        let left_hit = select_child_for_target(&spans, ByteDimension(0), ByteDimension(10), Bias::Left);
        let right_hit = select_child_for_target(&spans, ByteDimension(0), ByteDimension(10), Bias::Right);

        assert_eq!(left_hit.map(|m| m.child_index), Some(0));
        assert_eq!(right_hit.map(|m| m.child_index), Some(1));
    }

    #[test]
    fn trailing_seek_clamps_to_final_child() {
        let spans = [ByteDimension(5), ByteDimension(5)];
        let hit = select_child_for_target(&spans, ByteDimension(0), ByteDimension(99), Bias::Left);
        assert_eq!(hit.map(|m| (m.child_index, m.end_dimension)), Some((1, ByteDimension(10))));
    }
}
