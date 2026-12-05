// Each intent moves the look it concerns, and asks the host only where a
// host has to act.

use systemprompt_ui_sections::artifact::{
    ArtifactIntent, ArtifactRequest, Load, SortDir, Submit, Value, dispatch, enter,
};

use super::{Fake, form, holding, id, table};

#[test]
fn entering_a_conversation_resets_another_and_reads_its_bodies() {
    let mut fake = holding("a", table());
    enter(&mut fake, id("other"));
    assert_eq!(fake.state.count(), 0);
    assert_eq!(fake.state.load, Load::Loading);
    assert_eq!(
        fake.asked,
        [
            ArtifactRequest::Read(id("other")),
            ArtifactRequest::ReadKept(id("other"))
        ]
    );
}

#[test]
fn toggle_sort_and_filter_move_the_look_and_ask_nothing() {
    let mut fake = holding("a", table());
    dispatch(&mut fake, ArtifactIntent::Toggle(id("a")));
    dispatch(
        &mut fake,
        ArtifactIntent::SortBy {
            id: id("a"),
            column: "revenue".into(),
        },
    );
    dispatch(
        &mut fake,
        ArtifactIntent::SortBy {
            id: id("a"),
            column: "revenue".into(),
        },
    );
    dispatch(
        &mut fake,
        ArtifactIntent::Filter {
            id: id("a"),
            text: "eu".into(),
        },
    );
    let look = &fake
        .state
        .get(&id("a"))
        .map(|a| a.look.clone())
        .unwrap_or_default();
    assert!(look.expanded);
    assert_eq!(look.sort.as_ref().map(|s| s.dir), Some(SortDir::Descending));
    assert_eq!(look.filter, "eu");
    dispatch(&mut fake, ArtifactIntent::ClearFilter(id("a")));
    assert!(
        fake.state
            .get(&id("a"))
            .is_some_and(|a| a.look.filter.is_empty())
    );
    assert_eq!(fake.asked.len(), 0);
}

#[test]
fn copy_asks_for_the_shown_rows_as_text() {
    let mut fake = holding("a", table());
    dispatch(
        &mut fake,
        ArtifactIntent::Filter {
            id: id("a"),
            text: "apac".into(),
        },
    );
    dispatch(&mut fake, ArtifactIntent::Copy(id("a")));
    assert_eq!(
        fake.asked,
        [ArtifactRequest::Copy {
            id: id("a"),
            text: "REGION\tREVENUE\nAPAC\t".into()
        }]
    );
}

#[test]
fn a_form_with_a_required_field_missing_sends_nothing() {
    let mut fake = holding("f", form(&["name", "note"]));
    dispatch(
        &mut fake,
        ArtifactIntent::SetField {
            id: id("f"),
            key: "note".into(),
            value: Value::Text("hi".into()),
        },
    );
    dispatch(&mut fake, ArtifactIntent::Submit(id("f")));
    assert_eq!(fake.asked.len(), 0);
    assert_eq!(
        fake.state.get(&id("f")).map(|a| a.look.submit),
        Some(Submit::Idle)
    );
}

#[test]
fn a_filled_form_sends_once_while_it_is_sending() {
    let mut fake = holding("f", form(&["name"]));
    let value = Value::Text("Ada".into());
    dispatch(
        &mut fake,
        ArtifactIntent::SetField {
            id: id("f"),
            key: "name".into(),
            value: Value::Text("A".into()),
        },
    );
    dispatch(
        &mut fake,
        ArtifactIntent::SetField {
            id: id("f"),
            key: "name".into(),
            value: value.clone(),
        },
    );
    dispatch(&mut fake, ArtifactIntent::Submit(id("f")));
    dispatch(&mut fake, ArtifactIntent::Submit(id("f")));
    let values = vec![("name".to_owned(), value)];
    assert_eq!(
        fake.asked,
        [ArtifactRequest::Submit {
            id: id("f"),
            version: 1,
            values
        }]
    );
    assert_eq!(
        fake.state.get(&id("f")).map(|a| a.look.submit),
        Some(Submit::Sending)
    );
}

#[test]
fn the_list_opens_and_a_row_from_it_reveals_its_artifact() {
    let mut fake = holding("a", table());
    dispatch(&mut fake, ArtifactIntent::ToggleList);
    assert!(fake.state.list_open);
    dispatch(&mut fake, ArtifactIntent::ShowFromList(id("a")));
    assert!(!fake.state.list_open);
    assert!(fake.state.get(&id("a")).is_some_and(|a| a.look.expanded));
    assert_eq!(fake.asked, [ArtifactRequest::Reveal(id("a"))]);
    dispatch(&mut fake, ArtifactIntent::OpenInPane(id("a")));
    assert_eq!(
        fake.asked.last(),
        Some(&ArtifactRequest::OpenInPane(id("a")))
    );
}

#[test]
fn retry_reads_the_conversation_again() {
    let mut fake = Fake::default();
    fake.state.reset(Some(id("chat")));
    dispatch(&mut fake, ArtifactIntent::Retry);
    assert_eq!(fake.asked, [ArtifactRequest::Read(id("chat"))]);
}
