mod enums;
mod structs;
mod tuple_structs;

#[test]
fn expansion() {
    macrotest::expand_without_refresh("tests/*/ok/*/source.rs");
}

#[test]
fn error_messages() {
    let test_cases = trybuild::TestCases::new();
    test_cases.compile_fail("tests/*/error/*.rs");
}
