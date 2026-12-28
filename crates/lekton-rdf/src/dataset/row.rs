//! A quad as one number.

use crate::{GraphName, Quad, TermId, dataset::order::Order};

/// The number of bits of one part of a row.
const PART_BITS: u32 = 32;

/// The ids of a quad side by side in some [`Order`], so that rows compare as the quads do in that order.
///
/// The default graph is 0, which is the bits of no id, so its quads come before those of every named graph.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(crate) struct Row(u128);

impl Row {
    /// The row of a quad.
    pub(crate) const fn new(order: Order, quad: Quad) -> Row {
        let graph = match quad.graph() {
            GraphName::Default => 0,
            GraphName::Named(name) => name.to_bits(),
        };
        Row::from_parts(order.arrange([quad.subject().to_bits(), quad.predicate().to_bits(), quad.object().to_bits(), graph]))
    }

    /// The row with these parts, the one that decides first in front.
    pub(crate) const fn from_parts([first, second, third, fourth]: [u32; 4]) -> Row {
        let high = ((first as u128) << PART_BITS) | second as u128;
        let low = ((third as u128) << PART_BITS) | fourth as u128;
        Row((high << (2 * PART_BITS)) | low)
    }

    /// The quad that was packed in this order.
    pub(crate) fn quad(self, order: Order) -> Option<Quad> {
        let bytes = self.0.to_be_bytes();
        let (&[first, second, third, fourth], []) = bytes.as_chunks::<4>() else {
            return None;
        };
        let parts = [first, second, third, fourth].map(|part| TermId::from_bits(u32::from_be_bytes(part)));
        let [subject, predicate, object, graph] = order.restore(parts);
        let graph = graph.map_or(GraphName::Default, GraphName::Named);
        Some(Quad::from_checked(subject?, predicate?, object?, graph))
    }

    /// The highest row whose first `count` parts are those of this one.
    pub(crate) fn last_with_same(self, count: usize) -> Row {
        let same_bits = u32::try_from(count).ok().and_then(|count| count.checked_mul(PART_BITS));
        let rest = same_bits.and_then(|bits| u128::MAX.checked_shr(bits));
        rest.map_or(self, |rest| Row(self.0 | rest))
    }
}

#[cfg(test)]
mod tests;
