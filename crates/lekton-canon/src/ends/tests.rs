//! Which part of a buffer a stretch is.

use crate::ends::Ends;

#[test]
fn a_stretch_starts_where_the_one_before_it_ends() {
    let mut ends = Ends::with_capacity(3);
    assert_eq!(ends.range(0), None);
    for end in [2, 2, 5] {
        ends.push(end);
    }
    let ranges = [0, 1, 2, 3].map(|place| ends.range(place));
    assert_eq!(ranges, [Some(0..2), Some(2..2), Some(2..5), None]);
}
