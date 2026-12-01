//! From the shared library's session to what the shared frame draws: the
//! account line's instance and live sync state, whether anyone is signed in,
//! and the features the instance admits, which pick the destinations.

use std::time::SystemTime;

use chrono::{DateTime, Utc};
use systemprompt_mobile::{
    Feature, InstanceFacts, SessionSnapshot, SyncFault, SyncState, SyncStop,
};
use systemprompt_screens::governance::{Ago, InstanceName, SyncFailure, SyncLine, ago};

/// The session as the shell reads it. The default is nobody signed in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhoneSession {
    pub signed_in: bool,
    pub instance: Option<InstanceName>,
    pub sync: SyncLine,
    pub admitted: Vec<Feature>,
}

impl Default for PhoneSession {
    fn default() -> Self {
        Self {
            signed_in: false,
            instance: None,
            sync: SyncLine::SignedOut,
            admitted: Vec::new(),
        }
    }
}

#[must_use]
pub fn session(snapshot: &SessionSnapshot, now: SystemTime) -> PhoneSession {
    if snapshot.signed_out.is_some() {
        return PhoneSession::default();
    }
    PhoneSession {
        signed_in: true,
        instance: Some(instance_name(&snapshot.instance)),
        sync: sync_line(&snapshot.sync, now),
        admitted: snapshot
            .features
            .as_ref()
            .map(|features| features.admitted.clone())
            .unwrap_or_default(),
    }
}

#[must_use]
pub fn instance_name(instance: &InstanceFacts) -> InstanceName {
    match instance.display_name.as_deref().map(str::trim) {
        Some(label) if !label.is_empty() => InstanceName::Label(label.to_owned()),
        _ => InstanceName::Host(host(&instance.address)),
    }
}

fn host(address: &str) -> String {
    let rest = address.split_once("://").map_or(address, |(_, rest)| rest);
    rest.split(['/', '?', '#'])
        .next()
        .unwrap_or(rest)
        .to_owned()
}

fn since(at: SystemTime, now: SystemTime) -> Ago {
    ago(DateTime::<Utc>::from(at), DateTime::<Utc>::from(now))
}

#[must_use]
pub fn sync_line(sync: &SyncState, now: SystemTime) -> SyncLine {
    match sync {
        SyncState::NotStarted => SyncLine::Waiting,
        SyncState::Syncing => SyncLine::Syncing,
        SyncState::Synced { at, .. } => SyncLine::Synced {
            ago: since(*at, now),
        },
        SyncState::Stopped { stop } => stopped(stop),
        SyncState::Failed { fault, last_synced } => SyncLine::Failed {
            kind: failure(fault),
            ago: last_synced.map_or(Ago::JustNow, |at| since(at, now)),
        },
    }
}

// Why: a sync stopped for the person's decision (a key to trust) waits on
// them; a changed key or a build the instance refuses is a failure with its
// own fix, and the stop is now.
const fn stopped(stop: &SyncStop) -> SyncLine {
    match stop {
        SyncStop::AwaitingKeyTrust => SyncLine::Waiting,
        SyncStop::SignedOut => SyncLine::SignedOut,
        SyncStop::KeyChanged | SyncStop::ManagedKeyMismatch => SyncLine::Failed {
            kind: SyncFailure::KeyChanged,
            ago: Ago::JustNow,
        },
        SyncStop::BuildRefused { .. } => SyncLine::Failed {
            kind: SyncFailure::Invalid,
            ago: Ago::JustNow,
        },
    }
}

const fn failure(fault: &SyncFault) -> SyncFailure {
    match fault {
        SyncFault::Unreachable => SyncFailure::Unreachable,
        SyncFault::SignatureInvalid => SyncFailure::BadSignature,
        SyncFault::Incompatible => SyncFailure::Invalid,
        SyncFault::Refused => SyncFailure::Refused,
        SyncFault::Modes { .. } => SyncFailure::Service,
        SyncFault::PinUnreadable | SyncFault::PinUnwritable => SyncFailure::Insecure,
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use systemprompt_mobile::VersionFloors;

    use super::*;

    fn facts(address: &str, name: Option<&str>) -> InstanceFacts {
        InstanceFacts {
            address: address.to_owned(),
            display_name: name.map(str::to_owned),
            sign_in_hint: None,
            attachments: None,
            floors: VersionFloors {
                ios: None,
                android: None,
            },
        }
    }

    #[test]
    fn an_instance_is_named_by_its_label_else_its_host() {
        assert_eq!(
            instance_name(&facts("https://acme.example/app", Some("Acme"))),
            InstanceName::Label("Acme".to_owned())
        );
        assert_eq!(
            instance_name(&facts("https://acme.example:8443/app?x", Some(" "))),
            InstanceName::Host("acme.example:8443".to_owned())
        );
    }

    #[test]
    fn a_sync_reads_as_the_line_the_frame_draws() {
        let now = SystemTime::UNIX_EPOCH + Duration::from_secs(10_000);
        let at = now - Duration::from_secs(120);
        assert_eq!(
            sync_line(&SyncState::Synced { at, etag: None }, now),
            SyncLine::Synced {
                ago: Ago::Minutes(2)
            }
        );
        assert_eq!(sync_line(&SyncState::NotStarted, now), SyncLine::Waiting);
        assert_eq!(
            sync_line(
                &SyncState::Failed {
                    fault: SyncFault::Unreachable,
                    last_synced: None,
                },
                now
            ),
            SyncLine::Failed {
                kind: SyncFailure::Unreachable,
                ago: Ago::JustNow
            }
        );
    }
}
