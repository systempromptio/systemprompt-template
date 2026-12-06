//! The phone as the host of the Conversation section.
//!
//! It lends the section its state, carries each request to the client as an
//! intent, to the route stack or to the device, and says up front what a phone
//! does not serve.
//!
//! Home is the new chat: a conversation, or the agent list, is a page
//! pushed over it. Model and effort choice, slash commands, question and
//! review panels, asking again, edit-and-resend and going back to an earlier
//! message are the desktop's own with no counterpart on the instance, and
//! mentions, attachments and artifact pages have no source on the phone
//! yet, so none of them has a control here.

use systemprompt_identifiers::ContextId;
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::toast::ToastSpec;
use systemprompt_ui_sections::conversation::model::{AgentChoice, SessionKind};
use systemprompt_ui_sections::conversation::{
    self, ConversationAnswer, ConversationAsked, ConversationCapability, ConversationIntent,
    ConversationPort, ConversationProblem, ConversationRequest as R, ConversationState, Feel,
    PassingWord, Serves,
};
use systemprompt_ui_sections::row::RowRef;
use systemprompt_ui_views::conversation::ConversationWords as W;
use systemprompt_ui_views::settings::SettingsSection;

use super::{Intent, PhoneState};
use crate::platform::HapticKind;
use crate::route::{Destination, Screen};

const WITHHELD: [ConversationCapability; 11] = [
    ConversationCapability::Mentions,
    ConversationCapability::Attachments,
    ConversationCapability::Artifacts,
    ConversationCapability::Models,
    ConversationCapability::Effort,
    ConversationCapability::Commands,
    ConversationCapability::Questions,
    ConversationCapability::Reviews,
    ConversationCapability::Retry,
    ConversationCapability::EditResend,
    ConversationCapability::Revert,
];

pub(super) fn serves() -> Serves {
    Serves::all_but(&WITHHELD)
}

const fn haptic(feel: Feel) -> HapticKind {
    match feel {
        Feel::Commit => HapticKind::Commit,
        Feel::Stop | Feel::Snap => HapticKind::Snap,
        Feel::Refused => HapticKind::Refused,
    }
}

impl ConversationPort for PhoneState {
    fn conversation(&mut self) -> &mut ConversationState {
        &mut self.conversation
    }

    fn request(&mut self, request: R) {
        match request {
            R::ReadSessions => self.send(Intent::Refresh(Screen::Chat)),
            R::Watch | R::Detach(_) => {},
            R::MoreSessions => self.send(Intent::MoreHistory),
            R::ShowArchived(archived) => self.send(Intent::ArchivedHistory(archived)),
            R::Change {
                ticket,
                row,
                change,
            } => match ContextId::try_new(row.0) {
                Ok(id) => self.send(Intent::ChangeChat { id, change }),
                Err(_) => {
                    self.refuse_talk(ConversationAsked::Change(ticket), ConversationProblem::Gone)
                },
            },
            R::Open(row) => self.show_session(&row),
            R::Start { agent } => {
                self.show_chat();
                self.send(Intent::StartChat(agent));
            },
            R::Leave => self.go_home(),
            R::Send { text } => {
                self.end_dictation();
                self.send(Intent::ChatSend(text));
            },
            R::Stop => self.send(Intent::ChatStop),
            R::RetrySend => self.send(Intent::ChatRetry),
            R::Copy { text } => self.copying = Some(text),
            R::OpenArtifact(_) => self.withhold(
                ConversationAsked::Artifact,
                ConversationCapability::Artifacts,
            ),
            R::SearchMentions { .. } => self.withhold(
                ConversationAsked::Mentions,
                ConversationCapability::Mentions,
            ),
            R::Attach => self.withhold(
                ConversationAsked::Attach,
                ConversationCapability::Attachments,
            ),
            R::Message { act, .. } => {
                self.withhold(ConversationAsked::Message(act), act.capability())
            },
        }
    }
}

impl PhoneState {
    fn withhold(&mut self, asked: ConversationAsked, capability: ConversationCapability) {
        self.refuse_talk(asked, ConversationProblem::Withheld { capability });
    }

    fn refuse_talk(&mut self, asked: ConversationAsked, problem: ConversationProblem) {
        conversation::answer(self, ConversationAnswer::Refused { asked, problem });
    }

    // Why: a conversation is the page over home; the transcript starts at
    // its newest line.
    fn show_chat(&mut self) {
        self.drawer.close();
        self.away.set(0.0);
        self.was_away = false;
        self.routes.reset(Screen::Home);
        self.routes.push(Screen::Chat);
    }

    // Why: a run's row opens the run's page under Runs; a conversation's
    // opens its transcript.
    fn show_session(&mut self, row: &RowRef) {
        let run = self
            .conversation
            .sessions
            .row(row)
            .is_some_and(|found| found.kind == SessionKind::Run);
        let Ok(id) = ContextId::try_new(row.0.clone()) else {
            return;
        };
        self.drawer.close();
        if run {
            self.routes.reset(Screen::Runs);
            self.open_run(id);
        } else {
            self.show_chat();
            self.send(Intent::OpenChat(id));
        }
    }

    // Why: a press in a Conversation view, handed to its section; what the
    // section felt is played on the device and what it says once is a
    // toast. A session's menu is a sheet under the drawer, so the drawer
    // closes for it.
    pub fn conversation_intent(&mut self, intent: ConversationIntent) {
        conversation::dispatch(self, intent);
        if self.conversation.menu.is_some() {
            self.drawer.close();
        }
        self.settle_conversation();
    }

    pub(crate) fn settle_conversation(&mut self) {
        for feel in self.conversation.take_feels() {
            self.platform.haptic(haptic(feel));
        }
        match self.conversation.take_notice() {
            Some(PassingWord::Copied) => {
                let said = W::Copied.text(self.locale);
                self.overlay.toast(ToastSpec::new(Tone::Success, said));
            },
            Some(PassingWord::Refused(problem)) => {
                let said = problem.text(self.locale);
                self.announcements.push(said.clone());
                self.overlay.toast(ToastSpec::new(Tone::Danger, said));
            },
            None => {},
        }
    }

    // Why: home is the root every conversation is pushed over; choosing it
    // reads home and the agents again.
    pub fn go_home(&mut self) {
        self.routes.reset(Screen::Home);
        self.drawer.close();
        self.send(Intent::Refresh(Screen::Home));
    }

    // Why: a new chat is home with nothing open: the composer there starts it.
    pub fn new_chat(&mut self) {
        self.conversation_intent(ConversationIntent::NewChat);
    }

    // Why: the agents with the past conversations, pushed over home.
    pub fn pick_agent(&mut self) {
        self.new_chat();
        self.routes.push(Screen::Chat);
        self.send(Intent::Refresh(Screen::Chat));
    }

    // Why: the agents the instance lists now. A form waiting on them (opened
    // before the directory answered) takes the first as its choice.
    pub fn set_agents(&mut self, agents: Vec<AgentChoice>) {
        if self.start_draft.agent.is_none() {
            self.start_draft.agent = agents.first().map(|agent| agent.name.clone());
        }
        conversation::answer(self, ConversationAnswer::Agents(agents));
    }

    #[must_use]
    pub fn agent_names(&self) -> Vec<String> {
        let agents = self.conversation.agents.iter();
        agents.map(|agent| agent.name.clone()).collect()
    }

    // Why: the account line's way in: Settings with the account page over it.
    pub fn open_account(&mut self) {
        self.go(Destination::Preferences);
        self.routes.push(Screen::Setting(SettingsSection::Account));
        self.follow_settings_route();
    }

    // Why: back out of what a Conversation view opened over the page: a
    // sheet, a menu, a confirmation. False when none was open.
    pub(super) fn conversation_back(&mut self) -> bool {
        let c = &self.conversation;
        let intent = if c.deleting.is_some() {
            ConversationIntent::CancelDelete
        } else if c.renaming.is_some() {
            ConversationIntent::CancelRename
        } else if c.menu.is_some() {
            ConversationIntent::CloseMenu
        } else if c.message_menu.is_some() || c.selecting.is_some() {
            ConversationIntent::CloseMessageMenu
        } else if c.sheet.is_some() {
            ConversationIntent::CloseSheet
        } else {
            return false;
        };
        self.conversation_intent(intent);
        true
    }

    // Why: the scroll view says whether the reader is away from the newest
    // line; the section hears it when that changes.
    pub(super) fn follow_transcript(&mut self) -> bool {
        if self.conversation.open.is_none() {
            return false;
        }
        let away = self.away.get() > 0.0;
        if away == self.was_away {
            return false;
        }
        self.was_away = away;
        self.conversation_intent(if away {
            ConversationIntent::ScrolledAway
        } else {
            ConversationIntent::ScrolledToLatest
        });
        true
    }
}
