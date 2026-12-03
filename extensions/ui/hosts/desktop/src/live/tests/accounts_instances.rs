//! The Instances page joined to the ledger: adding by address with the
//! probe, a known address named, rename, reorder, removing the active one
//! and switching, which reads every per-instance part again.

use systemprompt_device::accounts::{AccountsSnapshot, ProbeResult};
use systemprompt_device::protocol::ids::AccountId;
use systemprompt_device::view::{AccountStatus, AccountView, SignInOutcome};
use systemprompt_harness::client::instances::InstanceLedger;
use systemprompt_ui_views::accounts::{AccountsIntent, AddProbe, UrlProblem};
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::transcript::RowRef;

use super::super::accounts::{self, InstancesEffect, InstancesEvent};
use super::super::{Effect, Event, LiveApp};
use super::{app, probed};

pub(super) fn view(id: &str, url: &str, active: bool) -> AccountView {
    AccountView {
        id: AccountId::new(id),
        label: id.to_owned(),
        url: url.to_owned(),
        user: None,
        org: None,
        status: AccountStatus::SignedIn,
        active,
        fingerprint: None,
        pinned: None,
        trusted: true,
    }
}

pub(super) fn two(active: &str) -> AccountsSnapshot {
    AccountsSnapshot {
        accounts: vec![
            view("acme", "https://acme.example", active == "acme"),
            view("beta", "https://beta.example", active == "beta"),
        ],
        active: Some(AccountId::new(active)),
        ..AccountsSnapshot::default()
    }
}

pub(super) fn signed_in_two() -> LiveApp {
    let mut app = app(two("acme"));
    app.take_effects();
    accounts::on_event(
        &mut app,
        InstancesEvent::Loaded(Ok(InstanceLedger::default())),
    );
    app
}

fn row(id: &str) -> RowRef {
    RowRef(id.to_owned())
}

fn saved(effects: &[Effect]) -> bool {
    effects
        .iter()
        .any(|e| matches!(e, Effect::Instances(InstancesEffect::Save(_))))
}

fn type_url(app: &mut LiveApp, typed: &str) {
    app.instances.edits.url = TextEdit::new(typed);
    accounts::intent(app, AccountsIntent::UrlEdited);
}

#[test]
fn the_ledger_is_read_once_an_instance_is_known() {
    let mut app = app(two("acme"));
    let effects = app.take_effects();
    assert!(
        effects
            .iter()
            .any(|e| matches!(e, Effect::Instances(InstancesEffect::Load)))
    );
}

#[test]
fn an_address_that_answers_is_offered_and_connects() {
    let mut app = signed_in_two();
    accounts::intent(&mut app, AccountsIntent::OpenAdd);
    type_url(&mut app, "gamma.example");
    assert_eq!(app.instances.adding, Some(AddProbe::Probing));
    assert!(matches!(
        &app.take_effects()[..],
        [Effect::Instances(InstancesEffect::ProbeAddress(a))] if a == "https://gamma.example"
    ));
    let found = probed("https://gamma.example");
    accounts::on_event(
        &mut app,
        InstancesEvent::AddressProbed {
            address: found.url.clone(),
            result: ProbeResult::Instance(found),
        },
    );
    assert_eq!(
        app.instances.adding,
        Some(AddProbe::Reachable {
            host: "gamma.example".to_owned()
        })
    );
    accounts::intent(&mut app, AccountsIntent::Connect);
    assert!(matches!(
        &app.take_effects()[..],
        [Effect::Instances(InstancesEffect::SignIn {
            account: None,
            ..
        })]
    ));
    accounts::on_event(
        &mut app,
        InstancesEvent::SignInEnded {
            account: None,
            outcome: SignInOutcome::SignedIn,
        },
    );
    assert_eq!(app.instances.adding, None);
}

#[test]
fn an_address_that_is_refused_or_known_is_named() {
    let mut app = signed_in_two();
    accounts::intent(&mut app, AccountsIntent::OpenAdd);
    type_url(&mut app, "https://beta.example/");
    assert_eq!(
        app.instances.adding,
        Some(AddProbe::Invalid(UrlProblem::Known))
    );
    assert!(app.take_effects().is_empty());
    type_url(&mut app, "http://plain.example");
    assert_eq!(
        app.instances.adding,
        Some(AddProbe::Invalid(UrlProblem::Insecure))
    );
    type_url(&mut app, "delta.example");
    app.take_effects();
    accounts::on_event(
        &mut app,
        InstancesEvent::AddressProbed {
            address: "https://delta.example".to_owned(),
            result: ProbeResult::HarnessHostWithheld,
        },
    );
    assert_eq!(app.instances.adding, Some(AddProbe::Refused));
    accounts::intent(&mut app, AccountsIntent::Connect);
    assert!(app.take_effects().is_empty());
}

#[test]
fn a_rename_is_kept_and_a_taken_name_refused() {
    let mut app = signed_in_two();
    accounts::intent(&mut app, AccountsIntent::StartRename(row("acme")));
    app.instances.edits.name = TextEdit::new("Beta");
    accounts::intent(&mut app, AccountsIntent::SaveRename);
    assert!(app.instances.rename_problem.is_some());
    app.instances.edits.name = TextEdit::new("Work");
    accounts::intent(&mut app, AccountsIntent::SaveRename);
    assert_eq!(app.instances.renaming, None);
    let id = AccountId::new("acme");
    assert_eq!(
        app.instances
            .ledger
            .entry(&id)
            .and_then(|e| e.name.as_deref()),
        Some("Work")
    );
    assert!(saved(&app.take_effects()));
}

#[test]
fn instances_move_by_key_and_by_drag() {
    let mut app = signed_in_two();
    accounts::intent(&mut app, AccountsIntent::MoveDown(row("acme")));
    let order = |app: &LiveApp| {
        app.instances
            .ledger
            .ordered(&app.accounts.accounts)
            .iter()
            .map(|a| a.id.as_str().to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(order(&app), ["beta", "acme"]);
    assert!(saved(&app.take_effects()));
    systemprompt_ui_views::accounts::InstancesHost::instances_reorder(&mut app, 1, 0);
    assert_eq!(order(&app), ["acme", "beta"]);
}

#[test]
fn removing_the_active_one_asks_first_and_forgets_it() {
    let mut app = signed_in_two();
    accounts::intent(&mut app, AccountsIntent::AskRemove(row("acme")));
    assert_eq!(app.instances.removing, Some(row("acme")));
    assert!(app.take_effects().is_empty());
    accounts::intent(&mut app, AccountsIntent::ConfirmRemove);
    assert!(matches!(
        &app.take_effects()[..],
        [Effect::Instances(InstancesEffect::Remove(id))] if id.as_str() == "acme"
    ));
    accounts::on_event(
        &mut app,
        InstancesEvent::Removed {
            account: AccountId::new("acme"),
            result: Ok(()),
        },
    );
    assert!(
        app.instances
            .ledger
            .entry(&AccountId::new("acme"))
            .is_none()
    );
}

#[test]
fn switching_reads_the_destinations_of_the_new_instance() {
    let mut app = signed_in_two();
    accounts::intent(&mut app, AccountsIntent::TogglePill);
    assert!(app.instances.pill_open);
    accounts::intent(&mut app, AccountsIntent::Activate(row("beta")));
    assert!(!app.instances.pill_open);
    assert!(matches!(
        &app.take_effects()[..],
        [Effect::Instances(InstancesEffect::Activate(id))] if id.as_str() == "beta"
    ));
    app.on(Event::Accounts(two("beta")));
    let effects = app.take_effects();
    assert!(
        effects
            .iter()
            .any(|e| matches!(e, Effect::Discover(url) if url == "https://beta.example"))
    );
    assert!(effects.iter().any(|e| matches!(e, Effect::LoadModels)));
}

#[test]
fn the_pill_opens_the_page() {
    let mut app = signed_in_two();
    accounts::intent(&mut app, AccountsIntent::OpenInstances);
    assert!(accounts::is_open(&app));
}
