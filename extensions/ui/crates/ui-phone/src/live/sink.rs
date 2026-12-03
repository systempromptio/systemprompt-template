//! [`Sink`]: the one change callback every surface is watched with. Each
//! snapshot is queued for the UI thread; the sign-in and session snapshots
//! also move the client on (a completed sign-in opens the session, an applied
//! manifest opens the admitted features, an ended session opens the sign-in
//! again).

use std::sync::{Arc, Weak};

use systemprompt_mobile::{
    AgentDirectoryListener, AgentDirectorySnapshot, ApprovalsListener, ApprovalsSnapshot,
    ChatHistoryListener, ChatHistorySnapshot, ConversationListener, ConversationSnapshot,
    DocumentListListener, DocumentListSnapshot, DocumentListener, DocumentSnapshot, HomeListener,
    HomeSnapshot, InboxListener, InboxSnapshot, PreferencesListener, PreferencesSnapshot,
    RunDetailListener, RunDetailSnapshot, RunListListener, RunListSnapshot, SessionListener,
    SessionSnapshot, SignInListener, SignInSnapshot, SignInStep,
};

use super::{Inner, Update, open, spawn};

pub(crate) struct Sink(pub(crate) Weak<Inner>);

impl Sink {
    pub(crate) fn of(inner: &Arc<Inner>) -> Arc<Self> {
        Arc::new(Self(Arc::downgrade(inner)))
    }

    fn push(&self, update: Update) {
        if let Some(inner) = self.0.upgrade() {
            inner.push(update);
        }
    }
}

impl SignInListener for Sink {
    fn changed(&self, state: SignInSnapshot) {
        let signed_in = state.step == SignInStep::SignedIn;
        self.push(Update::SignIn(state));
        if signed_in && let Some(inner) = self.0.upgrade() {
            let opening = Arc::clone(&inner);
            spawn(&inner, async move { open::session(opening).await });
        }
    }
}

impl SessionListener for Sink {
    fn changed(&self, state: SessionSnapshot) {
        let ended = state.signed_out.is_some();
        let admitted = state.features.is_some() && !ended;
        if let Some(inner) = self.0.upgrade() {
            if ended {
                let opening = Arc::clone(&inner);
                spawn(&inner, async move { open::restart(opening).await });
            } else if admitted
                // Why: the surfaces are kept before the UI thread hears of the
                // admission, so a press made on the first frame finds its handle.
                && let Err(error) = open::features(&inner)
            {
                inner.push(Update::Failed(crate::bind::error_words(&error)));
            }
        }
        self.push(Update::Session(state));
    }
}

impl HomeListener for Sink {
    fn changed(&self, state: HomeSnapshot) {
        self.push(Update::Home(state));
    }
}

impl ApprovalsListener for Sink {
    fn changed(&self, state: ApprovalsSnapshot) {
        self.push(Update::Approvals(state));
    }
}

impl RunListListener for Sink {
    fn changed(&self, state: RunListSnapshot) {
        self.push(Update::Runs(state));
    }
}

impl RunDetailListener for Sink {
    fn changed(&self, state: RunDetailSnapshot) {
        self.push(Update::Run(state));
    }
}

impl systemprompt_mobile::RunSchedulesListener for Sink {
    fn changed(&self, state: systemprompt_mobile::RunSchedulesSnapshot) {
        self.push(Update::Schedules(state));
    }
}

impl ChatHistoryListener for Sink {
    fn changed(&self, state: ChatHistorySnapshot) {
        self.push(Update::History(state));
    }
}

impl AgentDirectoryListener for Sink {
    fn changed(&self, state: AgentDirectorySnapshot) {
        self.push(Update::Agents(state));
    }
}

impl ConversationListener for Sink {
    fn changed(&self, state: ConversationSnapshot) {
        self.push(Update::Conversation(state));
    }
}

impl InboxListener for Sink {
    fn changed(&self, state: InboxSnapshot) {
        self.push(Update::Inbox(state));
    }
}

impl DocumentListListener for Sink {
    fn changed(&self, state: DocumentListSnapshot) {
        self.push(Update::Documents(state));
    }
}

impl DocumentListener for Sink {
    fn changed(&self, state: DocumentSnapshot) {
        self.push(Update::Document(Box::new(state)));
    }
}

impl PreferencesListener for Sink {
    fn changed(&self, state: PreferencesSnapshot) {
        self.push(Update::Preferences(state));
    }
}
