//! The open fact's governing actions: Edit fields as typed inputs, and Erase
//! asked twice.

use systemprompt_screens::brain::Load;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Embedded;
use systemprompt_ui_components::theme::rune::{Cx, El, Env, Runtime, TextEdit};
use systemprompt_ui_tour::probe::{has, tokens};

use super::centre_tests::{CentreApp, HOST, fact, page};
use super::{
    BrainLayout, FactActs, FactBody, FactFieldKind, FactOpen, FieldInput, FieldsForm, KindField,
    fact_detail,
};
use crate::drive::When;
use crate::transcript::RowRef;

const ROOM: (f32, f32) = (420.0, 1200.0);

fn view(app: &CentreApp, _: &mut Cx<CentreApp>) -> El {
    let open = app.page().open.as_ref().expect("an open fact");
    fact_detail(
        tokens(Embedded::Systemprompt, false),
        open,
        SizeClass::Regular,
        HOST,
    )
}

fn open(acts: FactActs) -> FactOpen {
    FactOpen {
        id: RowRef("a".to_owned()),
        title: "client:acme".to_owned(),
        body: Load::Ready(FactBody {
            statement: "Acme pays net 30".to_owned(),
            source: "Entered by a person".to_owned(),
            entered: None,
            when: When {
                ago_ms: 60_000,
                absolute: "1 Jan 2026, 09:00".to_owned(),
            },
            fields: Vec::new(),
            timeline: Vec::new(),
        }),
        locale: Locale::En,
        why: Load::Idle,
        acts,
    }
}

fn drawn(acts: FactActs) -> Runtime<CentreApp> {
    let mut shown = page(BrainLayout::List);
    shown.open = Some(open(acts));
    let mut rt = Runtime::new(CentreApp::of(shown), view, ROOM, Env::new(false, 2.0));
    rt.frame(0.0);
    rt
}

fn acts(governs: bool) -> FactActs {
    FactActs {
        row: Some(fact("a", "client:acme", &[], None)),
        can_erase: governs,
        can_edit: governs,
        ..FactActs::default()
    }
}

#[test]
fn governing_actions_show_only_to_who_governs_the_fact() {
    let rt = drawn(acts(false));
    assert!(!has(&rt, "act-erase"));
    assert!(!has(&rt, "act-edit"));
    let rt = drawn(acts(true));
    assert!(has(&rt, "act-erase"));
    assert!(has(&rt, "act-edit"));
}

#[test]
fn erase_is_asked_a_second_time_and_says_it_is_permanent() {
    let mut asked = acts(true);
    asked.erasing = true;
    let rt = drawn(asked);
    assert!(has(&rt, "erase-ask"));
    assert!(has(&rt, "erase-yes"));
    assert!(has(&rt, "erase-no"));
    assert!(!has(&rt, "act-erase"));
}

#[test]
fn edit_fields_draws_typed_inputs_with_names_read_only() {
    let field = |name: &str, kind: FactFieldKind, fixed: bool| {
        let mut input = FieldInput::of(
            &KindField {
                name: name.to_owned(),
                label: name.to_owned(),
                kind,
                required: true,
                fixed,
            },
            "x",
        );
        input.edit = TextEdit::new("x");
        input
    };
    let mut editing = acts(true);
    editing.editing = Some(FieldsForm {
        fields: vec![
            field("client", FactFieldKind::Entity, true),
            field("terms", FactFieldKind::Text, false),
            field("active", FactFieldKind::Bool, false),
        ],
        ..FieldsForm::default()
    });
    let rt = drawn(editing);
    for key in [
        "edit-fields",
        "edit-field-client",
        "edit-field-terms",
        "edit-field-active",
        "edit-save",
        "edit-cancel",
    ] {
        assert!(has(&rt, key), "no {key}");
    }
}
