//! What the client hands the UI thread: a surface's snapshot, an answer to
//! a section's request, or a call that failed.

use systemprompt_mobile::{
    AgentDirectorySnapshot, ApprovalsSnapshot, ChatHistorySnapshot, ConversationSnapshot,
    HomeSnapshot, InboxSnapshot, PreferencesSnapshot,
    RunDetailSnapshot, RunListSnapshot, SessionSnapshot, SignInSnapshot,
};
use systemprompt_ui_sections::brain::BrainAnswer;
use systemprompt_ui_sections::governance::GovernanceAnswer;

/// One snapshot, or a failed call, on its way to the UI thread.
#[derive(Debug, Clone)]
pub enum Update {
    SignIn(SignInSnapshot),
    Session(SessionSnapshot),
    Home(HomeSnapshot),
    Approvals(ApprovalsSnapshot),
    Runs(RunListSnapshot),
    Run(RunDetailSnapshot),
    Schedules(systemprompt_mobile::RunSchedulesSnapshot),
    // Why: a start refused before it was sent, its repository address
    // carrying a credential, is said on the start form, not as a notice.
    StartAddressFault,
    History(ChatHistorySnapshot),
    Agents(AgentDirectorySnapshot),
    Conversation(ConversationSnapshot),
    Inbox(InboxSnapshot),
    Preferences(PreferencesSnapshot),
    // Why: what a Drive call answered, as its section hears it.
    Drive(Box<systemprompt_ui_sections::drive::DriveAnswer>),
    // Why: what a knowledge call answered, as its section hears it.
    Knowledge(Box<systemprompt_ui_sections::knowledge::KnowledgeAnswer>),
    // Why: what a Governance read answered, as its section hears it.
    Governance(Box<GovernanceAnswer>),
    // Why: what the Brain's host heard back, as its section hears it.
    Brain(Box<BrainAnswer>),
    // Why: no sign-in can start on this device (no secure storage), and why.
    SignInUnavailable(crate::bind::Failure),
    // Why: the address was refused before any connection (plain HTTP).
    CleartextRefused(String),
    SignedOut,
    Failed(crate::bind::Failure),
}
