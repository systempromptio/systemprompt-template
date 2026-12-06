//! How Conversation moves: an intent from a view, an answer from the host.
//! Nothing here reads a clock, a session or the device; every effect is a
//! request handed to the port.

mod answers;
mod sessions;
mod talk;

use systemprompt_ui_components::locale::Locale;

pub use answers::answer;

use super::intent::ConversationIntent as I;
use super::port::{ConversationPort, ConversationRequest};
use super::problem::{ConversationCapability, ConversationProblem};
use super::state::{ConversationState, Feel, PassingWord};

// Why: the list came on screen: it speaks the app's language and is read
// again each time.
pub fn enter<P: ConversationPort>(port: &mut P, locale: Locale) {
    port.conversation().locale = locale;
    port.request(ConversationRequest::ReadSessions);
    if !port.conversation().watching {
        port.conversation().watching = true;
        port.request(ConversationRequest::Watch);
    }
}

fn refuse(s: &mut ConversationState, problem: ConversationProblem) {
    s.notice = Some(PassingWord::Refused(problem));
    s.feels.push(Feel::Refused);
}

// Why: a capability the host declared it does not serve asks nothing of it;
// the page says which, should a press ever reach here.
fn serves(s: &mut ConversationState, capability: ConversationCapability) -> bool {
    let served = s.can(capability);
    if !served {
        refuse(s, ConversationProblem::Withheld { capability });
    }
    served
}

pub fn dispatch<P: ConversationPort>(port: &mut P, intent: I) {
    match intent {
        I::Refresh
        | I::MoreSessions
        | I::ShowArchived(_)
        | I::OpenSession(_)
        | I::OpenMenu(_)
        | I::CloseMenu
        | I::StartRename(_)
        | I::CommitRename
        | I::CancelRename
        | I::Archive(_)
        | I::Restore(_)
        | I::AskDelete(_)
        | I::ConfirmDelete
        | I::CancelDelete => sessions::dispatch(port, intent),
        I::NewChat
        | I::StartWith(_)
        | I::Send
        | I::Stop
        | I::RetrySend
        | I::ToggleTools(_)
        | I::OpenArtifact(_)
        | I::ScrolledAway
        | I::ScrolledToLatest
        | I::JumpToLatest
        | I::Suggest(_) => talk::turn(port, intent),
        I::OpenAgents
        | I::PickAgent(_)
        | I::OpenMentions
        | I::PickMention(_)
        | I::CloseSheet
        | I::Attach
        | I::Detach(_) => talk::compose(port, intent),
        I::OpenMessageMenu(_)
        | I::CloseMessageMenu
        | I::Copy(_)
        | I::SelectText(_)
        | I::CloseSelect
        | I::Retry(_)
        | I::EditResend(_)
        | I::Revert(_) => talk::message(port, &intent),
        I::DismissNotice => port.conversation().notice = None,
    }
}
