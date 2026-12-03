//! The words of a failed step: each failure's title, its cause and the next
//! step, and the address field's two refusals.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::SignInWords as W;
use crate::signin::{AddressProblem, SignInProblem};

// Why: a cause said beside its next step, both in the person's language.
pub(crate) type Said = (&'static str, &'static str);

#[must_use]
pub(crate) const fn address_problem(problem: AddressProblem) -> W {
    match problem {
        AddressProblem::Empty => W::AddressEmpty,
        AddressProblem::NotAnInstance => W::AddressNotAnInstance,
    }
}

const fn fixed(problem: &SignInProblem) -> Option<(W, W, W)> {
    Some(match problem {
        SignInProblem::Refused => (W::RefusedTitle, W::RefusedCause, W::RefusedNext),
        SignInProblem::CodeExpired => (W::ExpiredTitle, W::ExpiredCause, W::ExpiredNext),
        SignInProblem::Offline => (W::OfflineTitle, W::OfflineCause, W::OfflineNext),
        SignInProblem::Incompatible => (
            W::IncompatibleTitle,
            W::IncompatibleCause,
            W::IncompatibleNext,
        ),
        SignInProblem::RateLimited => {
            (W::RateLimitedTitle, W::RateLimitedCause, W::RateLimitedNext)
        },
        SignInProblem::Insecure => (W::InsecureTitle, W::InsecureCause, W::InsecureNext),
        SignInProblem::NoHarnessHost => (W::NoHostTitle, W::NoHostCause, W::NoHostNext),
        SignInProblem::NotEnabled => (W::NotEnabledTitle, W::NotEnabledCause, W::NotEnabledNext),
        SignInProblem::Unexpected => (W::UnexpectedTitle, W::UnexpectedCause, W::UnexpectedNext),
        SignInProblem::Denied => (W::DeniedTitle, W::DeniedCause, W::DeniedNext),
        SignInProblem::AccountsUnavailable => (W::AccountsTitle, W::AccountsCause, W::AccountsNext),
        SignInProblem::Unreachable { .. }
        | SignInProblem::CleartextRefused { .. }
        | SignInProblem::CertificateRefused { .. }
        | SignInProblem::UpdateFailed { .. } => return None,
    })
}

#[must_use]
pub(crate) fn problem(
    locale: Locale,
    problem: &SignInProblem,
) -> (&'static str, String, &'static str) {
    if let Some((title, cause, next)) = fixed(problem) {
        return (
            title.text(locale),
            cause.text(locale).to_owned(),
            next.text(locale),
        );
    }
    let (title, cause, next) = match problem {
        SignInProblem::Unreachable { address } => (
            W::UnreachableTitle,
            W::UnreachableCause.say(locale, &[("address", address)]),
            W::UnreachableNext,
        ),
        SignInProblem::CleartextRefused { address } => (
            W::CleartextTitle,
            W::CleartextCause.say(locale, &[("address", address)]),
            W::CleartextNext,
        ),
        SignInProblem::CertificateRefused { address } => (
            W::CertificateTitle,
            W::CertificateCause.say(locale, &[("address", address)]),
            W::CertificateNext,
        ),
        SignInProblem::UpdateFailed { reason } => (
            W::UpdateFailedTitle,
            reason.trim_end_matches('.').to_owned(),
            W::UpdateFailedNext,
        ),
        _ => (
            W::UnexpectedTitle,
            W::UnexpectedCause.text(locale).to_owned(),
            W::UnexpectedNext,
        ),
    };
    (title.text(locale), cause, next.text(locale))
}
