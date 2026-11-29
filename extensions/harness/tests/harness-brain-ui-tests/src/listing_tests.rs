//! The fact filter: typed values and the listing query the shell builds
//! from it.

use systemprompt_harness::client::screen::brain::{FactFilter, PAGE_SIZE};
use systemprompt_harness_views::brain::reduce;
use systemprompt_models::brain::FactStatus;

use crate::TestResult;

#[test]
fn the_filter_parses_typed_values_and_builds_the_query() -> TestResult {
    assert_eq!(FactFilter::parse_kind("  ")?, None);
    assert_eq!(
        FactFilter::parse_kind("decision")?.map(|kind| kind.as_str().to_owned()),
        Some("decision".to_owned())
    );
    assert!(FactFilter::parse_kind("Not A Kind").is_err());
    let subject = FactFilter::parse_subject(" client:acme ")?.ok_or("present")?;
    assert_eq!(subject.to_string(), "client:acme");
    assert!(FactFilter::parse_subject("acme").is_err());

    let mut filter = FactFilter::default();
    assert!(filter.is_empty());
    filter.toggle_status(FactStatus::Stale);
    filter.toggle_status(FactStatus::Candidate);
    assert_eq!(filter.statuses, [FactStatus::Candidate, FactStatus::Stale]);
    filter.toggle_status(FactStatus::Stale);
    assert_eq!(filter.statuses, [FactStatus::Candidate]);

    let query = reduce::fact_query(&filter, Some("cursor-2".to_owned()));
    assert_eq!(query.limit, Some(PAGE_SIZE));
    assert_eq!(query.after.as_deref(), Some("cursor-2"));
    assert_eq!(query.statuses, [FactStatus::Candidate]);
    Ok(())
}
