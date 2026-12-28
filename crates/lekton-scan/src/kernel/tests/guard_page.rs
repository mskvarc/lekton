//! Input that touches a page that cannot be read, so that a load past either end faults.

use crate::{
    comparison::every_set,
    kernel::tests::{Numbers, SEVERAL_BLOCKS, members_and_others},
};
use mmap_rs::{MmapMut, MmapNone, MmapOptions};
use std::vec::Vec;

/// A readable page between two that cannot be read.
struct GuardedPage {
    /// The page before the readable one.
    _before: MmapNone,
    /// The readable page.
    page: MmapMut,
    /// The page after the readable one.
    _after: MmapNone,
}

impl GuardedPage {
    /// Maps three pages and makes the outer two inaccessible.
    fn new() -> anyhow::Result<GuardedPage> {
        let size = MmapOptions::page_size();
        let mut before = MmapOptions::new(3 * size)?.map_mut()?;
        let mut page = before.split_off(size)?;
        let after = page.split_off(size)?;
        Ok(GuardedPage {
            _before: before.make_none().map_err(|(_, error)| error)?,
            page,
            _after: after.make_none().map_err(|(_, error)| error)?,
        })
    }
}

#[test]
fn no_back_end_reads_past_either_end_of_its_input() -> anyhow::Result<()> {
    let mut pages = GuardedPage::new()?;
    let page = pages.page.as_mut_slice();
    let mut numbers = Numbers(2);
    for comparison in every_set() {
        let (members, others) = members_and_others(&comparison);
        for length in 0..=2 * SEVERAL_BLOCKS {
            let mut input: Vec<u8> = (0..length).map(|_| numbers.pick(&others)).collect();
            for expected in [None, length.checked_sub(1)] {
                if let Some(last) = expected {
                    input[last] = numbers.pick(&members);
                }
                let end = page.len() - length;
                page[end..].copy_from_slice(&input);
                comparison.assert_finds(&page[end..], expected);
                page[..length].copy_from_slice(&input);
                comparison.assert_finds(&page[..length], expected);
            }
        }
    }
    Ok(())
}
