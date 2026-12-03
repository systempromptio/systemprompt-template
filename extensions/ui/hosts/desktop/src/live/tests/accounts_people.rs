//! The person's own session as core's account store reports it: the
//! expiry dialog with the end in the app's language, renewing, the lapse
//! banner once the session has ended, and the Settings row.

use std::collections::HashMap;

use chrono::{DateTime, TimeDelta, Utc};
use systemprompt_device::protocol::ids::AccountId;
use systemprompt_device::view::SignInOutcome;
use systemprompt_ui_views::accounts::{AccountsIntent, LapseCause};
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::settings::SettingsIntent;

use super::super::accounts::{self, InstancesEffect, InstancesEvent};
use super::super::{Effect, settings_intents};
use super::accounts_instances::signed_in_two;

fn ends(at: DateTime<Utc>) -> InstancesEvent {
    InstancesEvent::People(HashMap::from([(AccountId::new("acme"), at)]))
}

#[test]
fn a_session_about_to_end_shows_the_dialog_in_the_app_language_and_renewing_clears_it() {
    let mut app = signed_in_two();
    app.locale = Locale::Fr;
    let until = Utc::now() + TimeDelta::hours(2);
    accounts::on_event(&mut app, ends(until));
    let shown = accounts::expiry_model(&app);
    assert_eq!(
        shown.as_ref().map(|n| n.until.clone()),
        Some(accounts::clock(until, Locale::Fr))
    );
    assert!(!accounts::clock(until, Locale::Fr).contains('M'));
    assert!(accounts::clock(until, Locale::En).ends_with('M'));
    accounts::intent(&mut app, AccountsIntent::RenewSession);
    app.take_effects();
    accounts::on_event(
        &mut app,
        InstancesEvent::SignInEnded {
            account: Some(AccountId::new("acme")),
            outcome: SignInOutcome::SignedIn,
        },
    );
    accounts::on_event(&mut app, ends(Utc::now() + TimeDelta::days(7)));
    assert_eq!(accounts::expiry_model(&app), None);
}

#[test]
fn an_ended_session_shows_the_lapse_banner() {
    let mut app = signed_in_two();
    assert_eq!(accounts::lapse_model(&app), None);
    accounts::on_event(&mut app, ends(Utc::now() - TimeDelta::minutes(1)));
    let notice = accounts::lapse_model(&app);
    assert_eq!(
        notice.as_ref().map(|n| n.cause),
        Some(LapseCause::SessionEnded)
    );
    assert_eq!(notice.map(|n| n.id.0), Some("acme".to_owned()));
}

#[test]
fn the_settings_row_names_the_person_and_the_end() {
    let mut app = signed_in_two();
    assert_eq!(accounts::acting(&app), None);
    let until = Utc::now() + TimeDelta::days(3);
    accounts::on_event(&mut app, ends(until));
    let row = accounts::acting(&app);
    assert_eq!(row.as_ref().map(|r| r.person.as_str()), Some("acme"));
    assert_eq!(
        row.as_ref().map(|r| r.until.clone()),
        Some(accounts::clock(until, app.locale))
    );
    assert_eq!(row.map(|r| r.soon), Some(false));
    accounts::on_event(&mut app, ends(Utc::now() + TimeDelta::hours(3)));
    assert_eq!(accounts::acting(&app).map(|r| r.soon), Some(true));
}

#[test]
fn the_settings_row_renews_as_the_expiry_dialog_does_and_cancel_stops_it() {
    let mut app = signed_in_two();
    accounts::on_event(&mut app, ends(Utc::now() + TimeDelta::hours(3)));
    app.take_effects();
    settings_intents::apply(&mut app, SettingsIntent::RenewSession);
    let effects = app.take_effects();
    assert!(effects.iter().any(|e| matches!(
        e,
        Effect::Instances(InstancesEffect::SignIn { account: Some(id), .. }) if id == &AccountId::new("acme")
    )));
    assert_eq!(accounts::acting(&app).map(|r| r.renewing), Some(true));
    settings_intents::apply(&mut app, SettingsIntent::CancelRenew);
    assert!(
        app.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::CancelSignIn))
    );
    assert_eq!(accounts::acting(&app).map(|r| r.renewing), Some(false));
}
