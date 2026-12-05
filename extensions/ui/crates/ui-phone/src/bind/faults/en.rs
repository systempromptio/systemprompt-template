//! What went wrong on the phone, in English.

use super::FaultWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: FaultWords) -> &'static str {
    match key {
        FaultWords::CredentialRefused => {
            "The instance no longer accepts this sign-in. Sign in again."
        },
        FaultWords::Forbidden => "The instance does not allow this for you.",
        FaultWords::PolicyDenied => {
            "A policy of the instance refused this. Ask your administrator."
        },
        FaultWords::NotFound => "The instance no longer has this.",
        FaultWords::Limit => "A limit of the instance refused this.",
        FaultWords::BelowMinimumVersion => {
            "This app is older than the instance accepts. Update it."
        },
        FaultWords::Network => "The instance could not be reached.",
        FaultWords::ProtocolStatus => "The instance answered with an error ({{status}}).",
        FaultWords::Protocol => "The instance answered in a way this app does not read.",
        FaultWords::NoSecureStorage => {
            "This device has no secure storage the app can keep a sign-in in."
        },
        FaultWords::SignedOut => "You are signed out. Sign in again.",
        FaultWords::NotOnPhone => "The instance does not offer this on the phone.",
        FaultWords::AddressUnusable => {
            "That is not an address. Type the instance's address, such as acme.systemprompt.io."
        },
        FaultWords::NotAnInstance => "No instance answers at that address. Check it and try again.",
        FaultWords::Unreachable => {
            "The instance could not be reached. Check the connection and try again."
        },
        FaultWords::Incompatible => "This app cannot sign in to that instance. Update the app.",
        FaultWords::Locked => "Your organisation locks this phone to {{instance}}. Sign in there.",
        FaultWords::OutOfStep => "The sign-in went out of step. Start again.",
        FaultWords::ForeignRedirect => "The browser came back from somewhere else. Start again.",
        FaultWords::SignInRefused => {
            "The instance refused the sign-in. Try again or ask your administrator."
        },
        FaultWords::CodeExpired => {
            "That code has expired or was used. Get a new code and try again."
        },
        FaultWords::CodeRejected => "That code was never issued. Check it and try again.",
        FaultWords::RateLimited => "Too many tries. Wait a minute, then try again.",
        FaultWords::Passkey => "The passkey sign-in did not finish. Use the browser instead.",
        FaultWords::Vault => "This phone could not keep the sign-in securely.",
        FaultWords::NothingKept => "Nothing is kept to restore. Sign in.",
        FaultWords::CertificateRefused => {
            "The instance's certificate was refused. Ask your administrator."
        },
        FaultWords::PolicyUnsigned => {
            "The instance's policy did not carry its signature. Ask your administrator."
        },
        FaultWords::PolicyUnreadable => {
            "This app cannot read the instance's policy. Update the app."
        },
        FaultWords::PolicyRefused => {
            "The instance refused to send its policy. Sign in again or ask your administrator."
        },
        FaultWords::ModesUnknown => "The instance could not say what this phone may do. Try again.",
        FaultWords::KeyNotKept => "This phone could not keep the instance's key securely.",
        FaultWords::PolicyStale => {
            "The instance could not be reached; the last policy it sent applies."
        },
        FaultWords::AttachmentUploading => {
            "An attachment is still uploading. Send when it is done."
        },
        FaultWords::AttachmentRefused => "An attachment was refused. Remove it to send.",
        FaultWords::AttachmentsFirstOnly => "Attachments go with the first message only.",
        FaultWords::AgentStopped => "The agent stopped before it finished.",
        FaultWords::AgentNotStarted => "The instance could not start the agent in its sandbox.",
        FaultWords::AgentTimedOut => "The agent did not answer in time.",
        FaultWords::WroteTooMuch => "The agent wrote more than the session allows.",
        FaultWords::SessionError => "The session stopped with an error.",
        FaultWords::RemoteUserAtLimit => {
            "You already have as many remote sessions as you may; end one to start another."
        },
        FaultWords::RemoteNodeAtLimit => {
            "The instance is running as many remote sessions as it can; try again shortly."
        },
        FaultWords::RemoteNotRunning => "This session is no longer running.",
        FaultWords::RemoteOtherNode => {
            "This session is kept on another server of the instance; try again shortly."
        },
        FaultWords::NoReply => "The session ended without a reply.",
        FaultWords::RunsNotOnPhone => "Runs cannot be started from the phone.",
        FaultWords::RemoteNotEnabled => "Remote runs are not enabled on this instance.",
        FaultWords::NoSandbox => "The instance has no sandbox to run in.",
        FaultWords::RemoteOffByInstance => "The instance has turned remote runs off.",
        FaultWords::RemoteOffByAdmin => "Your administrator has turned remote runs off.",
        FaultWords::RunStarted => "The run started.",
        FaultWords::DictationUnavailable => "Dictation is not available on this phone.",
        FaultWords::DictationNoMic => {
            "Dictation needs the microphone. Allow it in the phone's settings."
        },
        FaultWords::PushTokenUnusable => "The phone gave a push token the app cannot use.",
    }
}
