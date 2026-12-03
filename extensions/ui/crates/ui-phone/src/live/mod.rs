//! [`Client`]: the live side of the phone.
//!
//! It owns the `systemprompt-mobile` composition and the feature surfaces the
//! signed-in instance admits, registers one change callback per surface, and
//! queues every snapshot for the UI thread, waking the host. The poll drains
//! the queue ([`Client::drain`]) and hands it intents ([`Client::act`]), each
//! run as one task on the library's runtime.
//!
//! An intent names a row by the string id the view drew; the client parses
//! the typed id back. Intents run one after another, in the order they were
//! sent, so "start a conversation, then send" holds.

mod act;
mod browse;
mod device;
mod knowledge;
mod library;
mod open;
mod remote;
mod remote_faults;
mod runs;
mod sink;

use std::future::Future;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use systemprompt_mobile::{
    AgentDirectory, AgentDirectorySnapshot, App, Approvals, ApprovalsSnapshot, Chat,
    ChatConversation, ChatHistory, ChatHistorySnapshot, ConversationSnapshot, DocumentList,
    DocumentListSnapshot, DocumentSnapshot, DocumentView, Documents, FeatureWatch, Home,
    HomeSnapshot, Inbox, InboxSnapshot, MobileError, Preferences, PreferencesSnapshot, RunDetail,
    RunDetailSnapshot, RunList, RunListSnapshot, Runs, Session, SessionSnapshot, SignIn,
    SignInOptions, SignInSnapshot,
};
use systemprompt_ui_components::theme::rune::Waker;

use crate::platform::DevicePlatform;

pub use knowledge::KnowledgeUpdate;
pub use library::{LibraryUnoffered, LibraryUpdate};
pub use remote::{RemoteJoin, RemoteUpdate};
pub(crate) use sink::Sink;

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
    Documents(DocumentListSnapshot),
    Document(Box<DocumentSnapshot>),
    Preferences(PreferencesSnapshot),
    Library(LibraryUpdate),
    Knowledge(KnowledgeUpdate),
    // Why: no sign-in can start on this device (no secure storage), and why.
    SignInUnavailable(String),
    // Why: the address was refused before any connection (plain HTTP).
    CleartextRefused(String),
    // Why: the session ended; the sign-in starts again.
    SignedOut,
    Failed(String),
}

#[derive(Default)]
pub(crate) struct Surfaces {
    sign_in: Option<Arc<SignIn>>,
    session: Option<Arc<Session>>,
    home: Option<Arc<Home>>,
    approvals: Option<Arc<Approvals>>,
    runs: Option<Arc<Runs>>,
    run_list: Option<Arc<RunList>>,
    run: Option<Arc<RunDetail>>,
    schedules: Option<Arc<systemprompt_mobile::RunSchedules>>,
    chat: Option<Arc<Chat>>,
    history: Option<Arc<ChatHistory>>,
    agents: Option<Arc<AgentDirectory>>,
    conversation: Option<Arc<ChatConversation>>,
    inbox: Option<Arc<Inbox>>,
    documents: Option<Arc<Documents>>,
    document_list: Option<Arc<DocumentList>>,
    document: Option<Arc<DocumentView>>,
    preferences: Option<Arc<Preferences>>,
    detail_watches: DetailWatches,
    library: library::LibrarySurfaces,
    features_open: bool,
}

// Why: the watches of the one run, conversation and document open now, each
// cancelled when another replaces it.
#[derive(Default)]
pub(crate) struct DetailWatches {
    run: Option<Arc<FeatureWatch>>,
    conversation: Option<Arc<FeatureWatch>>,
    document: Option<Arc<FeatureWatch>>,
}

// Why: intents waiting for the one worker that runs them in order.
#[derive(Default)]
pub(crate) struct Intents {
    queued: std::collections::VecDeque<crate::state::Intent>,
    working: bool,
}

pub(crate) struct Inner {
    app: Arc<App>,
    platform: Arc<dyn DevicePlatform>,
    options: SignInOptions,
    queue: Mutex<Vec<Update>>,
    waker: Mutex<Option<Waker>>,
    surfaces: Mutex<Surfaces>,
    watches: Mutex<Vec<Arc<FeatureWatch>>>,
    intents: Mutex<Intents>,
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Inner {
    pub(crate) fn push(&self, update: Update) {
        locked(&self.queue).push(update);
        let waker = locked(&self.waker).clone();
        if let Some(wake) = waker {
            wake();
        }
    }

    fn surfaces(&self) -> MutexGuard<'_, Surfaces> {
        locked(&self.surfaces)
    }

    fn hold(&self, watch: Arc<FeatureWatch>) {
        locked(&self.watches).push(watch);
    }
}

/// The live client, shared between the UI thread and the runtime.
#[derive(Clone)]
pub struct Client {
    inner: Arc<Inner>,
    remote: RemoteJoin,
}

impl std::fmt::Debug for Client {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Client").finish_non_exhaustive()
    }
}

impl Client {
    // Why: A client over `app`. `options` are how it signs in: the redirect the
    // browser sheet returns to, the device name, a managed lock.
    #[must_use]
    pub fn new(app: Arc<App>, platform: Arc<dyn DevicePlatform>, options: SignInOptions) -> Self {
        Self {
            inner: Arc::new(Inner {
                app,
                platform,
                options,
                queue: Mutex::new(Vec::new()),
                waker: Mutex::new(None),
                surfaces: Mutex::new(Surfaces::default()),
                watches: Mutex::new(Vec::new()),
                intents: Mutex::new(Intents::default()),
            }),
            remote: RemoteJoin::new(systemprompt_mobile::relay_remote_control()),
        }
    }

    // Why: the remote pages' join, over core's relay control, kept with the
    // client so a state made again around it finds the same pairing.
    #[must_use]
    pub fn remote(&self) -> RemoteJoin {
        self.remote.clone()
    }

    #[must_use]
    pub fn app(&self) -> &Arc<App> {
        &self.inner.app
    }

    #[must_use]
    pub fn platform(&self) -> Arc<dyn DevicePlatform> {
        Arc::clone(&self.inner.platform)
    }

    pub fn set_waker(&self, waker: Waker) {
        self.remote.set_waker(Arc::clone(&waker));
        *locked(&self.inner.waker) = Some(waker);
    }

    #[must_use]
    pub fn drain(&self) -> Vec<Update> {
        std::mem::take(&mut *locked(&self.inner.queue))
    }

    // Why: brings the app to the foreground and opens the session it already
    // holds, or a sign-in.
    pub fn start(&self) {
        self.inner.app.foreground();
        let inner = Arc::clone(&self.inner);
        self.spawn(async move { open::start(inner).await });
    }

    fn spawn<F>(&self, work: F)
    where
        F: Future<Output = Result<(), MobileError>> + Send + 'static,
    {
        spawn(&self.inner, work);
    }

    // Why: the launch sign-in sends its first step only once the sign-in
    // exists, or the step races the start task and fails.
    #[must_use]
    pub fn sign_in_open(&self) -> bool {
        self.inner.surfaces().sign_in.is_some()
    }

    // Why: a state made again around this client (the activity recreated)
    // starts empty; every surface's current state is queued as its watch
    // would have, sign-in before session so the later one wins.
    pub fn replay(&self) {
        let updates = {
            let s = self.inner.surfaces();
            let mut updates = Vec::new();
            updates.extend(s.sign_in.as_ref().map(|v| Update::SignIn(v.state())));
            updates.extend(s.session.as_ref().map(|v| Update::Session(v.state())));
            updates.extend(s.home.as_ref().map(|v| Update::Home(v.state())));
            updates.extend(s.approvals.as_ref().map(|v| Update::Approvals(v.state())));
            updates.extend(s.run_list.as_ref().map(|v| Update::Runs(v.state())));
            updates.extend(s.run.as_ref().map(|v| Update::Run(v.state())));
            updates.extend(s.schedules.as_ref().map(|v| Update::Schedules(v.state())));
            updates.extend(s.history.as_ref().map(|v| Update::History(v.state())));
            updates.extend(s.agents.as_ref().map(|v| Update::Agents(v.state())));
            updates.extend(
                s.conversation
                    .as_ref()
                    .map(|v| Update::Conversation(v.state())),
            );
            updates.extend(s.inbox.as_ref().map(|v| Update::Inbox(v.state())));
            updates.extend(
                s.document_list
                    .as_ref()
                    .map(|v| Update::Documents(v.state())),
            );
            updates.extend(
                s.document
                    .as_ref()
                    .map(|v| Update::Document(Box::new(v.state()))),
            );
            updates.extend(
                s.preferences
                    .as_ref()
                    .map(|v| Update::Preferences(v.state())),
            );
            updates
        };
        for update in updates {
            self.inner.push(update);
        }
    }

    // Why: queues `intent` behind those already sent and starts the worker when
    // none runs.
    pub fn act(&self, intent: crate::state::Intent) {
        let start = {
            let mut intents = locked(&self.inner.intents);
            intents.queued.push_back(intent);
            !std::mem::replace(&mut intents.working, true)
        };
        if start {
            let inner = Arc::clone(&self.inner);
            self.spawn(async move {
                act::work(inner).await;
                Ok(())
            });
        }
    }
}

pub(crate) fn spawn<F>(inner: &Arc<Inner>, work: F)
where
    F: Future<Output = Result<(), MobileError>> + Send + 'static,
{
    let weak = Arc::downgrade(inner);
    match systemprompt_mobile::runtime::runtime() {
        Ok(runtime) => {
            // Why: discard-ok: the task reports its own failure through
            // `Inner::push`; dropping the handle only detaches it.
            drop(runtime.spawn(async move {
                if let Err(error) = work.await
                    && let Some(inner) = weak.upgrade()
                {
                    inner.push(Update::Failed(crate::bind::error_words(&error)));
                }
            }));
        },
        Err(error) => inner.push(Update::Failed(crate::bind::error_words(&error))),
    }
}
