//! Which folder the local sync uses as its base, as the settings pane shows it:
//! the folder the user chose, else the product's default under Documents. A
//! preference that does not decode keeps the sync off rather than falling back.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::path::{Path, PathBuf};

use systemprompt::drive::default_drive_root;

/// The base folder of the local sync.
///
/// `Unknown` is no choice and no Documents directory to put the default in;
/// `Unreadable` is a stored choice that does not decode. In both the sync is
/// off.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SyncFolder {
    Chosen(PathBuf),
    Default(PathBuf),
    Unknown,
    Unreadable,
}

impl SyncFolder {
    #[must_use]
    pub fn resolve<E>(chosen: Result<Option<PathBuf>, &E>, default: Option<&Path>) -> Self {
        match chosen {
            Ok(Some(folder)) => Self::Chosen(folder),
            Ok(None) => default.map_or(Self::Unknown, |default| {
                Self::Default(default.to_path_buf())
            }),
            Err(_) => Self::Unreadable,
        }
    }

    #[must_use]
    pub fn path(&self) -> Option<&Path> {
        match self {
            Self::Chosen(path) | Self::Default(path) => Some(path),
            Self::Unknown | Self::Unreadable => None,
        }
    }

    #[must_use]
    pub const fn can_reset(&self) -> bool {
        matches!(self, Self::Chosen(_) | Self::Unreadable)
    }
}

#[must_use]
pub fn default_folder(documents: Option<&Path>, product: &str) -> Option<PathBuf> {
    documents.map(|documents| default_drive_root(documents, product))
}
