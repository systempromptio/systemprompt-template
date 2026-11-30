//! The phone's sign-in steps beyond the browser: the ways an instance
//! offers to sign in, the pairing code, the manifest key and the first
//! sync. Each is a plain value the step builders draw; the phone's binding
//! (`phone::gate`) reduces the library's snapshots to them.

/// One of the ways the instance offers to sign in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignInPath {
    Browser,
    Passkey,
    Pairing,
}

/// Why the options are shown again after a session ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignOutNotice {
    SignedOut,
    CredentialRefused,
}

/// Where the pairing-code step stands: the camera's rationale before the
/// system asks, the camera refused, the scanner open, the code typed, or
/// the code being checked.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PairingStep {
    #[default]
    Rationale,
    Denied,
    Scanning,
    Typing,
    Checking,
}

/// Why the instance did not take a pairing code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PairingFault {
    Wrong,
    Expired,
    RateLimited { wait_secs: Option<u64> },
}

/// Why the first sync after signing in failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncCause {
    Unreachable,
    BadSignature,
    Incompatible,
    Refused,
    Service,
    PinUnreadable,
}

/// Where the first sync after signing in stands. `BuildRefused` names the
/// features the instance requires that this build does not include.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SyncHold {
    Syncing,
    Failed(SyncCause),
    PinUnwritable,
    BuildRefused { missing: Vec<String> },
}
