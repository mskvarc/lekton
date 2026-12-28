//! The source text of the module that finds a built-in IRI by its text and by its index.

use crate::{SourceFile, vocabulary::Vocabulary};
use std::iter;

/// The number of slots, one for each value of the 12 highest bits of a product.
///
/// 256 IRIs, which is as many as indexes exist, get a slot each under about one pair of multipliers in 3,000.
const SLOT_COUNT: usize = 4096;

/// The number of pairs of multipliers that are tried. If none of them serves, two IRIs cannot be told apart.
const ATTEMPTS: usize = 100_000;

/// The longest line of numbers that `rustfmt` leaves as it is.
const LINE_WIDTH: usize = 159;

/// The file with the text of every built-in IRI, or `None` if two of them cannot be told apart.
pub(crate) fn source_file(vocabularies: &[&Vocabulary]) -> Option<SourceFile> {
    let iris = iris(vocabularies);
    let (multipliers, slots) = table(&iris)?;
    Some(SourceFile {
        name: String::from("table.rs"),
        text: render(&iris, multipliers, &slots),
    })
}

/// The built-in IRIs in the order of their indexes.
fn iris(vocabularies: &[&Vocabulary]) -> Vec<String> {
    let mut indexed: Vec<(u8, String)> = vocabularies
        .iter()
        .flat_map(|vocabulary| {
            vocabulary
                .terms
                .iter()
                .map(|term| (term.index, format!("{}{}", vocabulary.namespace, term.local)))
        })
        .collect();
    indexed.sort_unstable();
    indexed.into_iter().map(|(_, iri)| iri).collect()
}

/// The first pair of multipliers that gives each IRI a slot of its own, with the index of the IRI of each slot.
///
/// There is none if two IRIs have the same last 32 bytes, or if one is shorter than that.
fn table(iris: &[String]) -> Option<([u128; 2], Vec<u8>)> {
    multipliers().take(ATTEMPTS).find_map(|pair| Some((pair, slots(iris, pair)?)))
}

/// Pairs of odd numbers in a fixed order that looks random, from the generator `SplitMix64`.
fn multipliers() -> impl Iterator<Item = [u128; 2]> {
    let mut state = 0_u64;
    let mut word = move || {
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mixed = (state ^ (state >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^ (mixed >> 31)
    };
    let mut number = move || (u128::from(word()) << 64) | u128::from(word()) | 1;
    iter::repeat_with(move || [number(), number()])
}

/// The index of the IRI of each slot, or `None` if two IRIs share one under these multipliers. A slot without an IRI
/// holds 0.
fn slots(iris: &[String], multipliers: [u128; 2]) -> Option<Vec<u8>> {
    let mut slots: Vec<Option<u8>> = vec![None; SLOT_COUNT];
    for (index, iri) in iris.iter().enumerate() {
        let entry = slots.get_mut(slot(iri, multipliers)?)?;
        if entry.replace(u8::try_from(index).ok()?).is_some() {
            return None;
        }
    }
    Some(slots.into_iter().map(Option::unwrap_or_default).collect())
}

/// The 12 highest bits of a sum of two products. The factors are the first multiplier and the first half of the last 32
/// bytes of an IRI, read as a little-endian number, and the second multiplier and the second half.
fn slot(iri: &str, [first, second]: [u128; 2]) -> Option<usize> {
    let end = iri.as_bytes().last_chunk::<32>()?;
    let front = u128::from_le_bytes(*end.first_chunk()?).wrapping_mul(first);
    let back = u128::from_le_bytes(*end.last_chunk()?).wrapping_mul(second);
    usize::try_from(front.wrapping_add(back) >> (u128::BITS - SLOT_COUNT.ilog2())).ok()
}

/// The text of the module.
fn render(iris: &[String], [first, second]: [u128; 2], slots: &[u8]) -> String {
    let count = iris.len();
    let iris: Vec<String> = iris.iter().map(|iri| format!("    \"{iri}\",\n")).collect();
    format!(
        "//! The built-in IRIs, written by `lekton-vocab-generator`.

/// The text of each built-in IRI at its index.
pub(crate) static IRIS: [&str; {count}] = [
{}];

/// Give each built-in IRI a slot of its own. The slot is in the 12 highest bits of the sum of two products. The factors are
/// the first of these numbers and the first half of the last 32 bytes of the IRI, read as a little-endian number, and the
/// second of these numbers and the second half.
pub(crate) const MULTIPLIERS: [u128; 2] = [{}, {}];

/// The index of the IRI of each slot. A slot without an IRI holds 0, so what a slot holds has to be compared.
pub(crate) static SLOTS: [u8; {SLOT_COUNT}] = [
{}];
",
        iris.concat(),
        grouped(first),
        grouped(second),
        numbers(slots)
    )
}

/// A number in hexadecimal, with its digits in groups of four.
fn grouped(number: u128) -> String {
    let groups: Vec<String> = (0..u128::BITS / 16)
        .rev()
        .map(|group| format!("{:04X}", (number >> (16 * group)) & 0xFFFF))
        .collect();
    format!("0x{}", groups.join("_"))
}

/// Lines of numbers, each as long as `rustfmt` makes it.
fn numbers(numbers: &[u8]) -> String {
    let mut lines = vec![String::from("   ")];
    for number in numbers {
        let entry = format!(" {number},");
        match lines.last_mut() {
            Some(line) if line.len() + entry.len() <= LINE_WIDTH => line.push_str(&entry),
            Some(_) | None => lines.push(format!("   {entry}")),
        }
    }
    lines.join("\n") + "\n"
}

#[cfg(test)]
mod tests;
