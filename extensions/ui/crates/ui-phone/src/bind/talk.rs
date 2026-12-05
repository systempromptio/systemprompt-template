//! Sign-in, the session and home.

use systemprompt_mobile::{
    Feature, HomeSnapshot, KeyTrust, SessionSnapshot, SignInFault, SignInPath, SignInPhase,
    SignInSnapshot, SignInStage as FailedAt, SignInStep, SyncFault, SyncState, SyncStop,
};

use super::faults::FaultWords as F;
use super::words::{phase, sign_in_fault_words};
use crate::clock::of_system;
use crate::model::{Admitted, Connection, SignInProblem, SignInStage, Suggestion};
use crate::route::{Destination, Screen};
use crate::state::PhoneState;
use crate::view::words::ShellWords as W;
use systemprompt_ui_components::locale::{Catalogue, Locale};

fn problem(locale: Locale, phase: &SignInPhase) -> Option<String> {
    match phase {
        SignInPhase::Error { fault } | SignInPhase::Stale { fault, .. } => {
            Some(sign_in_fault_words(locale, fault))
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
fn refusal(locale: Locale, snapshot: &SignInSnapshot) -> Option<SignInStage> {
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
            problem: Some(sign_in_fault_words(locale, fault)),
        }),
        _ => None,
    }
}

// Why: a failed discovery is the address step with its fault said, and a
// failed pairing code the code step with its fault; a failed browser or
// passkey authorization stays on the browser step, from which Back offers
// the paths again.
fn failed(
    locale: Locale,
    (at, fault): (&FailedAt, &SignInFault),
    locked: Option<String>,
    instance: String,
) -> SignInStage {
    let problem = Some(sign_in_fault_words(locale, fault));
    match at {
        FailedAt::Discovering { address } => match locked {
            Some(_) => SignInStage::Managed {
                address: address.clone(),
                checking: false,
                problem,
            },
            None => SignInStage::Address {
                checking: false,
                problem,
            },
        },
        FailedAt::Exchanging {
            path: Some(SignInPath::PairingCode),
        } => SignInStage::Pairing {
            checking: false,
            problem,
        },
        FailedAt::Authorizing { .. } | FailedAt::Exchanging { .. } => {
            SignInStage::Browser { instance }
        },
    }
}

// Why: The sign-in machine's step as the card's stage.
#[must_use]
pub fn sign_in_stage(locale: Locale, snapshot: &SignInSnapshot) -> SignInStage {
    if let Some(stage) = refusal(locale, snapshot)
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
                problem: problem(locale, &snapshot.phase),
            },
            |address| SignInStage::Managed {
                address,
                checking: false,
                problem: problem(locale, &snapshot.phase),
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
            problem: problem(locale, &snapshot.phase),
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
        SignInStep::Failed { at, fault } => failed(locale, (at, fault), locked, instance),
    }
}

// Why: before the first manifest the sync is the sign-in card's; after it
// the frame's connection strip carries it.
fn first_sync(locale: Locale, sync: &SyncState) -> Option<SignInStage> {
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
        } => F::PolicyUnsigned,
        SyncState::Failed { fault, .. } => match fault {
            SyncFault::SignatureInvalid => F::PolicyUnsigned,
            SyncFault::Unreachable => F::Unreachable,
            SyncFault::Incompatible => F::PolicyUnreadable,
            SyncFault::Refused => F::PolicyRefused,
            SyncFault::Modes { .. } => F::ModesUnknown,
            SyncFault::PinUnreadable | SyncFault::PinUnwritable => F::KeyNotKept,
        },
        SyncState::NotStarted
        | SyncState::Syncing
        | SyncState::Synced { .. }
        | SyncState::Stopped { .. } => return None,
    };
    Some(SignInStage::SyncFailed {
        cause: cause.text(locale).to_owned(),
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
            why: F::PolicyStale.text(s.locale).to_owned(),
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
        s.home.greeting = s.user.as_ref().map_or_else(
            || W::Hello.text(s.locale).to_owned(),
            |name| W::HelloName.say(s.locale, &[("name", name)]),
        );
    } else if (managed || matches!(snapshot.trust, KeyTrust::Trusted { .. }))
        && s.routes.root() == &Screen::SignIn
    {
        s.signin = first_sync(s.locale, &snapshot.sync).unwrap_or(SignInStage::Syncing);
    }
}

fn count<T>(part: Option<&Vec<T>>) -> u32 {
    part.map_or(0, |items| u32::try_from(items.len()).unwrap_or(u32::MAX))
}

pub(super) fn home(s: &mut PhoneState, snapshot: &HomeSnapshot) {
    s.home.phase = phase(s.locale, &snapshot.phase);
    s.home.suggestions = admitted(&snapshot.admitted)
        .destinations()
        .into_iter()
        .filter(|d| d.suggested())
        .map(|destination| Suggestion {
            destination,
            label: W::of(destination).text(s.locale).to_owned(),
            count: match destination {
                Destination::Approvals => count(snapshot.pending_approvals.as_ref()),
                Destination::Runs => count(snapshot.active_runs.as_ref()),
                Destination::Inbox => snapshot
                    .unread
                    .map_or(0, |unread| u32::try_from(unread.max(0)).unwrap_or(u32::MAX)),
                _ => 0,
            },
        })
        .collect();
    if let Some(agents) = &snapshot.agents {
        super::chat::agents(s, agents, true);
    }
}
