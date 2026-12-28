//! Statements written in the source as N-Triples and N-Quads write them.

/// A [`Triple`](crate::Triple) written like a line of N-Triples, for tests and small documents.
///
/// The first argument is a `&mut` [`Document`](crate::Document) that the terms are added to, or a `&mut`
/// [`Dictionary`](crate::Dictionary) and a `&mut` [`BlankScope`](crate::BlankScope), each evaluated once. After the semicolon
/// come the subject, the predicate and the object.
///
/// - `<"http://example.com/alice">` is an IRI, which is checked when the program compiles.
/// - `_:alice` is a blank node, whose label is a Rust identifier.
/// - `"Alice"` is a string, `"hallo"@de` a text with a language tag and
///   `"42"^^<"http://www.w3.org/2001/XMLSchema#integer">` a literal with a datatype.
///
/// The texts are Rust string literals, so the escapes of Rust apply and not those of N-Triples. A text that a variable holds
/// goes through [`Document::literal`](crate::Document::literal) and [`Triple::new`](crate::Triple::new) instead.
///
/// The macro adds the terms and returns the triple as a `Result<Triple, TermError>`. It does not insert it. A literal as
/// the subject, or anything but an IRI as the predicate, does not compile.
///
/// ```
/// use lekton_rdf::{Document, triple};
///
/// let mut document = Document::new();
/// let knows = triple!(&mut document; <"http://example.com/alice"> <"http://xmlns.com/foaf/0.1/knows"> _:bob)?;
/// let name = triple!(&mut document; _:bob <"http://xmlns.com/foaf/0.1/name"> "Bob"@en)?;
/// document.insert_all([knows, name])?;
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// An IRI that is not valid does not compile.
///
/// ```compile_fail
/// let mut document = lekton_rdf::Document::new();
/// let triple = lekton_rdf::triple!(&mut document; <"alice"> <"http://xmlns.com/foaf/0.1/name"> "Alice");
/// ```
#[macro_export]
macro_rules! triple {
    ($document:expr; $($statement:tt)+) => {{
        let __lekton_document: &mut $crate::Document = $document;
        $crate::__statement!(@triple (__lekton_document) $($statement)+)
    }};
    ($dictionary:expr, $scope:expr; $($statement:tt)+) => {{
        let __lekton_dictionary: &mut $crate::Dictionary = $dictionary;
        let __lekton_scope: &mut $crate::BlankScope = $scope;
        $crate::__statement!(@triple (__lekton_dictionary, __lekton_scope) $($statement)+)
    }};
}

/// A [`Quad`](crate::Quad) written like a line of N-Quads, for tests and small documents.
///
/// It is written like [`triple!`](crate::triple) with an IRI or a blank node for the graph name at the end. Without one
/// the quad is in the default graph. The result is a `Result<Quad, TermError>`.
///
/// ```
/// use lekton_rdf::{BlankScope, Dataset, Dictionary, quad};
///
/// let mut dictionary = Dictionary::new();
/// let mut scope = BlankScope::new();
/// let quads = [
///     quad!(&mut dictionary, &mut scope; _:alice <"http://xmlns.com/foaf/0.1/name"> "Alice" <"http://example.com/people">)?,
///     quad!(&mut dictionary, &mut scope; _:alice <"http://xmlns.com/foaf/0.1/knows"> _:bob)?,
/// ];
/// let dataset = Dataset::from_iter(quads);
/// assert_eq!(dataset.len(), 2);
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// A literal cannot name a graph.
///
/// ```compile_fail
/// let mut document = lekton_rdf::Document::new();
/// let quad = lekton_rdf::quad!(&mut document; _:a <"http://xmlns.com/foaf/0.1/knows"> _:b "graph");
/// ```
#[macro_export]
macro_rules! quad {
    ($document:expr; $subject:literal $($rest:tt)*) => {
        $crate::__statement!(@literal_subject)
    };
    ($dictionary:expr, $scope:expr; $subject:literal $($rest:tt)*) => {
        $crate::__statement!(@literal_subject)
    };
    ($document:expr; $first:tt $second:tt $third:tt < $predicate:literal > $($rest:tt)+) => {{
        let __lekton_document: &mut $crate::Document = $document;
        $crate::__statement!(@split (__lekton_document) [$first $second $third < $predicate >] $($rest)+)
    }};
    ($dictionary:expr, $scope:expr; $first:tt $second:tt $third:tt < $predicate:literal > $($rest:tt)+) => {{
        let __lekton_dictionary: &mut $crate::Dictionary = $dictionary;
        let __lekton_scope: &mut $crate::BlankScope = $scope;
        $crate::__statement!(@split (__lekton_dictionary, __lekton_scope) [$first $second $third < $predicate >] $($rest)+)
    }};
}

/// The arms that [`triple!`](crate::triple) and [`quad!`](crate::quad) expand to. It is not part of the API.
///
/// The locals have a prefix, because a constant or a static of the caller with the name of a local would replace it in the
/// pattern.
#[doc(hidden)]
#[macro_export]
macro_rules! __statement {
    (@iri ($terms:expr $(, $scope:expr)?) $iri:literal) => {{
        const __LEKTON_IRI: &::core::primitive::str = $crate::__private::checked_iri($iri);
        $terms.iri(__LEKTON_IRI)
    }};
    (@blank ($document:expr) $label:ident) => {
        $document.blank(::core::stringify!($label))
    };
    (@blank ($dictionary:expr, $scope:expr) $label:ident) => {
        $dictionary.blank($scope, ::core::stringify!($label))
    };
    (@resource $terms:tt < $iri:literal >) => {
        $crate::__statement!(@iri $terms $iri)
    };
    (@resource $terms:tt _ : $label:ident) => {
        $crate::__statement!(@blank $terms $label)
    };
    (@object $terms:tt < $iri:literal >) => {
        $crate::__statement!(@iri $terms $iri)
    };
    (@object $terms:tt _ : $label:ident) => {
        $crate::__statement!(@blank $terms $label)
    };
    (@object ($terms:expr $(, $scope:expr)?) $lexical:literal) => {
        $terms.literal($lexical, $crate::vocab::xsd::STRING)
    };
    (@object ($terms:expr $(, $scope:expr)?) $lexical:literal ^ ^ < $datatype:literal >) => {
        match $crate::__statement!(@iri ($terms) $datatype) {
            ::core::result::Result::Ok(__lekton_datatype) => $terms.literal($lexical, __lekton_datatype),
            ::core::result::Result::Err(__lekton_error) => ::core::result::Result::Err(__lekton_error),
        }
    };
    (@object ($terms:expr $(, $scope:expr)?) $lexical:literal @ $language:ident $(- $subtag:tt)*) => {
        match $crate::LanguageTag::new(::core::concat!(::core::stringify!($language) $(, "-", ::core::stringify!($subtag))*)) {
            ::core::result::Result::Ok(__lekton_language) => $terms.lang_literal($lexical, __lekton_language),
            ::core::result::Result::Err(__lekton_error) => ::core::result::Result::Err(__lekton_error),
        }
    };
    (@literal_subject) => {
        ::core::compile_error!("a literal cannot be the subject of a statement")
    };
    (@triple $terms:tt $subject:literal $($rest:tt)*) => {
        $crate::__statement!(@literal_subject)
    };
    (@triple $terms:tt $first:tt $second:tt $third:tt < $predicate:literal > $($object:tt)+) => {
        $crate::__private::triple(
            $crate::__statement!(@resource $terms $first $second $third),
            $crate::__statement!(@iri $terms $predicate),
            $crate::__statement!(@object $terms $($object)+),
        )
    };
    (@graph $terms:tt) => {
        ::core::option::Option::None
    };
    (@graph $terms:tt $($graph:tt)+) => {
        ::core::option::Option::Some($crate::__statement!(@resource $terms $($graph)+))
    };
    (@split $terms:tt [$($head:tt)+] < $object:literal > $($graph:tt)*) => {
        $crate::__statement!(@quad $terms [$($head)+ < $object >] [$($graph)*])
    };
    (@split $terms:tt [$($head:tt)+] _ : $object:ident $($graph:tt)*) => {
        $crate::__statement!(@quad $terms [$($head)+ _ : $object] [$($graph)*])
    };
    (@split $terms:tt [$($head:tt)+] $lexical:literal ^ ^ < $datatype:literal > $($graph:tt)*) => {
        $crate::__statement!(@quad $terms [$($head)+ $lexical ^ ^ < $datatype >] [$($graph)*])
    };
    (@split $terms:tt [$($head:tt)+] $lexical:literal @ $language:ident $(- $subtag:tt)* $(< $graph:literal >)? $(_ : $label:ident)?) => {
        $crate::__statement!(@quad $terms [$($head)+ $lexical @ $language $(- $subtag)*] [$(< $graph >)? $(_ : $label)?])
    };
    (@split $terms:tt [$($head:tt)+] $lexical:literal $($graph:tt)*) => {
        $crate::__statement!(@quad $terms [$($head)+ $lexical] [$($graph)*])
    };
    (@quad $terms:tt [$($triple:tt)+] [$($graph:tt)*]) => {
        $crate::__private::quad($crate::__statement!(@triple $terms $($triple)+), $crate::__statement!(@graph $terms $($graph)*))
    };
}
