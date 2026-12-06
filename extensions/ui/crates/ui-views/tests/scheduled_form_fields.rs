// The routine form's options, ported from DynWork's editor, fields and
// farm tests: the folder a local task needs, "Do not ask" and its warning,
// connectors and variables checked row by row, Large gated by the cloud,
// retry bounds, and a backend's fields shown, hidden and checked from data.

use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::scheduled::form::{
    BackendField, CloudSize, FieldChoice, FieldKind, FieldValue, FolderAsk, FormChoices,
    FormLocation, FormProblem, OptionChoices, OptionField, OptionIntent as O, OptionProblem,
    Permission, RoutineForm, RoutineFormField, RoutineFormIntent as I, RoutineFormRequest,
    problems,
};

use crate::scheduled_form_support::{app, choices, now, view};
use crate::views_support::{REGULAR, has, run};

fn served(options: OptionChoices) -> RoutineForm {
    let lent = FormChoices {
        options: OptionChoices {
            served: true,
            folder: true,
            connectors_max: 2,
            variables_max: 2,
            secrets: vec!["github".to_owned()],
            ..options
        },
        ..choices()
    };
    let mut form = RoutineForm::create(lent, "Europe/Amsterdam", now(), 5);
    form.name = TextEdit::new("Nightly triage");
    form.prompt = TextEdit::new("Triage the new issues.");
    form
}

fn option(form: &RoutineForm, field: OptionField) -> Vec<OptionProblem> {
    problems(form)
        .into_iter()
        .filter_map(|(f, p)| match (f, p) {
            (RoutineFormField::Option(at), FormProblem::Option(p)) if at == field => Some(p),
            _ => None,
        })
        .collect()
}

fn send(form: &mut RoutineForm, intent: O) {
    drop(form.update(I::Option(intent)));
}

#[test]
fn a_local_task_needs_its_folder_where_the_host_can_choose_one() {
    let mut form = served(OptionChoices::default());
    assert_eq!(
        option(&form, OptionField::Folder),
        vec![OptionProblem::FolderRequired]
    );
    send(&mut form, O::ChooseFolder);
    assert_eq!(form.options.folder_ask, FolderAsk::Wanted);
    send(&mut form, O::FolderChosen(None));
    assert_eq!(form.options.folder, None);
    send(&mut form, O::FolderChosen(Some("/work/repo".to_owned())));
    assert_eq!(option(&form, OptionField::Folder).len(), 0);
    assert_eq!(form.draft().options.folder.as_deref(), Some("/work/repo"));
    form.location = FormLocation::Cloud;
    assert_eq!(form.draft().options.folder, None);
}

#[test]
fn a_host_that_cannot_choose_a_folder_neither_asks_nor_requires_one() {
    let mut form = served(OptionChoices::default());
    form.choices.options.folder = false;
    send(&mut form, O::ChooseFolder);
    assert_eq!(form.options.folder_ask, FolderAsk::Idle);
    assert_eq!(option(&form, OptionField::Folder).len(), 0);
}

#[test]
fn do_not_ask_is_saved_and_warned_of() {
    let mut form = served(OptionChoices::default());
    send(&mut form, O::FolderChosen(Some("/work".to_owned())));
    assert!(!form.unattended());
    send(&mut form, O::SetPermission(Permission::Bypass));
    assert!(form.unattended());
    assert!(form.dirty());
    let Some(RoutineFormRequest::Save(draft)) = form.update(I::Save) else {
        panic!("a valid form saves");
    };
    assert_eq!(draft.options.permission, Permission::Bypass);
}

#[test]
fn connectors_are_checked_row_by_row_and_capped() {
    let mut form = served(OptionChoices::default());
    send(&mut form, O::AddConnector);
    form.options.connectors[0].url = TextEdit::new("https://mcp.example.com");
    assert_eq!(
        option(&form, OptionField::Connectors),
        vec![OptionProblem::ConnectorName]
    );
    form.options.connectors[0].name = TextEdit::new("linear");
    assert_eq!(
        option(&form, OptionField::Connectors),
        vec![OptionProblem::ConnectorSecret]
    );
    send(&mut form, O::ConnectorSecret(0, Some("github".to_owned())));
    assert_eq!(option(&form, OptionField::Connectors).len(), 0);
    form.options.connectors[0].url = TextEdit::new("http://plain");
    assert_eq!(
        option(&form, OptionField::Connectors),
        vec![OptionProblem::ConnectorUrl]
    );
    form.options.connectors[0].url = TextEdit::new("https://mcp.example.com");
    send(&mut form, O::AddConnector);
    form.options.connectors[1].name = TextEdit::new("linear");
    send(&mut form, O::ConnectorSecret(1, Some("github".to_owned())));
    assert_eq!(
        option(&form, OptionField::Connectors),
        vec![OptionProblem::ConnectorsRepeated(vec!["linear".to_owned()])]
    );
    send(&mut form, O::AddConnector);
    assert_eq!(form.options.connectors.len(), 2);
    send(&mut form, O::RemoveConnector(1));
    assert_eq!(form.draft().options.connectors.len(), 1);
}

#[test]
fn a_variable_is_named_as_the_shell_takes_it_and_needs_a_secret() {
    let mut form = served(OptionChoices::default());
    send(&mut form, O::AddVariable);
    form.options.variables[0].name = TextEdit::new("api-token");
    assert_eq!(
        option(&form, OptionField::Variables),
        vec![OptionProblem::VariableName]
    );
    form.options.variables[0].name = TextEdit::new("API_TOKEN");
    assert_eq!(
        option(&form, OptionField::Variables),
        vec![OptionProblem::VariableSecret]
    );
    send(&mut form, O::VariableSecret(0, Some("github".to_owned())));
    assert_eq!(option(&form, OptionField::Variables).len(), 0);
    assert_eq!(
        form.draft().options.variables,
        vec![("API_TOKEN".to_owned(), "github".to_owned())]
    );
}

#[test]
fn large_is_taken_only_where_the_cloud_offers_it() {
    let mut form = served(OptionChoices::default());
    form.location = FormLocation::Cloud;
    send(&mut form, O::SetSize(CloudSize::Large));
    assert_eq!(form.options.size, CloudSize::Standard);
    form.choices.options.large = true;
    send(&mut form, O::SetSize(CloudSize::Large));
    assert_eq!(form.draft().options.size, CloudSize::Large);
    form.choices.options.large = false;
    assert_eq!(
        option(&form, OptionField::Size),
        vec![OptionProblem::SizeUnavailable]
    );
}

#[test]
fn a_repository_is_an_https_address_with_its_ref() {
    let mut form = served(OptionChoices::default());
    form.location = FormLocation::Cloud;
    form.options.repository = TextEdit::new("git@github.com:team/repo");
    assert_eq!(
        option(&form, OptionField::Repository),
        vec![OptionProblem::RepositoryHttps]
    );
    form.options.repository = TextEdit::new("https://github.com/team/repo");
    assert_eq!(option(&form, OptionField::Repository).len(), 0);
    assert_eq!(form.draft().options.branch.as_deref(), Some("main"));
}

fn field(key: &str, kind: FieldKind) -> BackendField {
    BackendField {
        key: key.to_owned(),
        section: "limits".to_owned(),
        label: key.to_owned(),
        kind,
        ..BackendField::default()
    }
}

fn declared() -> Vec<BackendField> {
    vec![
        BackendField {
            default: Some(FieldValue::On(false)),
            ..field("capped", FieldKind::Toggle)
        },
        BackendField {
            required: true,
            when: Some(("capped".to_owned(), FieldValue::On(true))),
            ..field("budget", FieldKind::Text)
        },
        BackendField {
            section: "advanced".to_owned(),
            default: Some(FieldValue::Text("standard".to_owned())),
            choices: vec![
                FieldChoice {
                    value: "standard".to_owned(),
                    label: "Standard".to_owned(),
                    unavailable: None,
                },
                FieldChoice {
                    value: "large".to_owned(),
                    label: "Large".to_owned(),
                    unavailable: Some("Not on your Cloud yet.".to_owned()),
                },
            ],
            ..field("profile", FieldKind::Select)
        },
    ]
}

#[test]
fn a_backend_field_is_shown_and_checked_only_while_its_when_holds() {
    let mut form = served(OptionChoices {
        fields: declared(),
        ..OptionChoices::default()
    });
    send(&mut form, O::FolderChosen(Some("/work".to_owned())));
    assert_eq!(option(&form, OptionField::Backend(1)).len(), 0);
    send(&mut form, O::ToggleField("capped".to_owned()));
    assert_eq!(
        option(&form, OptionField::Backend(1)),
        vec![OptionProblem::FieldRequired]
    );
    form.options
        .texts
        .insert("budget".to_owned(), TextEdit::new("5"));
    assert_eq!(option(&form, OptionField::Backend(1)).len(), 0);
    assert_eq!(
        form.draft().options.values.get("budget"),
        Some(&FieldValue::Text("5".to_owned()))
    );
    send(
        &mut form,
        O::SetField("profile".to_owned(), FieldValue::Text("large".to_owned())),
    );
    assert_eq!(
        option(&form, OptionField::Backend(2)),
        vec![OptionProblem::FieldUnavailable(
            "Not on your Cloud yet.".to_owned()
        )]
    );
}

#[test]
fn retry_is_tried_one_to_five_times_at_least_a_minute_apart() {
    let mut form = served(OptionChoices::default());
    send(&mut form, O::ToggleRetry);
    assert_eq!(option(&form, OptionField::Retry).len(), 0);
    form.options.attempts = TextEdit::new("6");
    assert_eq!(
        option(&form, OptionField::Retry),
        vec![OptionProblem::RetryAttempts]
    );
    form.options.attempts = TextEdit::new("0");
    assert_eq!(
        option(&form, OptionField::Retry),
        vec![OptionProblem::RetryAttempts]
    );
    form.options.attempts = TextEdit::new("2");
    form.options.minutes = TextEdit::new("0");
    assert_eq!(
        option(&form, OptionField::Retry),
        vec![OptionProblem::RetryMinutes]
    );
}

#[test]
fn the_options_are_drawn_and_a_host_that_saves_none_says_so() {
    let mut form = served(OptionChoices {
        fields: declared(),
        ..OptionChoices::default()
    });
    form.options.permission = Permission::Bypass;
    let rt = run(app(form, REGULAR_SIZE), view, REGULAR, false);
    for key in [
        "routine-folder-choose",
        "routine-permissions-chips",
        "routine-permissions-warning-problem",
        "routine-notify-chips",
        "routine-connectors-add",
        "routine-variables-add",
        "routine-retry-group",
        "routine-check",
        "routine-event-server",
        "routine-field-0-group",
        "routine-field-2-chips",
    ] {
        assert!(has(&rt, key), "{key} is drawn");
    }
    assert!(
        !has(&rt, "routine-field-1-group"),
        "a field its when hides is not drawn"
    );
    let bare = RoutineForm::create(choices(), "UTC", now(), 0);
    let rt = run(app(bare, REGULAR_SIZE), view, REGULAR, false);
    assert!(has(&rt, "routine-options-withheld"));
}

const REGULAR_SIZE: systemprompt_ui_views::frame::SizeClass =
    systemprompt_ui_views::frame::SizeClass::Regular;
