//! Where the blank node labels of a text are kept.

use lekton_rdf::BlankScope;

/// The scope that gives the labels of a text their nodes.
pub(crate) enum Labels<'a> {
    /// A scope of this text alone.
    Own(BlankScope),
    /// A scope of the caller, which can hold labels of an earlier part of the document.
    Lent(&'a mut BlankScope),
}

impl Labels<'_> {
    /// The scope, to look at.
    pub(crate) const fn scope(&self) -> &BlankScope {
        match self {
            Labels::Own(scope) => scope,
            Labels::Lent(scope) => scope,
        }
    }

    /// The scope, to add labels.
    pub(crate) const fn scope_mut(&mut self) -> &mut BlankScope {
        match self {
            Labels::Own(scope) => scope,
            Labels::Lent(scope) => scope,
        }
    }

    /// The scope, or a copy of it if it belongs to the caller.
    pub(crate) fn into_scope(self) -> BlankScope {
        match self {
            Labels::Own(scope) => scope,
            Labels::Lent(scope) => scope.clone(),
        }
    }
}
