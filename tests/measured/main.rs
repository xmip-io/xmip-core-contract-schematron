//! The module's timing program (`doc/governance/rust-style.md` section
//! 5c): Schematron rules held to a time. A plain `cargo test` leaves it
//! out; the landing runs it after every other test of the module, alone,
//! one test at a time (`cargo test --test measured --all-features --
//! --test-threads=1`), so what is measured is Xmip's work and not its
//! neighbors':
//!
//! - rules compiled once read and check a document of 200 nodes in under
//!   five milliseconds.

use contract::ValidationIssue;
use xmip_core_contract_schematron::rules::Rules;

#[test]
fn a_document_of_two_hundred_nodes_is_checked_in_under_five_milliseconds() {
    let text = r#"<schema xmlns="http://purl.oclc.org/dsdl/schematron">
  <pattern><rule context="item"><assert test="@id">an id</assert></rule></pattern>
</schema>"#;
    let rules = Rules::parse(text, None).expect("the rules should parse");
    let items = "<item id='1'/>".repeat(200);
    let document = format!("<r>{items}</r>");
    // Each check timed, the fastest of five (`xcore::latency::spread`). It
    // waits on no wake, so no plain wake is measured beside it. Until
    // 2026-11-15 the hundred were timed together.
    let each = Vec::from_fn(100, |_| {
        let started = std::time::Instant::now();
        let issues = rules
            .check(
                &codec::xml::model::sent(&document).expect("the document should be well-formed"),
                &document,
            )
            .expect("the rules should evaluate over the document");
        let took = started.elapsed();
        assert_eq!(issues, [] as [ValidationIssue; 0]);
        took
    });
    let each = xcore::latency::spread("a document of 200 nodes checked", each);
    assert!(
        each.fastest_of_five < std::time::Duration::from_millis(5),
        "{each:?} a document"
    );
}
