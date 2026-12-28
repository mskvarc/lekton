//! Reading a whole text.

#[cfg(feature = "std")]
use crate::parts::{part_count, read_parts};
use crate::{
    Options,
    ParseError,
    Statements,
    Syntax,
    cursor::Cursor,
    error::{Fault, defect::Defect},
};
use alloc::vec::Vec;
use lekton_rdf::{BlankScope, Dataset, Dictionary, Document, Indexes, Quad};
#[cfg(feature = "std")]
use std::thread::available_parallelism;

/// The number of bytes from which on a text is worth giving back the free room that its terms leave. The terms of a shorter one
/// leave little, and moving them would take a noticeable part of the time for reading it.
const LARGE_TEXT: usize = 1 << 16;

/// Reads N-Quads or N-Triples into a document.
///
/// The labels that the text gives its blank nodes are in [`Document::blank_scope`].
///
/// With the feature `std`, a text of 16 MiB or more is read with up to 8 threads, the calling one included, as far as the
/// system has processors for them. They end before the call returns, and the result is the same as with one thread. Each of
/// them first keeps the terms of its part for itself, so reading needs more memory than with one thread.
/// [`Options::max_threads`] sets a lower limit, and [`statements`](crate::statements) always reads on the calling thread.
/// The length and the number of threads can change in any release, and the limit of the options is kept.
///
/// ```
/// use lekton_rdf::Document;
/// use std::{fs, path::Path};
///
/// fn load(path: &Path) -> anyhow::Result<Document> {
///     let text = fs::read_to_string(path)?;
///     Ok(lekton_nquads::parse(&text)?)
/// }
/// ```
///
/// # Errors
///
/// The text is not RDF 1.1 N-Quads, or it holds more terms than a dictionary has room for. The error says where.
pub fn parse(text: &str) -> Result<Document, ParseError> {
    Options::new().parse(text)
}

/// Reads N-Quads or N-Triples into a dataset of its own, whose terms go into a dictionary that other datasets can share.
///
/// The blank nodes of the text become new nodes of the dictionary, so texts that use the same labels stay apart. The labels
/// themselves are not kept. [`statements`](crate::statements) gives them back, through
/// [`into_blank_scope`](crate::Statements::into_blank_scope).
///
/// A text of 16 MiB or more is read with several threads and more memory, as [`parse`] describes.
///
/// ```
/// use lekton_rdf::Dictionary;
///
/// let mut dictionary = Dictionary::new();
/// let first = lekton_nquads::parse_into(
///     "_:a <http://xmlns.com/foaf/0.1/knows> _:b .",
///     &mut dictionary,
/// )?;
/// let second = lekton_nquads::parse_into(
///     "_:a <http://xmlns.com/foaf/0.1/knows> _:c .",
///     &mut dictionary,
/// )?;
/// print!("{}{}", first.view(&dictionary), second.view(&dictionary));
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// # Errors
///
/// The text is not RDF 1.1 N-Quads, or the dictionary is full. The error says where. Terms from before that place stay
/// in the dictionary. If it is full and several threads read the text, terms from behind that place can be in it too.
pub fn parse_into(text: &str, dictionary: &mut Dictionary) -> Result<Dataset, ParseError> {
    Options::new().parse_into(text, dictionary)
}

/// Reads a text into a document whose dataset keeps these orders.
pub(crate) fn read_document(text: &str, syntax: Syntax, indexes: Indexes, max_threads: usize) -> Result<Document, ParseError> {
    let (mut dictionary, mut labels) = (Dictionary::new(), BlankScope::new());
    let quads = read_quads(text, syntax, max_threads, &mut dictionary, &mut labels)?;
    // The dictionary gave every id, so it knows them all and this never fails.
    let refuse = |error| ParseError::new(text, Fault::new(Defect::Term(error), 0..text.len()));
    let mut document = Document::from_parts(dictionary, Dataset::with_indexes(indexes), labels).map_err(refuse)?;
    if text.len() >= LARGE_TEXT {
        // The dataset is still empty. Filling it at once leaves no free room to give back.
        document.shrink_to_fit();
    }
    document.insert_all(quads).map_err(refuse)?;
    Ok(document)
}

/// Reads a text into a dataset that keeps these orders and whose terms go into `dictionary`.
pub(crate) fn read_dataset(text: &str, syntax: Syntax, indexes: Indexes, max_threads: usize, dictionary: &mut Dictionary) -> Result<Dataset, ParseError> {
    let mut dataset = Dataset::with_indexes(indexes);
    dataset.extend(read_quads(text, syntax, max_threads, dictionary, &mut BlankScope::new())?);
    Ok(dataset)
}

/// The quads of every statement. They are added to a dataset together, which is faster than one by one.
#[cfg(feature = "std")]
fn read_quads(text: &str, syntax: Syntax, max_threads: usize, dictionary: &mut Dictionary, labels: &mut BlankScope) -> Result<Vec<Quad>, ParseError> {
    let count = part_count(text.len(), max_threads);
    if count > 1 {
        // The system is only asked here, because that takes longer than reading a short text.
        let threads = available_parallelism().map_or(1, usize::from);
        return read_parts(text, syntax, count.min(threads), dictionary, labels);
    }
    Statements::read_all(Cursor::new(text), syntax, dictionary, labels)
}

/// The quads of every statement. Without `std` there is only the calling thread, so there is nothing to limit.
#[cfg(not(feature = "std"))]
fn read_quads(text: &str, syntax: Syntax, _max_threads: usize, dictionary: &mut Dictionary, labels: &mut BlankScope) -> Result<Vec<Quad>, ParseError> {
    Statements::read_all(Cursor::new(text), syntax, dictionary, labels)
}
