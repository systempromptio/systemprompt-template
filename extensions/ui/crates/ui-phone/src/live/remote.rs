//! [`RemoteJoin`]: the remote pages joined to core's `RemoteControl`.
//!
//! The pages queue a [`PhoneRemoteIntent`]; the join runs each one, in the
//! order sent, as one call on the remote control, on the library's runtime.
//! The control's listener and every answer queue a [`RemoteUpdate`] for the
//! UI thread and wake the host; the poll drains them into the remote state.
//! A pairing code read but not yet confirmed is held here, its secrets in
//! Rust, until the person pairs or reads another.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};

use chrono::{DateTime, Utc};
use systemprompt_identifiers::DeviceId;
use systemprompt_identifiers::engine::SessionId;
use systemprompt_mobile::{
    DesktopPairing, PairedSession, RemoteControl, RemoteListener, RemoteSnapshot,
    read_desktop_pairing,
};
use systemprompt_remote::RemoteProtocol;
use systemprompt_ui_components::theme::rune::Waker;

use super::remote_faults::{action_fault, pair_failure, refusal_failure};
use crate::state::remote::{
    PhoneRemoteIntent, RemoteActionFault, RemotePairFailure, RemotePairOffer, RemotePairedDesktop,
};

// Why: the prologue and pairing scheme the paired desktop speaks; the desktop
// host declares the same two (`systemprompt-ui-desktop`'s `live::product`).
const REMOTE_PROLOGUE: &[u8] = b"dynwork-remote";
const PAIRING_SCHEME: &str = "dynwork://pair#";

#[must_use]
pub(crate) fn remote_protocol() -> RemoteProtocol {
    RemoteProtocol::new(REMOTE_PROLOGUE, PAIRING_SCHEME)
}

/// One change of the remote control on its way to the UI thread.
#[derive(Debug, Clone)]
pub enum RemoteUpdate {
    State(RemoteSnapshot),
    Session(Box<PairedSession>),
    Offer(RemotePairOffer),
    Paired(RemotePairedDesktop),
    PairFailed(RemotePairFailure),
    Unpaired,
    Failed(RemoteActionFault),
}

#[derive(Default)]
struct Work {
    queued: VecDeque<PhoneRemoteIntent>,
    working: bool,
}

struct Inner {
    control: Arc<RemoteControl>,
    queue: Mutex<Vec<RemoteUpdate>>,
    waker: Mutex<Option<Waker>>,
    offer: Mutex<Option<Arc<DesktopPairing>>>,
    open: Mutex<Option<SessionId>>,
    work: Mutex<Work>,
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Inner {
    fn push(&self, update: RemoteUpdate) {
        locked(&self.queue).push(update);
        let waker = locked(&self.waker).clone();
        if let Some(wake) = waker {
            wake();
        }
    }

    // Why: the open session is read again after every change, as the
    // control's snapshot carries the list and not one session's turns.
    fn tell_session(&self) {
        let open = locked(&self.open).clone();
        if let Some(session) = open.and_then(|id| self.control.session(id)) {
            self.push(RemoteUpdate::Session(Box::new(session)));
        }
    }
}

struct Follow(Weak<Inner>);

impl RemoteListener for Follow {
    fn changed(&self, state: RemoteSnapshot) {
        if let Some(inner) = self.0.upgrade() {
            inner.push(RemoteUpdate::State(state));
            inner.tell_session();
        }
    }
}

/// The remote pages' live side, shared by the UI thread and the runtime.
#[derive(Clone)]
pub struct RemoteJoin {
    inner: Arc<Inner>,
}

impl std::fmt::Debug for RemoteJoin {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RemoteJoin").finish_non_exhaustive()
    }
}

impl RemoteJoin {
    // Why: a join over `control` (core's relay control on a phone, a
    // scripted link in tests), following its changes from now on.
    #[must_use]
    pub fn new(control: Arc<RemoteControl>) -> Self {
        let inner = Arc::new(Inner {
            control,
            queue: Mutex::new(Vec::new()),
            waker: Mutex::new(None),
            offer: Mutex::new(None),
            open: Mutex::new(None),
            work: Mutex::new(Work::default()),
        });
        let follow: Arc<dyn RemoteListener> = Arc::new(Follow(Arc::downgrade(&inner)));
        inner.control.watch(follow);
        Self { inner }
    }

    pub fn set_waker(&self, waker: Waker) {
        *locked(&self.inner.waker) = Some(waker);
    }

    #[must_use]
    pub fn drain(&self) -> Vec<RemoteUpdate> {
        std::mem::take(&mut *locked(&self.inner.queue))
    }

    pub fn act(&self, intent: PhoneRemoteIntent) {
        let start = {
            let mut work = locked(&self.inner.work);
            work.queued.push_back(intent);
            !std::mem::replace(&mut work.working, true)
        };
        if !start {
            return;
        }
        let inner = Arc::clone(&self.inner);
        match systemprompt_mobile::runtime::runtime() {
            Ok(runtime) => {
                // Why: discard-ok: each intent reports its own failure.
                drop(runtime.spawn(async move { drain_work(inner).await }));
            },
            Err(_gone) => {
                locked(&inner.work).working = false;
                inner.push(RemoteUpdate::Failed(RemoteActionFault::Link));
            },
        }
    }
}

async fn drain_work(inner: Arc<Inner>) {
    loop {
        let next = {
            let mut work = locked(&inner.work);
            let next = work.queued.pop_front();
            work.working = next.is_some();
            next
        };
        let Some(intent) = next else {
            return;
        };
        run(&inner, intent).await;
    }
}

fn read(inner: &Inner, code: &str) {
    let now = Utc::now().timestamp_millis();
    match read_desktop_pairing(code, &remote_protocol(), now) {
        Ok(pairing) => {
            let offer = RemotePairOffer {
                instance: pairing.instance(),
                fingerprint: pairing.pairing().desktop_key.fingerprint(),
                expires: DateTime::from_timestamp_millis(pairing.expires_at_ms())
                    .unwrap_or_else(Utc::now),
            };
            *locked(&inner.offer) = Some(pairing);
            inner.push(RemoteUpdate::Offer(offer));
        },
        Err(refusal) => inner.push(RemoteUpdate::PairFailed(refusal_failure(&refusal))),
    }
}

// Why: the desktop's id on the phone is its key's fingerprint, the one
// thing the pairing names that the desktop keeps.
fn paired_desktop(pairing: &DesktopPairing) -> Option<RemotePairedDesktop> {
    let print: String = pairing
        .pairing()
        .desktop_key
        .fingerprint()
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    Some(RemotePairedDesktop {
        id: DeviceId::try_new(format!("desk-{print}")).ok()?,
        instance: pairing.instance(),
    })
}

async fn pair(inner: &Inner, name: String) {
    let Some(pairing) = locked(&inner.offer).take() else {
        inner.push(RemoteUpdate::PairFailed(RemotePairFailure::Unreadable));
        return;
    };
    // Why: a desktop the phone cannot name is refused before core pairs
    // it, so a pairing core holds is never reported as failed.
    let Some(desktop) = paired_desktop(&pairing) else {
        inner.push(RemoteUpdate::PairFailed(RemotePairFailure::Unreadable));
        return;
    };
    match inner.control.pair(pairing, name).await {
        Ok(()) => inner.push(RemoteUpdate::Paired(desktop)),
        Err(fault) => inner.push(RemoteUpdate::PairFailed(pair_failure(&fault))),
    }
}

async fn run(inner: &Inner, intent: PhoneRemoteIntent) {
    let control = Arc::clone(&inner.control);
    let done = match intent {
        PhoneRemoteIntent::Scan => return,
        PhoneRemoteIntent::ReadCode(code) => return read(inner, &code),
        PhoneRemoteIntent::ConfirmPair { name } => return pair(inner, name).await,
        PhoneRemoteIntent::Desktops => {
            inner.push(RemoteUpdate::State(control.state()));
            return;
        },
        PhoneRemoteIntent::Connect(_) => control.connect().await,
        PhoneRemoteIntent::Unpair(_) => {
            let done = control.unpair().await;
            if done.is_ok() {
                *locked(&inner.open) = None;
                inner.push(RemoteUpdate::Unpaired);
            }
            done
        },
        PhoneRemoteIntent::Open(session) => {
            *locked(&inner.open) = Some(session.clone());
            let done = control.open(session).await;
            inner.tell_session();
            done
        },
        PhoneRemoteIntent::Prompt { session, text } => control.prompt(session, text).await,
        PhoneRemoteIntent::Stop(session) => control.stop(session).await,
        PhoneRemoteIntent::Answer { question, answers } => control.answer(question, answers).await,
        PhoneRemoteIntent::Dismiss(question) => control.dismiss(question).await,
        PhoneRemoteIntent::Decide { permission, allow } => {
            control
                .decide(permission, super::remote_faults::reply(allow))
                .await
        },
    };
    if let Err(fault) = done {
        inner.push(RemoteUpdate::Failed(action_fault(&fault)));
    }
}
