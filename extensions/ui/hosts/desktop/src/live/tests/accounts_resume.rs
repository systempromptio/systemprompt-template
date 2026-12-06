//! Waking from sleep checks every instance again and syncs the active one
//! at once, as the power monitor's resume did, instead of waiting for the
//! next poll.

use std::time::Duration;

use super::super::Effect;
use super::super::accounts::{self, InstancesEffect};
use super::accounts_instances::signed_in_two;

#[test]
fn a_wall_gap_past_the_monotonic_one_is_a_resume() {
    let look = Duration::from_secs(15);
    assert!(!accounts::woke(look, look));
    assert!(!accounts::woke(look + Duration::from_secs(5), look));
    assert!(accounts::woke(Duration::from_secs(600), look));
    assert!(!accounts::woke(Duration::ZERO, look));
}

#[test]
fn a_resume_rechecks_every_instance_and_syncs_now() {
    let mut app = signed_in_two();
    app.take_effects();
    accounts::resumed(&mut app);
    let effects = app.take_effects();
    let rechecked: Vec<&str> = effects
        .iter()
        .filter_map(|e| match e {
            Effect::Instances(InstancesEffect::Recheck { account, .. }) => Some(account.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(rechecked, ["acme", "beta"]);
    assert!(effects.iter().any(|e| matches!(e, Effect::SyncNow)));
}
