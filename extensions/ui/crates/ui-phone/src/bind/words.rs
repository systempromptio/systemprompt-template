//! Phases, faults and errors as what a screen says: each fault of the
//! client is one key of the phone's fault words, worded in the language the
//! phone is in; a call that failed outside any screen crosses from its
//! thread typed and is worded where the state hears it.

use systemprompt_mobile::{FeatureFault, FeaturePhase, MobileError, SignInFault};
use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::faults::FaultWords as F;
use crate::clock::of_system;
use crate::model::ListPhase;

// Why: A feature fault as the sentence a screen shows.
#[must_use]
pub fn fault_words(locale: Locale, fault: &FeatureFault) -> String {
    let key = match fault {
        FeatureFault::CredentialRefused => F::CredentialRefused,
        FeatureFault::Forbidden { .. } => F::Forbidden,
        FeatureFault::PolicyDenied => F::PolicyDenied,
        FeatureFault::NotFound { .. } => F::NotFound,
        FeatureFault::Limit { .. } => F::Limit,
        FeatureFault::BelowMinimumVersion => F::BelowMinimumVersion,
        FeatureFault::Network { .. } => F::Network,
        FeatureFault::Protocol {
            status: Some(status),
        } => {
            return F::ProtocolStatus.say(locale, &[("status", &status.to_string())]);
        },
        FeatureFault::Protocol { status: None } => F::Protocol,
    };
    key.text(locale).to_owned()
}

#[must_use]
pub(super) const fn is_network(fault: &FeatureFault) -> bool {
    matches!(fault, FeatureFault::Network { .. })
}

// Why: A machine's phase as the list phase a screen draws.
#[must_use]
pub fn phase(locale: Locale, phase: &FeaturePhase) -> ListPhase {
    match phase {
        FeaturePhase::Loading => ListPhase::Loading,
        FeaturePhase::Empty => ListPhase::Empty,
        FeaturePhase::Content => ListPhase::Content,
        FeaturePhase::Waiting => ListPhase::Waiting,
        FeaturePhase::Stale { since, fault } => ListPhase::Stale {
            since: of_system(*since),
            why: fault_words(locale, fault),
        },
        FeaturePhase::Error { fault } => ListPhase::Error {
            cause: fault_words(locale, fault),
            offline: is_network(fault),
        },
    }
}

/// A call that failed outside any screen's own state, as it crosses from
/// the client's thread: typed, and worded where the state hears it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    Known(F),
    Fault(FeatureFault),
    // Why: core words an error this app has no key for.
    Core(String),
}

impl Failure {
    #[must_use]
    pub fn of(error: &MobileError) -> Self {
        match error {
            MobileError::SecureStorageUnavailable => Self::Known(F::NoSecureStorage),
            MobileError::Network => Self::Known(F::Unreachable),
            MobileError::NotSignedIn => Self::Known(F::SignedOut),
            MobileError::FeatureNotAdmitted { .. } => Self::Known(F::NotOnPhone),
            MobileError::Faulted { fault } => Self::Fault(fault.clone()),
            other => {
                let words = other.to_string();
                let mut chars = words.chars();
                Self::Core(chars.next().map_or_else(String::new, |first| {
                    format!("{}{}.", first.to_uppercase(), chars.as_str())
                }))
            },
        }
    }

    #[must_use]
    pub fn text(&self, locale: Locale) -> String {
        match self {
            Self::Known(key) => key.text(locale).to_owned(),
            Self::Fault(fault) => fault_words(locale, fault),
            Self::Core(words) => words.clone(),
        }
    }
}

// Why: a host words an error before any state (and so any language) exists.
#[must_use]
pub fn error_words(error: &MobileError) -> String {
    Failure::of(error).text(Locale::En)
}

// Why: Why a sign-in step failed, and what to do.
#[must_use]
pub fn sign_in_fault_words(locale: Locale, fault: &SignInFault) -> String {
    let key = match fault {
        SignInFault::UnusableAddress => F::AddressUnusable,
        SignInFault::NotAnInstance => F::NotAnInstance,
        SignInFault::Unreachable => F::Unreachable,
        SignInFault::Incompatible => F::Incompatible,
        SignInFault::Locked { instance } => {
            return F::Locked.say(locale, &[("instance", instance)]);
        },
        SignInFault::OutOfStep => F::OutOfStep,
        SignInFault::ForeignRedirect => F::ForeignRedirect,
        SignInFault::Refused => F::SignInRefused,
        SignInFault::CodeExpired => F::CodeExpired,
        SignInFault::CodeRejected => F::CodeRejected,
        SignInFault::RateLimited { .. } => F::RateLimited,
        SignInFault::Passkey { .. } => F::Passkey,
        SignInFault::Vault { .. } => F::Vault,
        SignInFault::NothingKept => F::NothingKept,
        SignInFault::CertificateRefused { .. } => F::CertificateRefused,
    };
    key.text(locale).to_owned()
}
