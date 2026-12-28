//! The kinds of defects.

use crate::{ParseErrorKind, error::defect::kind_of_term};
use lekton_rdf::TermErrorKind;

#[test]
fn a_refused_term_keeps_its_kind() {
    for (refused, kind) in [
        (TermErrorKind::InvalidIri, ParseErrorKind::InvalidIri),
        (TermErrorKind::InvalidBlankLabel, ParseErrorKind::InvalidBlankLabel),
        (TermErrorKind::InvalidLanguageTag, ParseErrorKind::InvalidLanguageTag),
        (TermErrorKind::ReservedDatatype, ParseErrorKind::ReservedDatatype),
        (TermErrorKind::NotADatatype, ParseErrorKind::InvalidPosition),
        (TermErrorKind::InvalidPosition, ParseErrorKind::InvalidPosition),
        (TermErrorKind::UnknownTerm, ParseErrorKind::UnknownTerm),
        (TermErrorKind::Capacity, ParseErrorKind::Capacity),
    ] {
        assert_eq!(kind_of_term(refused), kind);
    }
}
