//! The artifact table's rows on hand-built panes: each applies to its kind
//! only, a submit checks the fields, and a clear empties the focused field.

use systemprompt_ui_components::form::FormDraft;
use systemprompt_ui_components::theme::rune::Chord;

use super::super::model::{
    ArtifactBody, ArtifactView, Cell, FieldKind, FormField, FormSubmission, FormValue,
};
use super::{ArtifactIntent, ArtifactPane, artifact_bindings};

fn field(key: &str, kind: FieldKind, required: bool) -> FormField {
    FormField {
        key: key.to_owned(),
        label: key.to_owned(),
        kind,
        required,
        placeholder: None,
    }
}

fn view(body: ArtifactBody) -> ArtifactView {
    ArtifactView {
        id: "art-1".to_owned(),
        title: "Trip".to_owned(),
        version: 2,
        body,
    }
}

fn form() -> ArtifactView {
    view(ArtifactBody::Form {
        fields: vec![
            field("city", FieldKind::Text, true),
            field(
                "mode",
                FieldKind::Select {
                    options: vec!["Train".to_owned()],
                },
                false,
            ),
        ],
        submit_label: None,
    })
}

fn table() -> ArtifactView {
    view(ArtifactBody::Table {
        columns: Vec::new(),
        rows: Vec::new(),
    })
}

fn pane<'a>(
    view: &'a ArtifactView,
    draft: &'a mut FormDraft,
    focused: Option<&str>,
) -> ArtifactPane<'a> {
    ArtifactPane {
        view,
        draft,
        focused_field: focused.map(str::to_owned),
    }
}

#[test]
fn every_row_is_a_chord_the_keymap_parses() {
    for row in artifact_bindings() {
        assert!(Chord::parse(row.keys).is_ok(), "{} parses", row.keys);
    }
}

#[test]
fn copy_applies_to_a_table_only() {
    let (t, f) = (table(), form());
    let mut draft = FormDraft::default();
    assert_eq!(
        ArtifactIntent::copy_table(&mut pane(&t, &mut draft, None)),
        Some(ArtifactIntent::CopyTable)
    );
    assert_eq!(
        ArtifactIntent::copy_table(&mut pane(&f, &mut draft, None)),
        None
    );
}

#[test]
fn a_submit_by_key_sends_the_typed_values_or_records_what_is_missing() {
    let f = form();
    let mut draft = FormDraft::default();
    assert_eq!(
        ArtifactIntent::submit(&mut pane(&f, &mut draft, None)),
        None
    );
    assert!(draft.error("city").is_some(), "the required field says so");
    draft.set_text("city", "Lisbon");
    assert_eq!(
        ArtifactIntent::submit(&mut pane(&f, &mut draft, None)),
        Some(ArtifactIntent::Submit(FormSubmission {
            artifact_id: "art-1".to_owned(),
            version: 2,
            values: vec![
                FormValue {
                    key: "city".to_owned(),
                    value: Cell::Text("Lisbon".to_owned()),
                },
                FormValue {
                    key: "mode".to_owned(),
                    value: Cell::Empty,
                },
            ],
        }))
    );
    let t = table();
    assert_eq!(
        ArtifactIntent::submit(&mut pane(&t, &mut draft, None)),
        None
    );
}

#[test]
fn a_clear_by_key_empties_the_focused_typed_field_only() {
    let f = form();
    let mut draft = FormDraft::default();
    draft.set_text("city", "Lisbon");
    assert_eq!(
        ArtifactIntent::edit_field(&mut pane(&f, &mut draft, None)),
        None
    );
    assert_eq!(
        ArtifactIntent::edit_field(&mut pane(&f, &mut draft, Some("mode"))),
        None,
        "a choice changes by its own control"
    );
    assert_eq!(
        ArtifactIntent::edit_field(&mut pane(&f, &mut draft, Some("city"))),
        Some(ArtifactIntent::EditField {
            key: "city".to_owned(),
            value: Cell::Empty,
        })
    );
    assert_eq!(
        draft.edit("city").map(|e| e.text.clone()),
        Some(String::new())
    );
}
