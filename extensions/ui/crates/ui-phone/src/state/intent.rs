//! What a press asks the client to do: one intent per call, queued by the
//! state and run by the live client in order.

use systemprompt_identifiers::{CallId, ContextId};
use systemprompt_ui_sections::approvals::Verdict;
use systemprompt_ui_sections::conversation::SessionChange;

use super::governance;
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
    SetTheme(crate::model::ThemeWord),
    SetNotifications(bool),
    PushToken(String),
    SignOut,
    SyncNow,
    FilterHistory(Option<String>),
    MoreHistory,
    ArchivedHistory(bool),
    ChangeChat {
        id: ContextId,
        change: SessionChange,
    },
    Drive(Box<crate::live::drive::DriveCall>),
    Governance(governance::GovernanceCall),
    // Why: a request of the Brain section, carried out as the client's own.
    Brain(systemprompt_ui_sections::brain::BrainRequest),
    // Why: a request of the Artifacts section: a listing, a write or a
    // broker call.
    Artifacts(crate::live::artifact::ArtifactCall),
}
