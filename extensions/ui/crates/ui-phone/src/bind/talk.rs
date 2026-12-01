//! Sign-in, the session and home.

use systemprompt_mobile::{
    Feature, HomeSnapshot, KeyTrust, SessionSnapshot, SignInPath, SignInPhase, SignInSnapshot,
    SignInStep, SyncFault, SyncState,
};

use super::words::{phase, sign_in_fault_words};
use crate::clock::of_system;
use crate::model::{Admitted, Connection, SignInStage, Suggestion};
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

/// The sign-in machine's step as the card's stage.
#[must_use]
pub fn sign_in_stage(snapshot: &SignInSnapshot) -> SignInStage {
    let instance = snapshot
        .instance
        .as_ref()
        .map_or_else(String::new, |facts| {
            facts
                .display_name
                .clone()
                .unwrap_or_else(|| facts.address.clone())
        });
    match &snapshot.step {
        SignInStep::EnterAddress => SignInStage::Address {
            checking: false,
            problem: problem(&snapshot.phase),
        },
        SignInStep::Discovering { .. } => SignInStage::Address {
            checking: true,
            problem: None,
        },
        SignInStep::BelowMinimumVersion { floor, running, .. } => SignInStage::Update {
            floor: floor.clone(),
            running: running.clone(),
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
        SignInStep::Exchanging { .. } => SignInStage::Browser { instance },
        SignInStep::SignedIn => SignInStage::Syncing,
    }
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
    match &snapshot.trust {
        KeyTrust::Prompt { offered } => {
            s.signin = SignInStage::Trust {
                fingerprint: offered.clone(),
                changed: false,
            };
        },
        KeyTrust::Changed { offered, .. } => {
            s.signin = SignInStage::Trust {
                fingerprint: offered.clone(),
                changed: true,
            };
            s.routes.reset(Screen::SignIn);
        },
        KeyTrust::Checking | KeyTrust::Trusted { .. } => {},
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
    } else if matches!(snapshot.trust, KeyTrust::Trusted { .. })
        && s.routes.root() == &Screen::SignIn
    {
        s.signin = SignInStage::Syncing;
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
        Destination::Documents => "Documents",
        Destination::Preferences => "Settings",
    };
    s.home.phase = phase(&snapshot.phase);
    s.home.suggestions = admitted(&snapshot.admitted)
        .destinations()
        .into_iter()
        .filter(|destination| {
            !matches!(
                destination,
                Destination::Preferences | Destination::Schedules
            )
        })
        .map(|destination| Suggestion {
            destination,
            label: words(destination).to_owned(),
            count: match destination {
                Destination::Approvals => count(snapshot.pending_approvals.as_ref()),
                Destination::Runs => count(snapshot.active_runs.as_ref()),
                Destination::Inbox => snapshot
                    .unread
                    .map_or(0, |unread| u32::try_from(unread.max(0)).unwrap_or(u32::MAX)),
                Destination::Schedules | Destination::Documents | Destination::Preferences => 0,
            },
        })
        .collect();
    if let Some(agents) = &snapshot.agents
        && s.chat.agents.is_empty()
    {
        s.chat.agents = agents.iter().map(|agent| agent.name.clone()).collect();
    }
}
