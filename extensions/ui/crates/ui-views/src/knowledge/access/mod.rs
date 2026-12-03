//! The access panel of a knowledge space or document, as `DynWork` draws it.
//!
//! Who has access and at which level (read, write, manage, or none, which
//! cuts what is inherited), each grant marked inherited or explicit with
//! where it comes from, the inheritance switch whose turning off asks
//! whether to copy what was inherited, adding a person, role or group
//! through the kit's mention field, changing a level, revoking, and the
//! explanation of one person's effective access. A reader without manage
//! sees the list and no controls. A press never changes the panel here; it
//! hands the host a [`KnowledgeAccessIntent`].

mod add;
mod bindings;
mod explain;
mod grants;
mod inherit;
mod model;
mod panel;
mod words;

pub use bindings::knowledge_access_bindings;
pub use model::{
    AccessExplanation, AccessGrantLine, AccessPhase, ExplainStep, ExplainVia, GrantLevel,
    GrantSource, GrantSubject, GrantSubjectKind, KnowledgeAccessView, KnowledgeGrantTarget,
};
pub use panel::{KNOWLEDGE_ACCESS_KEY, knowledge_access};

use systemprompt_ui_components::mention_field::{MentionState, Person};
use systemprompt_ui_components::size_class::SizeClass;

use crate::transcript::RowRef;

/// What a press or a key in the access panel asks the host to do. A row is
/// the grant's subject, by [`GrantSubject::row`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KnowledgeAccessIntent {
    Retry,
    OpenLevels(RowRef),
    SetLevel { row: RowRef, level: GrantLevel },
    Revoke(RowRef),
    OpenKinds,
    ChooseKind(GrantSubjectKind),
    Add,
    InheritOn,
    AskInheritOff,
    InheritOffCopy,
    InheritOffEmpty,
    CancelInheritOff,
    Explain(RowRef),
    CloseExplain,
    DismissFailure,
}

impl KnowledgeAccessIntent {
    // Why: the palette's one level change, the narrowest that still opens
    // the document; the row's menu names every level.
    #[must_use]
    pub const fn set_level(row: RowRef) -> Self {
        Self::SetLevel {
            row,
            level: GrantLevel::Read,
        }
    }
}

/// How the access panel hands an intent to the host's state.
pub type AccessDispatch<S> = fn(&mut S, KnowledgeAccessIntent);

/// The host's lens onto the add field, and its handler.
#[derive(Debug)]
pub struct KnowledgeAccessHost<S> {
    pub add: fn(&mut S) -> &mut MentionState,
    pub send: AccessDispatch<S>,
}

impl<S> Clone for KnowledgeAccessHost<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for KnowledgeAccessHost<S> {}

/// What the panel draws from beside its view: the add field, the people,
/// roles or groups it offers for the chosen kind, and the size class.
#[derive(Debug, Clone, Copy)]
pub struct KnowledgeAccessFields<'a> {
    pub add: &'a MentionState,
    pub found: &'a [Person],
    pub size: SizeClass,
}
