//! The access a join grants, the mode a session holds and the presence
//! state that mode announces.

/// The caller's access to a document, weakest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CollabAccess {
    View,
    Comment,
    Edit,
    Share,
    Own,
}

impl CollabAccess {
    #[must_use]
    pub fn permits(self, needed: Self) -> bool {
        self >= needed
    }
}

/// The mode a live session is joined in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CollabMode {
    Edit,
    Comment,
    View,
}

impl CollabMode {
    // Why: a viewer below edit access joins in comment mode, then view, as
    // the web workspace does on each refusal.
    #[must_use]
    pub const fn fallback(self) -> Option<Self> {
        match self {
            Self::Edit => Some(Self::Comment),
            Self::Comment => Some(Self::View),
            Self::View => None,
        }
    }

    #[must_use]
    pub const fn presence(self) -> PresenceMode {
        match self {
            Self::Edit => PresenceMode::Editing,
            Self::Comment => PresenceMode::Commenting,
            Self::View => PresenceMode::Viewing,
        }
    }
}

/// What a participant is doing in the document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PresenceMode {
    Viewing,
    Commenting,
    Editing,
}
