//! What went wrong, typed until a screen says it: one key per fault the
//! instance, the sign-in, a run, a send or the device can report, worded in
//! each language, so no adapter writes a sentence of its own.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    pub enum FaultWords {
        CredentialRefused,
        Forbidden,
        PolicyDenied,
        NotFound,
        Limit,
        BelowMinimumVersion,
        Network,
        ProtocolStatus,
        Protocol,
        NoSecureStorage,
        SignedOut,
        NotOnPhone,
        AddressUnusable,
        NotAnInstance,
        Unreachable,
        Incompatible,
        Locked,
        OutOfStep,
        ForeignRedirect,
        SignInRefused,
        CodeExpired,
        CodeRejected,
        RateLimited,
        Passkey,
        Vault,
        NothingKept,
        CertificateRefused,
        PolicyUnsigned,
        PolicyUnreadable,
        PolicyRefused,
        ModesUnknown,
        KeyNotKept,
        PolicyStale,
        AttachmentUploading,
        AttachmentRefused,
        AttachmentsFirstOnly,
        AgentStopped,
        AgentNotStarted,
        AgentTimedOut,
        WroteTooMuch,
        SessionError,
        RemoteUserAtLimit,
        RemoteNodeAtLimit,
        RemoteNotRunning,
        RemoteOtherNode,
        NoReply,
        RunsNotOnPhone,
        RemoteNotEnabled,
        NoSandbox,
        RemoteOffByInstance,
        RemoteOffByAdmin,
        RunStarted,
        DictationUnavailable,
        DictationNoMic,
        PushTokenUnusable,
    }
}

impl Catalogue for FaultWords {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}
