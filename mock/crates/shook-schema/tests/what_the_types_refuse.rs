//! What the crate's types refuse to build, each a fixture that does not
//! compile.

#[test]
fn ui() {
    trybuild::TestCases::new().compile_fail("tests/ui/*_fail.rs");
}
