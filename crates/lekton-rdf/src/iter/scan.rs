//! The iterator over the quads of a dataset or of a query, which reads the rows that a plan names.

use crate::{
    Pattern,
    Quad,
    dataset::{
        order::Order,
        plan::Plan,
        row::Row,
        rows::Rows,
        stretch::{NEAR_ROWS, Reader, Stretch},
    },
};
use core::{fmt, iter::FusedIterator, mem};

/// The quads of a dataset or of one graph, or the ones that match a pattern. The methods `iter` and `scan` of
/// [`Dataset`](crate::Dataset) and of [`GraphView`](crate::GraphView) return it.
///
/// ```
/// use lekton_rdf::{Dataset, Pattern, vocab};
///
/// let dataset = Dataset::new();
/// let mut typed = dataset.scan(Pattern::ANY.predicate(vocab::rdf::TYPE));
/// assert_eq!(typed.next(), None);
/// ```
#[derive(Clone)]
pub struct Scan<'a> {
    /// The rows that are left.
    left: Reader<'a>,
    /// The order of these rows.
    order: Order,
    /// What is checked on each row, if a row that does not match can be among them.
    filter: Option<Pattern>,
    /// The other place that holds every match, and what is known about it.
    other: Other<'a>,
    /// The number of quads that are left, if the scan gives the whole dataset or nothing.
    count: Option<usize>,
}

/// Rows of a second order that hold every match too.
#[derive(Clone)]
enum Other<'a> {
    /// There are none, or they cannot be fewer.
    None,
    /// After some rows of the first order that do not match, they are counted, one for each further row that does not. If they
    /// come to their end, they are the fewer, and the scan goes on with them.
    Counted {
        /// Every row in every order.
        rows: &'a Rows,
        /// Where the rows are.
        stretch: Stretch,
        /// How many rows of the first order can fail to match before the counting starts.
        spare: usize,
        /// The rows that were not counted, or `None` before the first is.
        uncounted: Option<Reader<'a>>,
    },
    /// The scan reads them now. What matches up to a row of the first order was given before.
    Taken {
        /// The first order.
        order: Order,
        /// The last row that was read in the first order.
        last: Row,
    },
}

impl<'a> Scan<'a> {
    /// The quads that a plan reads.
    pub(crate) fn new(rows: &'a Rows, plan: Plan) -> Scan<'a> {
        Scan {
            left: Reader::new(rows, plan.first),
            order: plan.first.order,
            filter: plan.filter,
            other: plan.other.map_or(Other::None, |stretch| Other::Counted {
                rows,
                stretch,
                spare: NEAR_ROWS,
                uncounted: None,
            }),
            count: plan.reads_everything().then(|| rows.get(plan.first.order).len()),
        }
    }

    /// Gives no quad.
    pub(crate) fn empty(rows: &'a Rows, order: Order) -> Scan<'a> {
        Scan {
            left: Reader::empty(rows, order),
            order,
            filter: None,
            other: Other::None,
            count: Some(0),
        }
    }

    /// Goes on behind the rows whose first `count` parts are those of `quad`.
    pub(crate) fn jump_over(&mut self, quad: Quad, count: usize) {
        self.count = None;
        self.left.jump_behind(Row::new(self.order, quad).last_with_same(count));
    }

    /// Whether the scan has gone over to the second order, in which the rest of the quads are not grouped.
    pub(crate) const fn has_changed_order(&self) -> bool {
        matches!(self.other, Other::Taken { .. })
    }

    /// Counts a row of the second order after `row` of the first one did not match. If all of them are counted, the scan
    /// goes over to them.
    ///
    /// Beside the rows that match, the scan therefore reads at most three times the rows of the shorter stretch and one more
    /// than [`NEAR_ROWS`]. It never reads ahead to find out which stretch is shorter, so the first quads come at once.
    fn weigh(&mut self, row: Row) {
        let Other::Counted {
            rows,
            stretch,
            spare,
            uncounted,
        } = &mut self.other
        else {
            return;
        };
        // Most small queries end here and never pay for the search of the second stretch.
        if *spare > 0 {
            *spare -= 1;
            return;
        }
        if uncounted.get_or_insert_with(|| Reader::new(rows, *stretch)).next().is_none() {
            self.left = Reader::new(rows, *stretch);
            let order = mem::replace(&mut self.order, stretch.order);
            self.other = Other::Taken { order, last: row };
        }
    }

    /// Whether a quad came up before the scan went over to the second order.
    fn was_read(&self, quad: Quad) -> bool {
        match self.other {
            Other::None | Other::Counted { .. } => false,
            Other::Taken { order, last } => Row::new(order, quad) <= last,
        }
    }
}

impl Iterator for Scan<'_> {
    type Item = Quad;

    fn next(&mut self) -> Option<Quad> {
        loop {
            let row = self.left.next()?;
            let Some(quad) = row.quad(self.order) else {
                continue;
            };
            if self.filter.is_none_or(|pattern| pattern.matches(quad) && !self.was_read(quad)) {
                self.count = self.count.map(|count| count.saturating_sub(1));
                return Some(quad);
            }
            self.weigh(row);
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.count.unwrap_or(0), self.count)
    }
}

impl FusedIterator for Scan<'_> {}

/// Shows nothing of the quads.
impl fmt::Debug for Scan<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Scan").finish_non_exhaustive()
    }
}
