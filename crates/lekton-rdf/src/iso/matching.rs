//! Which components of a group belong together.

use crate::iso::{
    budget::{Budget, Unfinished},
    components::{Group, Span},
};
use alloc::collections::VecDeque;

/// Whether two components, or two graphs, are isomorphic.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Verdict {
    /// They are.
    Same,
    /// They are not.
    Different,
}

/// Finds a partner for each component of a group by comparing two at a time.
///
/// Each component of the first graph gets one of the second graph that is isomorphic to it and that no other one has. The choice is
/// never taken back. If two components of the first graph are isomorphic to one of the second graph, they are to each other, so
/// what is left for the one would do for the other as well.
///
/// The components of the second graph stand in a queue, and one that does not fit goes to its end. Components in the same order
/// on both sides are therefore compared once each, and long runs of equal ones are passed over once.
#[derive(Debug)]
pub(super) struct Matching {
    /// The components.
    group: Group,
    /// The number of the component of the first graph whose partner is looked for.
    first: u32,
    /// The numbers of the components of the second graph that have no partner.
    free: VecDeque<u32>,
    /// How many of them do not fit the component of the first graph. They are at the end of the queue.
    refused: usize,
}

/// What remains to be done for a group.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Task {
    /// Compare the component of each graph that this span holds.
    Compare(Span),
    /// Nothing, and this is the verdict on the group.
    Finished(Verdict),
}

impl Matching {
    /// Nothing is compared yet.
    pub(super) fn new(group: Group, budget: &mut Budget) -> Result<Matching, Unfinished> {
        budget.spend(group.count() as usize)?;
        Ok(Matching {
            group,
            first: 0,
            free: (0..group.count()).collect(),
            refused: 0,
        })
    }

    /// What to do next.
    pub(super) fn task(&self) -> Task {
        match self.free.front() {
            None => Task::Finished(Verdict::Same),
            Some(_) if self.refused == self.free.len() => Task::Finished(Verdict::Different),
            Some(second) => Task::Compare(self.group.pair(self.first, *second)),
        }
    }

    /// Takes note of the verdict on the components of the last task.
    pub(super) fn record(&mut self, verdict: Verdict) {
        match verdict {
            Verdict::Same => {
                self.free.pop_front();
                self.first += 1;
                self.refused = 0;
            }
            Verdict::Different => {
                if let Some(second) = self.free.pop_front() {
                    self.free.push_back(second);
                }
                self.refused += 1;
            }
        }
    }
}
