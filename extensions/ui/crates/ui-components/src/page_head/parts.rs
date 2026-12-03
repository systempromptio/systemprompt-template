//! Which parts of the workspace bar show at a size class.

use crate::size_class::SizeClass;

/// Which parts a bar draws at a size class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BarParts {
    pub badge: bool,
    pub status: bool,
    pub inline_actions: bool,
}

impl BarParts {
    #[must_use]
    pub const fn at(size: SizeClass) -> Self {
        let roomy = !size.is_compact();
        Self {
            badge: roomy,
            status: roomy,
            inline_actions: roomy,
        }
    }
}
