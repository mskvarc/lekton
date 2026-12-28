//! Statements in the source that do not compile.

use trybuild::TestCases;

#[test]
fn what_the_notation_does_not_allow_is_refused_by_the_compiler() {
    TestCases::new().compile_fail("tests/notation/*.rs");
}
