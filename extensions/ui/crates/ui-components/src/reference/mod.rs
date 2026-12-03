//! A reference typed in text to a group or a person: `#group` names a group
//! by its name, `@person` a person or an agent by their handle. Pressing one
//! asks the host to open that conversation.

mod chips;
mod known;
mod scan;
#[cfg(test)]
mod tests;

pub use chips::reference_row;
pub use known::{KnownReferences, set_known, with_known};
pub use scan::{distinct, references, references_known};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Reference {
    Group(String),
    Person(String),
}

impl Reference {
    #[must_use]
    pub fn name(&self) -> &str {
        match self {
            Self::Group(name) | Self::Person(name) => name,
        }
    }

    #[must_use]
    pub fn label(&self) -> String {
        match self {
            Self::Group(name) => format!("#{name}"),
            Self::Person(name) => format!("@{name}"),
        }
    }

    #[must_use]
    pub fn from_row(row: &str) -> Self {
        row.strip_prefix('@').map_or_else(
            || Self::Group(row.strip_prefix('#').unwrap_or(row).to_owned()),
            |name| Self::Person(name.to_owned()),
        )
    }
}
