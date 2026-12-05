//! The remote-control protocol the desktop and a paired phone share: the
//! bytes both ends mix into every handshake and the scheme a pairing code
//! begins with.
//!
//! Each host builds core's `RemoteProtocol` from these; the two interoperate
//! only on the same values, so a change here unpairs every phone.

pub const REMOTE_PROLOGUE: &[u8] = b"dynwork-remote";
pub const PAIRING_SCHEME: &str = "dynwork://pair#";
