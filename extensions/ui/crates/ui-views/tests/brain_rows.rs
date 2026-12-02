// A fact row names its kind, where it came from in words and when: never
// its subject key or a source id, which stay in the fact's detail.

use systemprompt_ui_views::brain::{FactOrigin, fact_key, origin_words};
use systemprompt_ui_views::frame::SizeClass;

use crate::brain_host::{BrainApp, view};
use crate::library_support::{BRAND, REGULAR, find, run};

#[test]
fn a_fact_row_names_its_kind_and_source_and_not_its_subject_key() {
    let mut app = BrainApp::new(BRAND, false, SizeClass::Regular);
    if let systemprompt_screens::brain::Load::Ready(facts) = &mut app.page.facts {
        facts[0].subject = "project:harness-walk-bloat-1796169501".to_owned();
        facts[0].source = origin_words(&FactOrigin::Entered);
    }
    let rt = run(app, view, REGULAR, false);
    let row = find(&rt, &fact_key("f1"));
    let words = row.description.unwrap_or_default();
    assert!(words.contains("Decision"), "{words}");
    assert!(words.contains("Entered by hand"), "{words}");
    assert!(!words.contains("project:"), "{words}");
    let shown: Vec<String> = rt
        .elements()
        .into_iter()
        .filter(|e| e.path.starts_with(&row.path))
        .filter_map(|e| e.text)
        .collect();
    assert!(
        shown.iter().all(|line| !line.contains("project:")),
        "the subject key is drawn: {shown:?}"
    );
}

#[test]
fn every_origin_reads_as_words_without_ids() {
    let all = [
        (FactOrigin::Entered, "Entered by hand"),
        (FactOrigin::Session, "From a session"),
        (FactOrigin::Document, "From a document"),
        (FactOrigin::Comment, "From a comment"),
        (FactOrigin::Run, "From an agent run"),
        (FactOrigin::Aggregate, "Seen across sessions"),
        (
            FactOrigin::External("Salesforce".to_owned()),
            "From Salesforce",
        ),
    ];
    for (origin, want) in all {
        assert_eq!(origin_words(&origin), want);
    }
}
