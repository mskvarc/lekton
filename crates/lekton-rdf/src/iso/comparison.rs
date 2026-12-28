//! A comparison from beginning to end.

use crate::{
    DatasetView,
    Quad,
    TermId,
    TermKind,
    dictionary::numbering::Numbering,
    iso::{
        Bijection,
        IsoError,
        budget::{Budget, Limit, Unfinished},
        incidence::Incidence,
        partition::Partition,
        search::Search,
        sides::{Side, Sides},
        statements::about_blank_nodes,
    },
};
use alloc::vec::Vec;

/// The mapping that turns `from` into `to`, or `None` if there is none.
pub(super) fn compare(from: DatasetView<'_>, to: DatasetView<'_>, limit: Limit) -> Result<Option<Bijection>, IsoError> {
    for (side, view) in [(Side::First, from), (Side::Second, to)] {
        if let Some(term) = view.unknown_term() {
            return Err(IsoError::unknown_term(side, term));
        }
    }
    match about_blank_nodes(from, to) {
        Some(statements) => {
            let mut budget = Budget::new(limit, count_uses(from));
            let numberings = Sides {
                first: from.dictionary().numbering(),
                second: to.dictionary().numbering(),
            };
            match_blank_nodes(statements, numberings, &mut budget).map_err(|Unfinished| IsoError::unfinished(&budget, count_uses(from).max(count_uses(to))))
        }
        None => Ok(None),
    }
}

/// The number of positions of the statements of a dataset that hold a blank node.
fn count_uses(view: DatasetView<'_>) -> usize {
    view.dataset().iter().flat_map(Quad::terms).filter(|term| term.is_blank()).count()
}

/// The mapping between the blank nodes of statements that each hold one, as many in each dataset.
fn match_blank_nodes(mut statements: Sides<Vec<Quad>>, numberings: Sides<Numbering>, budget: &mut Budget) -> Result<Option<Bijection>, Unfinished> {
    for side in Side::BOTH {
        budget.spend(statements.of(side).len())?;
        statements.of_mut(side).sort_unstable();
    }
    if let Some(bijection) = match_numbers(&statements, numberings) {
        budget.spend(statements.first.len())?;
        return Ok(Some(bijection));
    }
    let graphs = statements.try_map(|statements| Incidence::new(statements, budget))?;
    let Some(partition) = Partition::new(&graphs, &statements, budget)? else {
        return Ok(None);
    };
    let Some(partners) = Search::new(&graphs, partition, budget)?.run(budget)? else {
        return Ok(None);
    };
    budget.spend(graphs.first.blanks().len())?;
    let bijection = partners.bijection(&graphs)?;
    // The mapping is an isomorphism by the way it was found. This says so without relying on any of that.
    budget.spend(statements.first.len())?;
    if is_isomorphism(&bijection, &statements) {
        Ok(Some(bijection))
    } else {
        Err(Unfinished)
    }
}

/// The mapping from each blank node to the one that was added to the other dictionary after as many others, if it turns the
/// first statements into the second ones. It does for two documents that were read from one text.
fn match_numbers(statements: &Sides<Vec<Quad>>, numberings: Sides<Numbering>) -> Option<Bijection> {
    let partner = |blank: TermId| numberings.second.id(TermKind::Blank, numberings.first.number(blank)?);
    let mapped = |quad: &Quad| quad.replace_terms(|term| if term.is_blank() { partner(term) } else { Some(term) });
    if !statements.first.iter().map(mapped).eq(statements.second.iter().copied().map(Ok)) {
        return None;
    }
    let blanks = statements.first.iter().flat_map(|quad| quad.terms()).filter(|term| term.is_blank());
    let pairs = blanks.map(|blank| Some((blank, partner(blank)?))).collect::<Option<_>>()?;
    Some(Bijection::new(pairs))
}

/// Whether a mapping turns the statements of the first dataset into those of the second one.
///
/// Both have equally many blank nodes. If every statement of the second dataset is met, so is each of its blank nodes, and
/// then no two nodes have the same partner.
fn is_isomorphism(bijection: &Bijection, statements: &Sides<Vec<Quad>>) -> bool {
    let partner = |term: TermId| if term.is_blank() { bijection.get(term) } else { Some(term) };
    let mut mapped: Vec<Quad> = statements.first.iter().filter_map(|quad| quad.replace_terms(partner).ok()).collect();
    mapped.sort_unstable();
    mapped == statements.second
}
