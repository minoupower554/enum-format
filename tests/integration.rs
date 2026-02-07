use trybuild::TestCases;

#[test]
fn test_format_compiles() {
    let t = TestCases::new();
    //t.pass("tests/fixtures/format_no_overwrite_success.rs");
    t.pass("tests/fixtures/format_gimme_dopamine.rs");
}