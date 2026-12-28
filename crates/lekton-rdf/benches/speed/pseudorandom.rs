//! Numbers that look random and are the same in every run.

/// A xorshift generator with 64 bits of state.
pub(crate) struct Generator(u64);

impl Generator {
    /// The generator that every input starts with.
    pub(crate) const fn new() -> Generator {
        Generator(0x9E37_79B9_7F4A_7C15)
    }

    /// The next number.
    pub(crate) const fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    /// One of the items, or `None` if there are none.
    pub(crate) fn pick<T: Copy>(&mut self, items: &[T]) -> Option<T> {
        let place = self.next().checked_rem(items.len() as u64)?;
        items.get(usize::try_from(place).ok()?).copied()
    }

    /// Puts the items into another order.
    pub(crate) fn shuffle<T>(&mut self, items: &mut [T]) {
        items.sort_by_cached_key(|_| self.next());
    }
}
