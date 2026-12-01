//! Phases, faults and errors in sentences: what happened and what to do.

use systemprompt_mobile::{FeatureFault, FeaturePhase, MobileError, SignInFault};

use crate::clock::of_system;
use crate::model::{ListPhase, UNTITLED_SESSION};

/// A feature fault as the sentence a screen shows.
#[must_use]
pub fn fault_words(fault: &FeatureFault) -> String {
    match fault {
        FeatureFault::CredentialRefused => {
            "The instance no longer accepts this sign-in. Sign in again.".to_owned()
        },
        FeatureFault::Forbidden { .. } => "The instance does not allow this for you.".to_owned(),
        FeatureFault::PolicyDenied => {
            "A policy of the instance refused this. Ask your administrator.".to_owned()
        },
        FeatureFault::NotFound { .. } => "The instance no longer has this.".to_owned(),
        FeatureFault::Limit { .. } => "A limit of the instance refused this.".to_owned(),
        FeatureFault::BelowMinimumVersion => {
            "This app is older than the instance accepts. Update it.".to_owned()
        },
        FeatureFault::Network { .. } => {
            "The instance could not be reached. It is tried again when you retry.".to_owned()
        },
        FeatureFault::Protocol {
            status: Some(status),
        } => {
            format!("The instance answered with an error ({status}). Try again.")
        },
        FeatureFault::Protocol { status: None } => {
            "The instance answered in a way this app does not read. Try again.".to_owned()
        },
    }
}

#[must_use]
pub const fn is_network(fault: &FeatureFault) -> bool {
    matches!(fault, FeatureFault::Network { .. })
}

/// A session's title as a row shows it: the instance's title, unless it is
/// empty or only names the agent (what an untitled session's record
/// holds), when it reads as a new session and the agent goes beside it.
#[must_use]
pub fn session_title(title: &str, agent: &str) -> String {
    let plain = |words: &str| -> String {
        words
            .chars()
            .filter(|c| c.is_alphanumeric())
            .flat_map(char::to_lowercase)
            .collect()
    };
    let title = title.trim();
    if title.is_empty() || plain(title) == plain(agent) {
        UNTITLED_SESSION.to_owned()
    } else {
        title.to_owned()
    }
}

/// A machine's phase as the list phase a screen draws.
#[must_use]
pub fn phase(phase: &FeaturePhase) -> ListPhase {
    match phase {
        FeaturePhase::Loading => ListPhase::Loading,
        FeaturePhase::Empty => ListPhase::Empty,
        FeaturePhase::Content => ListPhase::Content,
        FeaturePhase::Waiting => ListPhase::Waiting,
        FeaturePhase::Stale { since, fault } => ListPhase::Stale {
            since: of_system(*since),
            why: fault_words(fault),
        },
        FeaturePhase::Error { fault } => ListPhase::Error {
            cause: fault_words(fault),
            offline: is_network(fault),
        },
    }
}

/// An exported call's error as a sentence.
#[must_use]
pub fn error_words(error: &MobileError) -> String {
    match error {
        MobileError::SecureStorageUnavailable => {
            "This device has no secure storage the app can keep a sign-in in.".to_owned()
        },
        MobileError::Network => "The instance could not be reached. Try again.".to_owned(),
        MobileError::NotSignedIn => "You are signed out. Sign in again.".to_owned(),
        MobileError::FeatureNotAdmitted { .. } => {
            "The instance does not offer this on the phone.".to_owned()
        },
        MobileError::Faulted { fault } => fault_words(fault),
        other => {
            let words = other.to_string();
            let mut chars = words.chars();
            chars.next().map_or_else(String::new, |first| {
                format!("{}{}.", first.to_uppercase(), chars.as_str())
            })
        },
    }
}

/// Why a sign-in step failed, and what to do.
#[must_use]
pub fn sign_in_fault_words(fault: &SignInFault) -> String {
    let words = match fault {
        SignInFault::UnusableAddress => {
            "That is not an address. Type the instance's address, such as acme.systemprompt.io."
        },
        SignInFault::NotAnInstance => {
            "No instance answers at that address. Check it and try again."
        },
        SignInFault::Unreachable => {
            "The instance could not be reached. Check the connection and try again."
        },
        SignInFault::Incompatible => "This app cannot sign in to that instance. Update the app.",
        SignInFault::Locked { instance } => {
            return format!("Your organisation locks this phone to {instance}. Sign in there.");
        },
        SignInFault::OutOfStep => "The sign-in went out of step. Start again.",
        SignInFault::ForeignRedirect => "The browser came back from somewhere else. Start again.",
        SignInFault::Refused => {
            "The instance refused the sign-in. Try again or ask your administrator."
        },
        SignInFault::CodeExpired => {
            "That code has expired or was used. Get a new code and try again."
        },
        SignInFault::CodeRejected => "That code was never issued. Check it and try again.",
        SignInFault::RateLimited { .. } => "Too many tries. Wait a minute, then try again.",
        SignInFault::Passkey { .. } => {
            "The passkey sign-in did not finish. Use the browser instead."
        },
        SignInFault::Vault { .. } => "This phone could not keep the sign-in securely.",
        SignInFault::NothingKept => "Nothing is kept to restore. Sign in.",
        SignInFault::CertificateRefused { .. } => {
            "The instance's certificate was refused. Ask your administrator."
        },
    };
    words.to_owned()
}
