//! The live feed between the shared library and the phone shell: the
//! sign-in and the session it hands out are watched, and each session state
//! reaches the shell through the app handle, as does the inbox's while the
//! session admits it; the activity's events (a scanned
//! code, dictation, a push token, a notification's route) land in the shell's
//! state; and what the shell asks of the host is carried out on the next
//! frame, on the library's runtime or through the activity's services.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, SystemTime};

use systemprompt_mobile_app::core::{
    Feature, FeatureWatch, Inbox, InboxListener, InboxSnapshot, SessionListener, SessionSnapshot,
    SignInListener, SignInSnapshot, SignInStep, runtime,
};
use systemprompt_mobile_app::phone::{self as bridge, DictationReport, PhoneEvent};
use systemprompt_screens::governance::Fix;
use systemprompt_ui_views::components::theme::rune::{AppHandle, Tx};
use systemprompt_ui_views::phone::inbox::{self, InboxAsk, InboxSlot};
use systemprompt_ui_views::phone::{
    Dictation, DictationStop, HostAction, PhoneSession, PhoneShell, Route, session,
};

// Why: the sign-in reports SignedIn a moment before the library hands out
// the session; it is asked for at this pace until it is there.
const HANDOFF_WAIT: Duration = Duration::from_millis(100);
const HANDOFF_TRIES: u32 = 50;

#[derive(Default)]
struct Watches {
    sign_in: Option<Arc<FeatureWatch>>,
    session: Option<Arc<FeatureWatch>>,
    inbox: Option<Arc<FeatureWatch>>,
}

static WATCHES: Mutex<Watches> = Mutex::new(Watches {
    sign_in: None,
    session: None,
    inbox: None,
});

// Why: the inbox the shell's asks are carried out on, held while the
// session admits it; its watch is held with the others.
static INBOX: Mutex<Option<Arc<Inbox>>> = Mutex::new(None);

fn hold(
    slot: fn(&mut Watches) -> &mut Option<Arc<FeatureWatch>>,
    watch: Option<Arc<FeatureWatch>>,
) {
    let mut watches = WATCHES.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(old) = std::mem::replace(slot(&mut watches), watch) {
        old.cancel();
    }
}

fn watching_session() -> bool {
    WATCHES
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .session
        .is_some()
}

/// Starts the feed for the shell `handle` drives; a shell started again
/// (the activity was created again) takes the feed over.
pub fn start(handle: &AppHandle<PhoneShell>) {
    let events = handle.clone();
    bridge::deliver_to(move |event| receive(&events, event));
    watch_sign_in(handle.clone());
}

fn receive(handle: &AppHandle<PhoneShell>, event: PhoneEvent) {
    match event {
        PhoneEvent::SignInOpened => watch_sign_in(handle.clone()),
        PhoneEvent::PairingCode(code) => {
            handle.update(move |s: &mut PhoneShell, _| s.platform.pairing_code = Some(code));
        },
        PhoneEvent::Dictation(report) => {
            let dictation = dictation(report);
            handle.update(move |s: &mut PhoneShell, _| s.platform.dictation = Some(dictation));
        },
        PhoneEvent::PushToken(token) => {
            handle.update(move |s: &mut PhoneShell, _| s.platform.push_token = Some(token));
        },
        PhoneEvent::OpenRoute(text) => match Route::parse(&text) {
            Some(route) => handle.update(move |s: &mut PhoneShell, _| s.open(route)),
            None => eprintln!("systemprompt-ui: a notification named no route: {text:?}"),
        },
    }
}

fn dictation(report: DictationReport) -> Dictation {
    match report {
        DictationReport::Listening { heard } => Dictation::Listening { heard },
        DictationReport::Heard { words } => Dictation::Heard { words },
        DictationReport::Stopped { reason } => Dictation::Stopped {
            reason: match reason {
                bridge::DictationStop::NothingHeard => DictationStop::NothingHeard,
                bridge::DictationStop::NotAvailable => DictationStop::NotAvailable,
                bridge::DictationStop::NoPermission => DictationStop::NoPermission,
            },
        },
    }
}

fn watch_sign_in(handle: AppHandle<PhoneShell>) {
    let (Some(sign_in), Ok(rt)) = (bridge::sign_in(), runtime::runtime()) else {
        return;
    };
    let listener = Arc::new(SignInFeed { handle });
    drop(rt.spawn(async move {
        match sign_in.watch(listener).await {
            Ok(watch) => hold(|w| &mut w.sign_in, Some(watch)),
            Err(error) => eprintln!("systemprompt-ui: the sign-in could not be watched: {error}"),
        }
    }));
}

struct SignInFeed {
    handle: AppHandle<PhoneShell>,
}

impl SignInListener for SignInFeed {
    fn changed(&self, state: SignInSnapshot) {
        if matches!(state.step, SignInStep::SignedIn) {
            if !watching_session() {
                watch_session(self.handle.clone());
            }
        } else if state.signed_out.is_some() {
            hold(|w| &mut w.session, None);
            stop_inbox();
            self.handle
                .update(|s: &mut PhoneShell, _| s.set_session(PhoneSession::default()));
        }
    }
}

fn watch_session(handle: AppHandle<PhoneShell>) {
    let (Some(app), Ok(rt)) = (bridge::app(), runtime::runtime()) else {
        return;
    };
    drop(rt.spawn_blocking(move || {
        for _ in 0..HANDOFF_TRIES {
            if let Ok(session) = app.session() {
                let listener = Arc::new(SessionFeed { handle });
                drop(rt.spawn(async move {
                    match session.watch(listener).await {
                        Ok(watch) => hold(|w| &mut w.session, Some(watch)),
                        Err(error) => {
                            eprintln!("systemprompt-ui: the session could not be watched: {error}");
                        },
                    }
                }));
                return;
            }
            std::thread::sleep(HANDOFF_WAIT);
        }
        eprintln!("systemprompt-ui: signed in, but the library handed out no session");
    }));
}

struct SessionFeed {
    handle: AppHandle<PhoneShell>,
}

impl SessionListener for SessionFeed {
    fn changed(&self, state: SessionSnapshot) {
        let bound = session(&state, SystemTime::now());
        follow_inbox(&self.handle, bound.admitted.contains(&Feature::Inbox));
        self.handle
            .update(move |s: &mut PhoneShell, _| s.set_session(bound));
    }
}

/// The shell's `poll`: carries out what it asked since the last frame.
/// The shell's state the view reads does not change here.
pub fn perform(shell: &mut PhoneShell, _now: f64, _tx: &mut Tx) -> bool {
    for action in shell.take_actions() {
        let services = bridge::services();
        match (action, services) {
            (HostAction::Fix(Fix::SyncNow | Fix::Wait), _) => sync(),
            (HostAction::Fix(fix), _) => {
                eprintln!(
                    "systemprompt-ui: the fix {fix:?} is the sign-in's, which this build does not draw"
                );
            },
            (HostAction::ScanPairingCode, Some(s)) => s.scan_pairing_code(),
            (HostAction::StartDictation, Some(s)) => s.start_dictation(),
            (HostAction::StopDictation, Some(s)) => s.stop_dictation(),
            (HostAction::RequestPushToken, Some(s)) => s.request_push_token(),
            (HostAction::Inbox(ask), _) => call_inbox(shell, ask),
            (other, None) => eprintln!("systemprompt-ui: no platform services for {other:?}"),
        }
    }
    false
}

fn sync() {
    let (Some(app), Ok(rt)) = (bridge::app(), runtime::runtime()) else {
        return;
    };
    let Ok(session) = app.session() else {
        return;
    };
    drop(rt.spawn(async move {
        if let Err(error) = session.sync().await {
            eprintln!("systemprompt-ui: the sync could not start: {error}");
        }
    }));
}

fn inbox_client() -> Option<Arc<Inbox>> {
    INBOX.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

fn stop_inbox() {
    hold(|w| &mut w.inbox, None);
    *INBOX.lock().unwrap_or_else(PoisonError::into_inner) = None;
}

/// Watches the inbox while the session admits it, once; drops it when not.
fn follow_inbox(handle: &AppHandle<PhoneShell>, admitted: bool) {
    if !admitted {
        stop_inbox();
        return;
    }
    if inbox_client().is_some() {
        return;
    }
    let (Some(app), Ok(rt)) = (bridge::app(), runtime::runtime()) else {
        return;
    };
    let client = match app.inbox() {
        Ok(client) => client,
        Err(error) => {
            eprintln!("systemprompt-ui: the inbox could not be opened: {error}");
            return;
        },
    };
    *INBOX.lock().unwrap_or_else(PoisonError::into_inner) = Some(Arc::clone(&client));
    let listener = Arc::new(InboxFeed {
        handle: handle.clone(),
    });
    drop(rt.spawn(async move {
        match client.watch(listener).await {
            Ok(watch) => hold(|w| &mut w.inbox, Some(watch)),
            Err(error) => eprintln!("systemprompt-ui: the inbox could not be watched: {error}"),
        }
    }));
}

struct InboxFeed {
    handle: AppHandle<PhoneShell>,
}

impl InboxListener for InboxFeed {
    fn changed(&self, state: InboxSnapshot) {
        let slot = InboxSlot::new(state, SystemTime::now());
        self.handle
            .update(move |s: &mut PhoneShell, _| s.slots.put(inbox::ID, slot));
    }
}

fn call_inbox(shell: &PhoneShell, ask: InboxAsk) {
    let (Some(client), Ok(rt)) = (inbox_client(), runtime::runtime()) else {
        eprintln!("systemprompt-ui: no inbox for {ask:?}");
        return;
    };
    let ids: Vec<_> = match (&ask, shell.slots.get::<InboxSlot>(inbox::ID)) {
        (InboxAsk::MarkRead(row), Some(slot)) => slot
            .snapshot
            .notifications
            .iter()
            .filter(|n| n.id.as_str() == row.as_str())
            .map(|n| n.id.clone())
            .collect(),
        _ => Vec::new(),
    };
    drop(rt.spawn(async move {
        let done = match &ask {
            InboxAsk::MarkRead(_) if ids.is_empty() => Ok(()),
            InboxAsk::MarkRead(_) => client.mark_read(ids).await,
            InboxAsk::MarkAllRead => client.mark_all_read().await,
            InboxAsk::Refresh => client.refresh().await,
            InboxAsk::NextPage => client.next_page().await,
        };
        if let Err(error) = done {
            eprintln!("systemprompt-ui: the inbox could not carry out {ask:?}: {error}");
        }
    }));
}
