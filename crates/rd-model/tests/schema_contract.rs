//! The published schema is the contract (ADR-0001), so it is checked in — and this test is what
//! keeps the checked-in file honest about the types it claims to describe.

#[test]
fn the_published_schema_matches_the_types() {
    let published = include_str!("../../../docs/schema/analysis-document-0.1.0.json");
    assert_eq!(
        rd_model::json_schema(),
        published,
        "docs/schema/analysis-document-0.1.0.json is stale; regenerate it with \
         `cargo run -p rd-cli -- schema > docs/schema/analysis-document-0.1.0.json` — and if the \
         change is breaking, bump SCHEMA_VERSION and publish the new file alongside the old one"
    );
}

#[test]
fn the_schema_file_is_named_for_the_version_it_describes() {
    assert_eq!(rd_model::SCHEMA_VERSION, "0.1.0");
}
