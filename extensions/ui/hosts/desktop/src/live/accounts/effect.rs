//! What the instances ask the services to do, and what comes back.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use systemprompt_device::accounts::ProbeResult;
use systemprompt_device::protocol::ids::AccountId;
use systemprompt_device::view::SignInOutcome;
use systemprompt_harness::client::instances::InstanceLedger;
use systemprompt_harness::sync::AccountCounts;
use systemprompt_models::bridge::clients::DiscoveryClients;

use super::super::error::LiveError;

/// A call on the account store or the ledger's store.
#[derive(Debug, Clone)]
pub enum InstancesEffect {
    Load,
    Save(InstanceLedger),
    // Why: the address typed in the add dialog, probed before any sign-in.
    ProbeAddress(String),
    Recheck {
        account: AccountId,
        url: String,
    },
    // Why: `account` is the instance signed in to again, `None` a new one.
    SignIn {
        account: Option<AccountId>,
        url: String,
    },
    Activate(AccountId),
    // Why: the instance chosen on the sign-in gate's Choose step.
    Choose(AccountId),
    Remove(AccountId),
    // Why: the instance's own page in the system browser, where access is asked for.
    OpenInstance(String),
    // Why: the active instance's apps section, read for its floor on a
    // launch already signed in.
    ReadFloor(String),
}

/// What the services answered.
#[derive(Debug, Clone)]
pub enum InstancesEvent {
    Loaded(Result<InstanceLedger, LiveError>),
    Saved(Result<(), LiveError>),
    AddressProbed {
        address: String,
        result: ProbeResult,
    },
    Rechecked {
        account: AccountId,
        result: ProbeResult,
    },
    SignInEnded {
        account: Option<AccountId>,
        outcome: SignInOutcome,
    },
    Activated(Result<(), LiveError>),
    Chosen(Result<(), LiveError>),
    Removed {
        account: AccountId,
        result: Result<(), LiveError>,
    },
    // Why: until when each instance's person session runs, as the account
    // store holds it now.
    People(HashMap<AccountId, DateTime<Utc>>),
    // Why: what the sync last applied on each instance.
    Counts(AccountCounts),
    FloorRead(Box<DiscoveryClients>),
}
