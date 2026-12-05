//! The extension destinations a signed-in harness offers (Drive, Brain and
//! Governance) and whether the instance admits each one.
//!
//! A destination the instance admits is drawn as usual. One it states it
//! does not admit is drawn disabled, with one line the surface words from
//! the [`NotAdmittedReason`]. One it says nothing about (an instance older
//! than the statement) is drawn as it always was.
//!
//! `ExtensionDestination::ALL` lists every destination in the order the
//! surface lists them, and `extension_id` is the id the instance names each
//! by. `DestinationAdmission::opens` says whether the surface lets the
//! person open a destination: an unstated one opens as it did before the
//! instance could say. `DestinationsModel::unstated` is every destination
//! unstated, what a surface shows before any instance has said anything.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

/// An extension destination of the harness.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ExtensionDestination {
    Drive,
    Brain,
    Governance,
}

impl ExtensionDestination {
    pub const ALL: [Self; 3] = [Self::Drive, Self::Brain, Self::Governance];

    #[must_use]
    pub const fn extension_id(self) -> &'static str {
        match self {
            Self::Drive => "drive",
            Self::Brain => "brain",
            Self::Governance => "governance",
        }
    }
}

/// Why the instance does not admit a destination.
///
/// `HostWithheld`: the instance does not serve this app's host at all.
/// `ExtensionNotAdmitted`: it serves the host but does not admit this
/// extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NotAdmittedReason {
    HostWithheld,
    ExtensionNotAdmitted,
}

/// One destination as the instance states it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DestinationAdmission {
    Admitted,
    NotAdmitted(NotAdmittedReason),
    Unstated,
}

impl DestinationAdmission {
    #[must_use]
    pub const fn opens(self) -> bool {
        !matches!(self, Self::NotAdmitted(_))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DestinationEntry {
    pub destination: ExtensionDestination,
    pub admission: DestinationAdmission,
}

/// The destinations the title bar and sidebar list, each with its admission.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DestinationsModel {
    pub entries: Vec<DestinationEntry>,
}

impl DestinationsModel {
    #[must_use]
    pub fn unstated() -> Self {
        Self::from_fn(|_| DestinationAdmission::Unstated)
    }

    #[must_use]
    pub fn from_fn(admission: impl Fn(ExtensionDestination) -> DestinationAdmission) -> Self {
        Self {
            entries: ExtensionDestination::ALL
                .into_iter()
                .map(|destination| DestinationEntry {
                    destination,
                    admission: admission(destination),
                })
                .collect(),
        }
    }

    #[must_use]
    pub fn admission(&self, destination: ExtensionDestination) -> DestinationAdmission {
        self.entries
            .iter()
            .find(|entry| entry.destination == destination)
            .map_or(DestinationAdmission::Unstated, |entry| entry.admission)
    }
}
