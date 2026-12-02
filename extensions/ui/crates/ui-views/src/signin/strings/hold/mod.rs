//! The words of the steps that hold the person on the gate and the flow's
//! command names, one table per language.

use super::grouped;
use super::problem::Said;
use crate::signin::{PairingFault, SyncCause};

use systemprompt_ui_components::locale::{Catalogue, Locale, Plural};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    /// A word a sign-in hold or command shows.
    pub(crate) enum HoldWords {
        CmdBegin,
        CmdSubmit,
        CmdChoose,
        CmdBrowser,
        CmdCopy,
        CmdBack,
        CmdRetry,
        CmdContinue,
        CmdChooseBrowser,
        CmdChoosePasskey,
        CmdChoosePairing,
        CmdScan,
        CmdType,
        CmdSubmitCode,
        CmdTrust,
        CmdSignOut,
        CmdUpdate,
        Managed,
        ManagedBody,
        Restoring,
        Opening,
        OptionsBody,
        Passkey,
        Pairing,
        PairingTitle,
        CameraBody,
        Scan,
        ScanAgain,
        TypeCode,
        Scanning,
        ScanningBody,
        CameraDenied,
        CameraDeniedCause,
        CameraDeniedNext,
        CodeField,
        CodeHint,
        CheckCode,
        CheckingCode,
        KeyTitle,
        KeyChanged,
        KeyChangedCause,
        KeyChangedNext,
        Offered,
        Pinned,
        Trust,
        TrustNew,
        SignOut,
        Sync,
        SyncFailed,
        PinUnwritable,
        BuildRefused,
        SignedOut,
        CredentialRefused,
        Options,
        RestoringBody,
        KeyBody,
        KeyLine,
        Syncing,
        BuildRefusedBody,
        BuildRefusedNext,
        PinUnwritableCause,
        PinUnwritableNext,
        SyncUnreachable,
        SyncUnreachableNext,
        SyncBadSignature,
        SyncBadSignatureNext,
        SyncIncompatible,
        SyncIncompatibleNext,
        SyncRefused,
        SyncRefusedNext,
        SyncService,
        SyncServiceNext,
        SyncPinUnreadable,
        SyncPinUnreadableNext,
        PairingWrong,
        PairingExpired,
        PairingWaitOne,
        PairingWaitOther,
        PairingWaitMinute,
    }
}

impl Catalogue for HoldWords {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}

#[must_use]
pub(crate) fn key_line(locale: Locale, which: &str, fingerprint: &str) -> String {
    HoldWords::KeyLine.say(
        locale,
        &[("which", which), ("fingerprint", &grouped(fingerprint))],
    )
}

#[must_use]
pub(crate) fn build_refused(locale: Locale, instance: &str, missing: &[String]) -> String {
    HoldWords::BuildRefusedBody.say(
        locale,
        &[("instance", instance), ("missing", &missing.join(", "))],
    )
}

#[must_use]
pub(crate) fn sync_cause(locale: Locale, cause: SyncCause) -> Said {
    let (said, next) = match cause {
        SyncCause::Unreachable => (HoldWords::SyncUnreachable, HoldWords::SyncUnreachableNext),
        SyncCause::BadSignature => (HoldWords::SyncBadSignature, HoldWords::SyncBadSignatureNext),
        SyncCause::Incompatible => (HoldWords::SyncIncompatible, HoldWords::SyncIncompatibleNext),
        SyncCause::Refused => (HoldWords::SyncRefused, HoldWords::SyncRefusedNext),
        SyncCause::Service => (HoldWords::SyncService, HoldWords::SyncServiceNext),
        SyncCause::PinUnreadable => (
            HoldWords::SyncPinUnreadable,
            HoldWords::SyncPinUnreadableNext,
        ),
    };
    (said.text(locale), next.text(locale))
}

#[must_use]
pub(crate) fn pairing_fault(locale: Locale, fault: PairingFault) -> String {
    match fault {
        PairingFault::Wrong => HoldWords::PairingWrong.text(locale).to_owned(),
        PairingFault::Expired => HoldWords::PairingExpired.text(locale).to_owned(),
        PairingFault::RateLimited {
            wait_secs: Some(secs),
        } => Plural::new(HoldWords::PairingWaitOne, HoldWords::PairingWaitOther).say(
            locale,
            secs,
            &[],
        ),
        PairingFault::RateLimited { wait_secs: None } => {
            HoldWords::PairingWaitMinute.text(locale).to_owned()
        },
    }
}

#[cfg(test)]
mod tests {
    use super::HoldWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<HoldWords>();
    }
}
