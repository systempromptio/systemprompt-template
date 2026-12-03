//! How a section names one of its rows: a typed reference a host mints from
//! its own identifier and reads back, never a bare string.

use std::fmt;

/// A row by its key: a routine, a credential, a run, a transcript line.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct RowRef(pub String);

impl RowRef {
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for RowRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
