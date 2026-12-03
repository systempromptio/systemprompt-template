//! What a press or a key on the session list, the transcript, the composer
//! or one message asks for.

use crate::row::RowRef;

/// What a press or a key in a Conversation view asks the section to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConversationIntent {
    Refresh,
    MoreSessions,
    ShowArchived(bool),
    OpenSession(RowRef),
    OpenMenu(RowRef),
    CloseMenu,
    StartRename(RowRef),
    CommitRename,
    CancelRename,
    Archive(RowRef),
    Restore(RowRef),
    AskDelete(RowRef),
    ConfirmDelete,
    CancelDelete,
    // Why: nothing open, so the composer starts a conversation.
    NewChat,
    // Why: a conversation with this agent, open before anything is said.
    StartWith(String),
    Send,
    Stop,
    RetrySend,
    ToggleTools(usize),
    OpenArtifact(RowRef),
    // Why: the reader scrolled up from the newest line, or came back to it.
    ScrolledAway,
    ScrolledToLatest,
    JumpToLatest,
    OpenAgents,
    PickAgent(String),
    OpenMentions,
    PickMention(RowRef),
    CloseSheet,
    Attach,
    Detach(usize),
    // Why: an empty conversation's suggestion becomes the draft.
    Suggest(String),
    OpenMessageMenu(usize),
    CloseMessageMenu,
    Copy(usize),
    SelectText(usize),
    CloseSelect,
    Retry(usize),
    EditResend(usize),
    Revert(usize),
    DismissNotice,
}
