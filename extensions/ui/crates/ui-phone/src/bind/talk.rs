//! Sign-in, the session and home.

use systemprompt_mobile::{
    Feature, HomeSnapshot, KeyTrust, SessionSnapshot, SignInFault, SignInPath, SignInPhase,
    SignInSnapshot, SignInStep, SyncFault, SyncState, SyncStop,
};

use super::words::{phase, sign_in_fault_words};
use crate::clock::of_system;
use crate::model::{Admitted, Connection, SignInProblem, SignInStage, Suggestion};
use crate::route::{Destination, Screen};
use crate::state::PhoneState;

fn problem(phase: &SignInPhase) -> Option<String> {
    match phase {
        SignInPhase::Error { fault } | SignInPhase::Stale { fault, .. } => {
            Some(sign_in_fault_words(fault))
        },
        _ => None,
    }
}

// Why: the address the sign-in is about: the one being discovered, else
// the instance found, else the one a managed device is locked to.
fn address(snapshot: &SignInSnapshot) -> String {
    match &snapshot.step {
        SignInStep::Discovering { address } => address.clone(),
        _ => snapshot
            .instance
            .as_ref()
            .map(|facts| facts.address.clone())
            .or_else(|| snapshot.locked_instance.clone())
            .unwrap_or_default(),
    }
}

// Why: a refusal no field fixes is a step of its own; a locked address is
// the managed step whatever was typed.
fn refusal(snapshot: &SignInSnapshot) -> Option<SignInStage> {
    let SignInPhase::Error { fault } = &snapshot.phase else {
        return None;
    };
    match fault {
        SignInFault::CertificateRefused { .. } => {
            Some(SignInStage::Problem(SignInProblem::CertificateRefused {
                address: address(snapshot),
            }))
        },
        SignInFault::Incompatible => Some(SignInStage::Problem(SignInProblem::Incompatible {
            missing: Vec::new(),
        })),
        SignInFault::Locked { instance } => Some(SignInStage::Managed {
            address: instance.clone(),
            checking: false,
            problem: Some(sign_in_fault_words(fault)),
        }),
        _ => None,
    }
}

// Why: The sign-in machine's step as the card's stage.
#[must_use]
pub fn sign_in_stage(snapshot: &SignInSnapshot) -> SignInStage {
    if let Some(stage) = refusal(snapshot)
        .or_else(|| super::lapse::denied(snapshot))
        .or_else(|| super::lapse::lapsed(snapshot))
    {
        return stage;
    }
    let instance = snapshot
        .instance
        .as_ref()
        .map_or_else(String::new, |facts| {
            facts
                .display_name
                .clone()
                .unwrap_or_else(|| facts.address.clone())
        });
    let locked = snapshot.locked_instance.clone();
    match &snapshot.step {
        SignInStep::EnterAddress => locked.map_or_else(
            || SignInStage::Address {
                checking: false,
                problem: problem(&snapshot.phase),
            },
            |address| SignInStage::Managed {
                address,
                checking: false,
                problem: problem(&snapshot.phase),
            },
        ),
        SignInStep::Discovering { address } => match locked {
            Some(_) => SignInStage::Managed {
                address: address.clone(),
                checking: true,
                problem: None,
            },
            None => SignInStage::Address {
                checking: true,
                problem: None,
            },
        },
        SignInStep::BelowMinimumVersion {
            floor,
            running,
            update,
        } => SignInStage::Update {
            floor: floor.clone(),
            running: running.clone(),
            update: update.as_ref().map(|offer| offer.location.clone()),
        },
        SignInStep::Options { paths } => SignInStage::Options {
            instance,
            browser: paths.contains(&SignInPath::Browser),
            pairing: paths.contains(&SignInPath::PairingCode),
        },
        SignInStep::Browser { .. } | SignInStep::Passkey { .. } => {
            SignInStage::Browser { instance }
        },
        SignInStep::Pairing => SignInStage::Pairing {
            checking: false,
            problem: problem(&snapshot.phase),
        },
        SignInStep::Exchanging {
            path: Some(SignInPath::PairingCode),
        } => SignInStage::Pairing {
            checking: true,
            problem: None,
        },
        SignInStep::Exchanging { path: Some(_) } => SignInStage::Browser { instance },
        // Why: an exchange no path started is the kept credential being
        // restored at launch.
        SignInStep::Exchanging { path: None } => SignInStage::Restoring { instance },
        SignInStep::SignedIn => SignInStage::Syncing,
    }
}

// Why: before the first manifest the sync is the sign-in card's; after it
// the frame's connection strip carries it.
fn first_sync(sync: &SyncState) -> Option<SignInStage> {
    let cause = match sync {
        SyncState::Stopped {
            stop: SyncStop::BuildRefused { missing },
        } => {
            return Some(SignInStage::Problem(SignInProblem::Incompatible {
                missing: missing
                    .iter()
                    .map(|feature| format!("{feature:?}").to_lowercase())
                    .collect(),
            }));
        },
        SyncState::Stopped {
            stop: SyncStop::KeyChanged | SyncStop::ManagedKeyMismatch,
        }
        | SyncState::Failed {
            fault: SyncFault::SignatureInvalid,
            ..
        } => "The instance's policy did not carry its signature. Ask your administrator.",
        SyncState::Failed {
            fault: SyncFault::Unreachable,
            ..
        } => "The instance could not be reached. Check the connection and try again.",
        SyncState::Failed {
            fault: SyncFault::Incompatible,
            ..
        } => "This app cannot read the instance's policy. Update the app.",
        SyncState::Failed {
            fault: SyncFault::Refused,
            ..
        } => "The instance refused to send its policy. Sign in again or ask your administrator.",
        SyncState::Failed {
            fault: SyncFault::Modes { .. },
            ..
        } => "The instance could not say what this phone may do. Try again.",
        SyncState::Failed {
            fault: SyncFault::PinUnreadable | SyncFault::PinUnwritable,
            ..
        } => "This phone could not keep the instance's key securely.",
        SyncState::NotStarted
        | SyncState::Syncing
        | SyncState::Synced { .. }
        | SyncState::Stopped { .. } => return None,
    };
    Some(SignInStage::SyncFailed {
        cause: cause.to_owned(),
    })
}

fn admitted(features: &[Feature]) -> Admitted {
    Admitted {
        chat: features.contains(&Feature::Chat),
        runs: features.contains(&Feature::Runs),
        approvals: features.contains(&Feature::Approvals),
        inbox: features.contains(&Feature::Inbox),
        documents: features.contains(&Feature::Documents),
        preferences: features.contains(&Feature::Preferences),
    }
}

pub(super) fn session(s: &mut PhoneState, snapshot: &SessionSnapshot) {
    if snapshot.signed_out.is_some() {
        super::signed_out(s);
        return;
    }
    let facts = &snapshot.instance;
    s.instance = Some(
        facts
            .display_name
            .clone()
            .unwrap_or_else(|| facts.address.clone()),
    );
    s.user = snapshot
        .user
        .as_ref()
        .and_then(|user| user.display_name.clone().or_else(|| user.email.clone()));
    s.connection = match &snapshot.sync {
        SyncState::Failed {
            fault: SyncFault::Unreachable,
            last_synced,
        } => Connection::Stale {
            since: last_synced.map_or(s.now, of_system),
            why: "The instance could not be reached; the last policy it sent applies.".to_owned(),
        },
        _ => Connection::Online,
    };
    // Why: a managed device's pinned key is its administrator's; a manifest
    // signed by another key is a failed sync, never a key to trust here.
    let managed = snapshot.sync
        == (SyncState::Stopped {
            stop: SyncStop::ManagedKeyMismatch,
        });
    match &snapshot.trust {
        KeyTrust::Prompt { offered } => {
            s.signin = SignInStage::Trust {
                offered: offered.clone(),
                pinned: None,
            };
        },
        KeyTrust::Changed { pinned, offered } if !managed => {
            s.signin = SignInStage::Trust {
                offered: offered.clone(),
                pinned: Some(pinned.clone()),
            };
            s.routes.reset(Screen::SignIn);
        },
        KeyTrust::Checking | KeyTrust::Trusted { .. } | KeyTrust::Changed { .. } => {},
    }
    if let Some(features) = &snapshot.features {
        s.admitted = admitted(&features.admitted);
        if s.routes.root() == &Screen::SignIn {
            s.routes.reset(Screen::Home);
        }
        s.home.greeting = s
            .user
            .as_ref()
            .map_or_else(|| "Hello".to_owned(), |name| format!("Hello, {name}"));
    } else if (managed || matches!(snapshot.trust, KeyTrust::Trusted { .. }))
        && s.routes.root() == &Screen::SignIn
    {
        s.signin = first_sync(&snapshot.sync).unwrap_or(SignInStage::Syncing);
    }
}

fn count<T>(part: Option<&Vec<T>>) -> u32 {
    part.map_or(0, |items| u32::try_from(items.len()).unwrap_or(u32::MAX))
}

pub(super) fn home(s: &mut PhoneState, snapshot: &HomeSnapshot) {
    let words = |destination: Destination| match destination {
        Destination::Approvals => "Approvals",
        Destination::Inbox => "Inbox",
        Destination::Runs => "Runs",
        Destination::Schedules => "Schedules",
        Destination::Governance => "Governance",
        Destination::Documents => "Documents",
        Destination::Preferences => "Settings",
    };
    s.home.phase = phase(&snapshot.phase);
    s.home.suggestions = admitted(&snapshot.admitted)
        .destinations()
        .into_iter()
        .filter(|d| !matches!(d, Destination::Preferences | Destination::Governance))
        .map(|destination| Suggestion {
            destination,
            label: words(destination).to_owned(),
            count: match destination {
                Destination::Approvals => count(snapshot.pending_approvals.as_ref()),
                Destination::Runs => count(snapshot.active_runs.as_ref()),
                Destination::Inbox => snapshot
                    .unread
                    .map_or(0, |unread| u32::try_from(unread.max(0)).unwrap_or(u32::MAX)),
                Destination::Documents | Destination::Schedules => 0,
                Destination::Governance | Destination::Preferences => 0,
            },
        })
        .collect();
    if let Some(agents) = &snapshot.agents {
        s.set_agents(agents.iter().map(|agent| agent.name.clone()).collect());
    }
}
