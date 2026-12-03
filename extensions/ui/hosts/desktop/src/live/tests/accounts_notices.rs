//! The lapse banner and the session expiry dialog, driven by the ledger and
//! the person's session.

use chrono::{TimeDelta, Utc};
use systemprompt_device::protocol::ids::AccountId;
use systemprompt_device::view::SignInOutcome;
use systemprompt_harness::client::instances::{LapseReason, LapseRecord, PersonSession};
use systemprompt_ui_views::accounts::{AccountsIntent, LapseCause};
use systemprompt_ui_views::transcript::RowRef;

use super::super::Effect;
use super::super::accounts::{self, InstancesEffect, InstancesEvent};
use super::accounts_instances::signed_in_two;

#[test]
fn a_lapse_shows_the_banner_and_signing_in_again_clears_it() {
    let mut app = signed_in_two();
    let id = AccountId::new("acme");
    app.edit_ledger(|l| {
        l.lapse(
            &id,
            LapseRecord {
                reason: LapseReason::SessionEnded,
                at: Utc::now(),
                kept: true,
                was_active: true,
            },
        );
    });
    let notice = accounts::lapse_model(&app);
    assert_eq!(
        notice.as_ref().map(|n| n.cause),
        Some(LapseCause::SessionEnded)
    );
    assert_eq!(notice.as_ref().map(|n| n.can_switch), Some(true));
    app.take_effects();
    accounts::intent(
        &mut app,
        AccountsIntent::SignInAgain(RowRef("acme".to_owned())),
    );
    assert!(matches!(
        &app.take_effects()[..],
        [Effect::Instances(InstancesEffect::SignIn { account: Some(a), .. })] if *a == id
    ));
    assert_eq!(accounts::lapse_model(&app).map(|n| n.waiting), Some(true));
    accounts::on_event(
        &mut app,
        InstancesEvent::SignInEnded {
            account: Some(id.clone()),
            outcome: SignInOutcome::Denied,
        },
    );
    assert!(accounts::lapse_model(&app).is_some_and(|n| n.outcome.is_some()));
    accounts::on_event(
        &mut app,
        InstancesEvent::SignInEnded {
            account: Some(id),
            outcome: SignInOutcome::SignedIn,
        },
    );
    assert_eq!(accounts::lapse_model(&app), None);
}

#[test]
fn the_expiry_dialog_shows_once_and_renews() {
    let mut app = signed_in_two();
    let id = AccountId::new("acme");
    let until = Utc::now() + TimeDelta::hours(2);
    app.instances
        .seen
        .person
        .insert(id, PersonSession::On { until });
    assert!(accounts::expiry_model(&app).is_some());
    accounts::intent(&mut app, AccountsIntent::RenewSession);
    assert_eq!(accounts::expiry_model(&app).map(|n| n.renewing), Some(true));
    app.take_effects();
    accounts::intent(&mut app, AccountsIntent::DismissExpiry);
    assert_eq!(accounts::expiry_model(&app), None);
}
