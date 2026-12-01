//! The sign-in gate: the one place the phone's sign-in and session
//! snapshots become the shared sign-in view's stage. Until a session has a
//! trusted key and a first manifest the whole window is the gate; after
//! that the frame owns the sync (its dot and the drawer's line). The camera
//! step and the typed code are the phone's own and live in [`Gate`]; the
//! presses are `gate_intents`'s.

use std::fmt;

use systemprompt_mobile::{
    InstanceFacts, KeyTrust, SessionSnapshot, SignInFault, SignInPath as LibraryPath, SignInPhase,
    SignInSnapshot, SignInStep, SignOutReason, SyncFault, SyncState, SyncStop,
};
use systemprompt_screens::governance::InstanceName;
use systemprompt_ui_components::theme::rune::TextEdit;

use super::bind::instance_name;
use crate::signin::{
    AddressProblem, PairingFault, PairingStep, SignInPath, SignInProblem, SignInStage,
    SignOutNotice, SyncCause, SyncHold,
};

/// What the gate reads: the library's latest sign-in and session states,
/// where the pairing step stands on the phone, the one field the step types
/// into (the address, or the pairing code), and an address the library
/// refused before connecting (a plain-HTTP one), which it throws rather
/// than reports.
#[derive(Default)]
pub struct Gate {
    pub sign_in: Option<SignInSnapshot>,
    pub session: Option<SessionSnapshot>,
    pub pairing: PairingStep,
    pub field: TextEdit,
    pub refused: Option<String>,
}

// Why: the field holds what the person typed, which no log line carries.
impl fmt::Debug for Gate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Gate")
            .field("sign_in", &self.sign_in.as_ref().map(|s| &s.step))
            .field("session", &self.session.is_some())
            .field("pairing", &self.pairing)
            .field("refused", &self.refused.is_some())
            .finish_non_exhaustive()
    }
}

const fn view_path(path: LibraryPath) -> SignInPath {
    match path {
        LibraryPath::Browser => SignInPath::Browser,
        LibraryPath::Passkey => SignInPath::Passkey,
        LibraryPath::PairingCode => SignInPath::Pairing,
    }
}

fn label(facts: &InstanceFacts) -> String {
    match instance_name(facts) {
        InstanceName::Label(name) | InstanceName::Host(name) => name,
        InstanceName::LabelAndHost { label, .. } => label,
    }
}

// Why: the stage the gate draws, or `None` when the frame is open: before the
// first sign-in state, and once a session is trusted and synced.
#[must_use]
pub fn stage(gate: &Gate) -> Option<SignInStage> {
    if let Some(session) = gate.session.as_ref().filter(|s| s.signed_out.is_none()) {
        return session_stage(session);
    }
    // Why: the gate is the library's to raise; a shell no sign-in state
    // has reached yet (a test, or the first frame) is the frame alone.
    let snapshot = gate.sign_in.as_ref()?;
    Some(sign_in_stage(
        snapshot,
        gate.pairing,
        gate.refused.as_deref(),
    ))
}

// Why: the address the sign-in is about: the one being discovered, else the
// instance found, else the one a managed device is locked to.
#[must_use]
pub fn address(snapshot: &SignInSnapshot) -> String {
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

const fn notice(reason: SignOutReason) -> SignOutNotice {
    match reason {
        SignOutReason::UserSignedOut => SignOutNotice::SignedOut,
        SignOutReason::CredentialRefused => SignOutNotice::CredentialRefused,
    }
}

fn sign_in_stage(s: &SignInSnapshot, pairing: PairingStep, refused: Option<&str>) -> SignInStage {
    let instance = s.instance.as_ref().map(label).unwrap_or_default();
    if let SignInPhase::Error { fault } = &s.phase
        && let Some(stage) = fault_stage(s, fault, &instance)
    {
        return stage;
    }
    let locked = s.locked_instance.clone();
    match &s.step {
        SignInStep::EnterAddress => match (refused, locked) {
            (Some(address), _) => SignInStage::Problem(SignInProblem::CleartextRefused {
                address: address.to_owned(),
            }),
            (None, Some(address)) => SignInStage::Managed {
                address,
                checking: false,
            },
            (None, None) => SignInStage::Instance {
                checking: false,
                problem: None,
            },
        },
        SignInStep::Discovering { address } => match locked {
            Some(_) => SignInStage::Managed {
                address: address.clone(),
                checking: true,
            },
            None => SignInStage::Instance {
                checking: true,
                problem: None,
            },
        },
        SignInStep::BelowMinimumVersion {
            floor,
            running,
            update,
        } => SignInStage::BelowMinimum {
            running: running.clone(),
            floor: floor.clone(),
            update: update.is_some(),
        },
        SignInStep::Options { paths } => SignInStage::Options {
            instance,
            paths: paths.iter().copied().map(view_path).collect(),
            notice: s.signed_out.map(notice),
        },
        // Why: the scanner's and the typed code's steps are the phone's;
        // a code in flight is shown checking once the library takes it.
        SignInStep::Pairing => SignInStage::Pairing {
            instance,
            step: if pairing == PairingStep::Checking {
                PairingStep::Typing
            } else {
                pairing
            },
            fault: None,
        },
        SignInStep::Exchanging {
            path: Some(LibraryPath::PairingCode),
        } => SignInStage::Pairing {
            instance,
            step: PairingStep::Checking,
            fault: None,
        },
        SignInStep::Browser { .. }
        | SignInStep::Passkey { .. }
        | SignInStep::Exchanging { path: Some(_) } => SignInStage::Browser {
            instance,
            waiting: true,
            code: None,
        },
        // Why: an exchange no path started is the saved credential being
        // restored at launch.
        SignInStep::Exchanging { path: None } => SignInStage::Restoring { instance },
        SignInStep::SignedIn => SignInStage::Sync {
            instance,
            hold: SyncHold::Syncing,
        },
    }
}

fn fault_stage(s: &SignInSnapshot, fault: &SignInFault, instance: &str) -> Option<SignInStage> {
    let pairing = matches!(
        s.step,
        SignInStep::Pairing
            | SignInStep::Exchanging {
                path: Some(LibraryPath::PairingCode)
            }
    );
    let typed = |fault| SignInStage::Pairing {
        instance: instance.to_owned(),
        step: PairingStep::Typing,
        fault: Some(fault),
    };
    let field = |problem| SignInStage::Instance {
        checking: false,
        problem: Some(problem),
    };
    Some(match fault {
        SignInFault::UnusableAddress => field(AddressProblem::Empty),
        SignInFault::NotAnInstance | SignInFault::ForeignRedirect => {
            field(AddressProblem::NotAnInstance)
        },
        SignInFault::Unreachable => SignInStage::Problem(SignInProblem::Unreachable {
            address: address(s),
        }),
        SignInFault::CertificateRefused { .. } => {
            SignInStage::Problem(SignInProblem::CertificateRefused {
                address: address(s),
            })
        },
        SignInFault::Incompatible => SignInStage::Problem(SignInProblem::Incompatible),
        SignInFault::Locked { instance: locked } => SignInStage::Managed {
            address: locked.clone(),
            checking: false,
        },
        SignInFault::CodeRejected if pairing => typed(PairingFault::Wrong),
        SignInFault::CodeExpired if pairing => typed(PairingFault::Expired),
        SignInFault::RateLimited { retry_after_secs } if pairing => {
            typed(PairingFault::RateLimited {
                wait_secs: *retry_after_secs,
            })
        },
        SignInFault::CodeExpired | SignInFault::OutOfStep => {
            SignInStage::Problem(SignInProblem::CodeExpired)
        },
        SignInFault::Refused | SignInFault::CodeRejected | SignInFault::Passkey { .. } => {
            SignInStage::Problem(SignInProblem::Refused)
        },
        SignInFault::RateLimited { .. } => SignInStage::Problem(SignInProblem::RateLimited),
        SignInFault::Vault { .. } => SignInStage::Problem(SignInProblem::Insecure),
        // Why: a restore that found nothing kept is not a failure; the
        // step it left behind (the address or the options) is drawn.
        SignInFault::NothingKept => return None,
    })
}

fn session_stage(s: &SessionSnapshot) -> Option<SignInStage> {
    let instance = label(&s.instance);
    let managed = s.sync
        == (SyncState::Stopped {
            stop: SyncStop::ManagedKeyMismatch,
        });
    match &s.trust {
        KeyTrust::Prompt { offered } => {
            return Some(SignInStage::KeyTrust {
                instance,
                offered: offered.clone(),
                pinned: None,
            });
        },
        KeyTrust::Changed { pinned, offered } if !managed => {
            return Some(SignInStage::KeyTrust {
                instance,
                offered: offered.clone(),
                pinned: Some(pinned.clone()),
            });
        },
        KeyTrust::Checking | KeyTrust::Trusted { .. } | KeyTrust::Changed { .. } => {},
    }
    let hold = match &s.sync {
        SyncState::Stopped {
            stop: SyncStop::BuildRefused { missing },
        } => SyncHold::BuildRefused {
            missing: missing
                .iter()
                .map(|feature| format!("{feature:?}").to_lowercase())
                .collect(),
        },
        // Why: once a manifest has applied, a later sync is the frame's.
        _ if s.features.is_some() => return None,
        SyncState::Synced { .. }
        | SyncState::Stopped {
            stop: SyncStop::SignedOut,
        } => return None,
        SyncState::NotStarted
        | SyncState::Syncing
        | SyncState::Stopped {
            stop: SyncStop::AwaitingKeyTrust,
        } => SyncHold::Syncing,
        SyncState::Stopped {
            stop: SyncStop::KeyChanged | SyncStop::ManagedKeyMismatch,
        } => SyncHold::Failed(SyncCause::BadSignature),
        SyncState::Failed { fault, .. } => failed(fault),
    };
    Some(SignInStage::Sync { instance, hold })
}

const fn failed(fault: &SyncFault) -> SyncHold {
    SyncHold::Failed(match fault {
        SyncFault::PinUnwritable => return SyncHold::PinUnwritable,
        SyncFault::Unreachable => SyncCause::Unreachable,
        SyncFault::SignatureInvalid => SyncCause::BadSignature,
        SyncFault::Incompatible => SyncCause::Incompatible,
        SyncFault::Refused => SyncCause::Refused,
        SyncFault::Modes { .. } => SyncCause::Service,
        SyncFault::PinUnreadable => SyncCause::PinUnreadable,
    })
}
