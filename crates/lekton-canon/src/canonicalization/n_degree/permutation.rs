//! The orders of a list.

use core::mem;

/// Puts a list into the next order, or returns `false` for the last one. The first order is the ascending one.
pub(super) fn next_permutation<T: Ord>(items: &mut [T]) -> bool {
    let Some(before) = items.windows(2).rposition(|pair| matches!(pair, [one, next] if one < next)) else {
        return false;
    };
    // The items behind the pivot are in descending order, so the last one that is greater than it is the least such.
    let (head, tail) = items.split_at_mut(before + 1);
    if let Some(pivot) = head.last_mut()
        && let Some(successor) = tail.iter_mut().rfind(|item| **item > *pivot)
    {
        mem::swap(pivot, successor);
    }
    tail.reverse();
    true
}

#[cfg(test)]
mod tests;
