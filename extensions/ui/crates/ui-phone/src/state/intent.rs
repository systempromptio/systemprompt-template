//! What a press asks the client to do: one intent per call, queued by the
//! state and run by the live client in order.

use systemprompt_identifiers::{CallId, ContextId};
use systemprompt_ui_sections::approvals::Verdict;
use systemprompt_ui_sections::conversation::SessionChange;

use super::{governance, knowledge, library};
use crate::route::Screen;

/// What a press asks the client to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Intent {
    SubmitAddress(String),
    ChooseBrowser,
    ChoosePairing,
    PairingCode(String),
    BrowserReturned(String),
    SignInBack,
    TrustKey,
    Refresh(Screen),
    OpenApproval(CallId),
    CloseApproval,
    Decide {
        id: CallId,
        verdict: Verdict,
        reason: Option<String>,
    },
    OpenRun(ContextId),
    CloseRun,
    CancelRun,
    SteerRun(String),
    MoreRuns,
    FilterRuns(crate::model::RunScope),
    StartRun {
        agent: String,
        prompt: String,
        repository: Option<(String, String)>,
    },
    Schedule(crate::live::scheduled::ScheduleCall),
    StartChat(String),
    OpenChat(ContextId),
    ChatSend(String),
    ChatStop,
    ChatRetry,
    MarkRead(String),
    MarkAllRead,
    MoreInbox,
    RevokePush,
    OpenDocument(String),
    Comment(String),
    SetTheme(crate::model::ThemeWord),
    SetNotifications(bool),
    PushToken(String),
    SignOut,
    SyncNow,
    OpenFolder(Option<String>),
    MoreDocuments,
    ResolveComment(String),
    ReopenComment(String),
    FilterHistory(Option<String>),
    MoreHistory,
    ArchivedHistory(bool),
    ChangeChat {
        id: ContextId,
        change: SessionChange,
    },
    Library(library::LibraryIntent),
    Knowledge(knowledge::PhoneKnowledgeIntent),
    Governance(governance::GovernanceCall),
}
