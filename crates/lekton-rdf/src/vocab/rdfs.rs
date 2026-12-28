//! The RDF Schema 1.1 vocabulary, whose namespace is `http://www.w3.org/2000/01/rdf-schema#`.
//!
//! ```
//! use lekton_rdf::{Document, vocab};
//!
//! let mut document = Document::new();
//! let alice = document.iri("http://example.com/alice")?;
//! let label = document.string("Alice")?;
//! document.add(alice, vocab::rdfs::LABEL, label)?;
//! # Ok::<(), anyhow::Error>(())
//! ```

use crate::TermId;

/// `rdfs:label`, the property that gives a resource a readable name.
pub const LABEL: TermId = TermId::vocabulary(22);
/// `rdfs:comment`, the property that gives a resource a description.
pub const COMMENT: TermId = TermId::vocabulary(23);
/// `rdfs:seeAlso`, the property that relates a resource to further information.
pub const SEE_ALSO: TermId = TermId::vocabulary(24);
/// `rdfs:isDefinedBy`, the property that relates a resource to the one that defines it.
pub const IS_DEFINED_BY: TermId = TermId::vocabulary(25);
/// `rdfs:Resource`, the class of everything.
pub const RESOURCE: TermId = TermId::vocabulary(26);
/// `rdfs:Class`, the class of classes.
pub const CLASS: TermId = TermId::vocabulary(27);
/// `rdfs:Literal`, the class of literals.
pub const LITERAL: TermId = TermId::vocabulary(28);
/// `rdfs:Datatype`, the class of datatypes.
pub const DATATYPE: TermId = TermId::vocabulary(29);
/// `rdfs:subClassOf`, the property that relates a class to a wider class.
pub const SUB_CLASS_OF: TermId = TermId::vocabulary(30);
/// `rdfs:subPropertyOf`, the property that relates a property to a wider property.
pub const SUB_PROPERTY_OF: TermId = TermId::vocabulary(31);
/// `rdfs:domain`, the property that gives the class of the subjects of a property.
pub const DOMAIN: TermId = TermId::vocabulary(32);
/// `rdfs:range`, the property that gives the class of the objects of a property.
pub const RANGE: TermId = TermId::vocabulary(33);
/// `rdfs:Container`, the class of containers.
pub const CONTAINER: TermId = TermId::vocabulary(34);
/// `rdfs:ContainerMembershipProperty`, the class of the properties `rdf:_1`, `rdf:_2` and so on.
pub const CONTAINER_MEMBERSHIP_PROPERTY: TermId = TermId::vocabulary(35);
/// `rdfs:member`, the property that relates a container to any of its members.
pub const MEMBER: TermId = TermId::vocabulary(36);
