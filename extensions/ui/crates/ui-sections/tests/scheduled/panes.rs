// The form and the credentials pane as pages of the section.

use chrono::{DateTime, Utc};
use systemprompt_ui_components::theme::rune::TextEdit;
use systemprompt_ui_sections::scheduled::credentials::{
    CredentialHealth, CredentialKind, CredentialsIntent, CredentialsLoad, HeldCredential,
    credentials_dispatch,
};
use systemprompt_ui_sections::scheduled::form::{
    CloudFarm, FormChoices, FormLoad, RoutineForm, RoutineFormIntent, dispatch as form_dispatch,
};
use systemprompt_ui_sections::scheduled::{
    ScheduledAnswer as A, ScheduledAsked, ScheduledCapability, ScheduledIntent as I,
    ScheduledNoticeTitle, ScheduledPage, ScheduledProblem, ScheduledRequest as R,
};

use super::{Fake, at, ticket_of};

fn form() -> Box<RoutineForm> {
    let mut form = RoutineForm::create(
        FormChoices::default(),
        "UTC",
        DateTime::<Utc>::UNIX_EPOCH,
        0,
    );
    form.load = FormLoad::Ready;
    Box::new(form)
}

fn held(name: &str, managed: bool) -> HeldCredential {
    HeldCredential {
        id: at(name),
        name: name.to_owned(),
        kind: CredentialKind::Generic,
        health: CredentialHealth::Ready,
        managed,
        used_by: Vec::new(),
    }
}

// A form open on `editing`, filled so a save has nothing to fix.
fn composing(editing: Option<&str>) -> Fake {
    let mut fake = Fake::read(&["a"]);
    let asked = fake.hear(A::Compose {
        editing: editing.map(at),
        form: form(),
    });
    assert_eq!(asked, vec![R::Credentials]);
    if let Some(form) = fake.state.form.as_mut() {
        form.name = TextEdit::new("Morning digest");
        form.prompt = TextEdit::new("Summarise the inbox");
    }
    fake
}

fn press_form(fake: &mut Fake, intent: RoutineFormIntent) -> Vec<R> {
    form_dispatch(fake, intent);
    std::mem::take(&mut fake.asked)
}

fn press_pane(fake: &mut Fake, intent: CredentialsIntent) -> Vec<R> {
    credentials_dispatch(fake, intent);
    std::mem::take(&mut fake.asked)
}

#[test]
fn the_hosts_form_becomes_the_page() {
    let fake = composing(Some("a"));
    assert_eq!(fake.state.page, ScheduledPage::Form);
    assert_eq!(fake.state.editing, Some(at("a")));
    assert!(fake.state.form.is_some());
}

#[test]
fn a_save_goes_out_with_the_draft_and_its_answer_opens_the_routine() {
    let mut fake = composing(None);
    let asked = press_form(&mut fake, RoutineFormIntent::Save);
    assert!(
        matches!(&asked[..], [R::Save { editing: None, draft, .. }] if draft.name == "Morning digest")
    );
    let Some(ticket) = asked.first().and_then(ticket_of) else {
        return assert!(asked.first().and_then(ticket_of).is_some());
    };
    assert_eq!(fake.state.saving, Some(ticket));
    let heard = fake.hear(A::Saved {
        ticket,
        id: at("new"),
    });
    assert_eq!(heard, vec![R::Read]);
    assert_eq!(fake.state.page, ScheduledPage::Detail(at("new")));
    assert!(fake.state.form.is_none());
    assert_eq!(fake.state.saving, None);
}

#[test]
fn a_save_with_something_to_fix_asks_nothing() {
    let mut fake = composing(None);
    if let Some(form) = fake.state.form.as_mut() {
        form.name = TextEdit::default();
    }
    assert_eq!(press_form(&mut fake, RoutineFormIntent::Save), Vec::new());
    assert_eq!(fake.state.saving, None);
}

#[test]
fn a_refused_save_keeps_the_form_with_the_reason() {
    let mut fake = composing(Some("a"));
    let asked = press_form(&mut fake, RoutineFormIntent::Save);
    assert!(matches!(&asked[..], [R::Save { editing: Some(id), .. }] if *id == at("a")));
    let Some(ticket) = asked.first().and_then(ticket_of) else {
        return assert!(asked.first().and_then(ticket_of).is_some());
    };
    let problem = ScheduledProblem::Withheld {
        capability: ScheduledCapability::Edit,
    };
    let heard = fake.hear(A::Refused {
        asked: ScheduledAsked::Edit(ticket),
        problem,
    });
    assert_eq!(heard, vec![R::Read]);
    assert_eq!(fake.state.page, ScheduledPage::Form);
    assert_eq!(fake.state.saving, None);
    assert_eq!(fake.state.notice, None);
    let form = fake.state.form.as_ref();
    assert_eq!(form.map(|f| f.saving), Some(false));
    assert_eq!(
        form.and_then(|f| f.fault.clone()),
        Some("Editing a task is not available on this device yet.".to_owned())
    );
}

#[test]
fn closing_a_clean_form_goes_back_to_where_it_opened() {
    let mut fake = composing(Some("a"));
    if let Some(form) = fake.state.form.as_mut() {
        form.opened = form.draft();
    }
    assert_eq!(press_form(&mut fake, RoutineFormIntent::Cancel), Vec::new());
    assert_eq!(fake.state.page, ScheduledPage::Detail(at("a")));
    assert!(fake.state.form.is_none());
    let mut fresh = composing(None);
    fresh.press(I::Back);
    assert_eq!(fresh.state.page, ScheduledPage::List);
}

#[test]
fn a_dirty_form_asks_before_it_closes() {
    let mut fake = composing(None);
    press_form(&mut fake, RoutineFormIntent::Cancel);
    assert_eq!(fake.state.page, ScheduledPage::Form);
    assert_eq!(fake.state.form.as_ref().map(|f| f.discard_open), Some(true));
    press_form(&mut fake, RoutineFormIntent::ConfirmDiscard);
    assert_eq!(fake.state.page, ScheduledPage::List);
}

#[test]
fn the_credentials_pane_opens_over_the_form_and_back_returns_to_it() {
    let mut fake = composing(None);
    let asked = press_form(&mut fake, RoutineFormIntent::ManageCredentials);
    assert_eq!(asked, vec![R::Credentials]);
    assert_eq!(fake.state.page, ScheduledPage::Credentials);
    fake.press(I::Back);
    assert_eq!(fake.state.page, ScheduledPage::Form);
    assert_eq!(
        press_form(&mut fake, RoutineFormIntent::Retry),
        vec![R::Credentials]
    );
}

#[test]
fn listed_credentials_fill_the_pane_and_the_open_form() {
    let mut fake = composing(None);
    let heard = fake.hear(A::Credentials(vec![
        held("API_KEY", false),
        held("cloud", true),
    ]));
    assert_eq!(heard, Vec::new());
    assert_eq!(fake.state.credentials.load, CredentialsLoad::Ready);
    assert_eq!(fake.state.credentials.items.len(), 2);
    assert_eq!(fake.state.credentials.routines.len(), 1);
    assert_eq!(fake.state.cloud, CloudFarm::Available);
    let offered: Vec<String> = fake
        .state
        .form
        .iter()
        .flat_map(|f| f.choices.credentials.iter().map(|c| c.name.clone()))
        .collect();
    assert_eq!(offered, vec!["API_KEY".to_owned()]);
    assert_eq!(
        fake.state.form.as_ref().map(|f| f.choices.cloud.clone()),
        Some(CloudFarm::Available)
    );
}

#[test]
fn credentials_that_cannot_be_read_say_why() {
    let mut fake = Fake::read(&["a"]);
    let refuse = |fake: &mut Fake, problem| {
        fake.hear(A::Refused {
            asked: ScheduledAsked::Credentials,
            problem,
        });
        fake.state.credentials.load.clone()
    };
    assert_eq!(
        refuse(&mut fake, ScheduledProblem::Unreachable),
        CredentialsLoad::Offline
    );
    assert!(matches!(
        refuse(&mut fake, ScheduledProblem::Cloud),
        CredentialsLoad::Failed { .. }
    ));
    let withheld = ScheduledProblem::Withheld {
        capability: ScheduledCapability::Credentials,
    };
    assert!(matches!(
        refuse(&mut fake, withheld),
        CredentialsLoad::Refused { .. }
    ));
    assert!(matches!(fake.state.cloud, CloudFarm::Unavailable { .. }));
}

#[test]
fn a_credential_saved_is_listed_again_and_a_refusal_stays_on_the_form() {
    let mut fake = Fake::read(&["a"]);
    fake.hear(A::Credentials(Vec::new()));
    press_pane(&mut fake, CredentialsIntent::OpenAdd);
    press_pane(
        &mut fake,
        CredentialsIntent::PickKind(CredentialKind::Generic),
    );
    fake.state.credentials.label = TextEdit::new("API_KEY");
    fake.state.credentials.secret = TextEdit::new("a-long-enough-secret-value");
    let asked = press_pane(&mut fake, CredentialsIntent::Save);
    assert!(
        matches!(&asked[..], [R::SaveCredential { name, replace: false, secret, .. }]
        if name == "API_KEY" && secret.expose() == "a-long-enough-secret-value")
    );
    assert_eq!(fake.state.credentials.secret.text, "");
    fake.hear(A::Refused {
        asked: ScheduledAsked::SaveCredential,
        problem: ScheduledProblem::Taken,
    });
    assert!(fake.state.credentials.fault.is_some());
    assert!(fake.state.credentials.adding);
    fake.state.credentials.saving = true;
    assert_eq!(fake.hear(A::CredentialSaved), vec![R::Credentials]);
    assert!(!fake.state.credentials.adding);
    assert!(!fake.state.credentials.saving);
}

#[test]
fn a_revoke_is_confirmed_then_asked_and_listed_again_either_way() {
    let mut fake = Fake::read(&["a"]);
    fake.hear(A::Credentials(vec![held("API_KEY", false)]));
    press_pane(&mut fake, CredentialsIntent::Revoke(at("API_KEY")));
    let asked = press_pane(&mut fake, CredentialsIntent::ConfirmRevoke);
    assert_eq!(asked, vec![R::Revoke(at("API_KEY"))]);
    assert_eq!(fake.hear(A::Revoked), vec![R::Credentials]);
    let heard = fake.hear(A::Refused {
        asked: ScheduledAsked::Revoke,
        problem: ScheduledProblem::Cloud,
    });
    assert_eq!(heard, vec![R::Credentials]);
    assert_eq!(
        fake.state.notice.map(|n| n.title),
        Some(ScheduledNoticeTitle::CredentialNotChanged)
    );
}

#[test]
fn a_grant_names_the_credential_and_the_routine() {
    let mut fake = Fake::read(&["a"]);
    fake.hear(A::Credentials(vec![held("API_KEY", false)]));
    press_pane(&mut fake, CredentialsIntent::OpenGrant(at("API_KEY")));
    let asked = press_pane(&mut fake, CredentialsIntent::GrantTo(at("a")));
    assert!(matches!(&asked[..], [R::Grant { credential, routine, .. }]
        if *credential == at("API_KEY") && *routine == at("a")));
    fake.hear(A::Refused {
        asked: ScheduledAsked::Grant,
        problem: ScheduledProblem::GrantKind,
    });
    assert_eq!(
        fake.state.notice.map(|n| n.problem),
        Some(ScheduledProblem::GrantKind)
    );
    assert_eq!(
        press_pane(&mut fake, CredentialsIntent::Retry),
        vec![R::Credentials]
    );
}

#[test]
fn a_host_that_refuses_inside_the_request_leaves_nothing_in_flight() {
    let mut fake = composing(Some("a"));
    let problem = ScheduledProblem::Withheld {
        capability: ScheduledCapability::Edit,
    };
    fake.refuses = Some(problem);
    let asked = press_form(&mut fake, RoutineFormIntent::Save);
    assert!(matches!(&asked[..], [R::Save { .. }, R::Read]));
    assert_eq!(fake.state.saving, None);
    assert_eq!(fake.state.form.as_ref().map(|f| f.saving), Some(false));
    assert!(fake.state.form.as_ref().is_some_and(|f| f.fault.is_some()));
    assert_eq!(fake.state.notice, None);
    fake.press(I::Back);
    let asked = fake.press(I::Pause(at("a")));
    assert!(matches!(&asked[..], [R::SetEnabled { .. }, R::Read]));
    assert_eq!(
        fake.state_of("a"),
        Some(systemprompt_ui_sections::scheduled::model::RoutineState::Active)
    );
    assert_eq!(fake.state.notice.map(|n| n.problem), Some(problem));
}

#[test]
fn entering_at_the_list_leaves_no_page_over_it_and_reads_again() {
    use systemprompt_ui_components::locale::Locale;
    use systemprompt_ui_sections::scheduled::enter_at_list;

    let mut fake = composing(None);
    enter_at_list(&mut fake, Locale::Fr);
    assert_eq!(fake.state.page, ScheduledPage::List);
    assert!(fake.state.form.is_none());
    assert_eq!(fake.state.locale, Locale::Fr);
    assert_eq!(std::mem::take(&mut fake.asked), vec![R::Read, R::Watch]);
}
