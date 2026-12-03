//! How core's remote faults and refusals read on the phone's remote pages.

use systemprompt_mobile::{LinkFault, PairedReply, PairingRefusal, PairingRejection, RemoteFault};

use crate::state::remote::{RemoteActionFault, RemotePairFailure};

pub(super) const fn action_fault(fault: &RemoteFault) -> RemoteActionFault {
    match fault {
        RemoteFault::NotPaired => RemoteActionFault::NotPaired,
        RemoteFault::Refused { .. } => RemoteActionFault::Refused,
        RemoteFault::Link { .. } | RemoteFault::Internal => RemoteActionFault::Link,
    }
}

// Why: a code the phone refuses before dialing is either out of date or not
// a code it can read; the instance it names is checked when it pairs.
pub(super) const fn refusal_failure(refusal: &PairingRefusal) -> RemotePairFailure {
    match refusal {
        PairingRefusal::Expired => RemotePairFailure::Expired,
        PairingRefusal::NotAPairingCode
        | PairingRefusal::Malformed { .. }
        | PairingRefusal::Incompatible { .. }
        | PairingRefusal::InstanceRefused => RemotePairFailure::Unreadable,
    }
}

pub(super) const fn pair_failure(fault: &RemoteFault) -> RemotePairFailure {
    match fault {
        RemoteFault::Link {
            fault: LinkFault::PairingRejected { rejection },
        } => match rejection {
            PairingRejection::Expired => RemotePairFailure::Expired,
            PairingRejection::Used | PairingRejection::PeerTaken => RemotePairFailure::AlreadyUsed,
            PairingRejection::Token
            | PairingRejection::Instance
            | PairingRejection::Cancelled
            | PairingRejection::DeviceLimit => RemotePairFailure::Unreadable,
        },
        RemoteFault::Link {
            fault: LinkFault::Network | LinkFault::Relay { .. } | LinkFault::Closed { .. },
        }
        | RemoteFault::Internal => RemotePairFailure::RelayUnreachable,
        RemoteFault::Link { .. } | RemoteFault::NotPaired | RemoteFault::Refused { .. } => {
            RemotePairFailure::Unreadable
        },
    }
}

// Why: the phone's approve answers this one request, as DynWork's phone does;
// it never widens to "always".
pub(super) const fn reply(allow: bool) -> PairedReply {
    if allow {
        PairedReply::Once
    } else {
        PairedReply::Reject
    }
}
