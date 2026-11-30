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
    Feature, FeatureWatch, SessionListener, SessionSnapshot, SignInListener, SignInSnapshot,
    SignInStep, runtime,
};
use systemprompt_mobile_app::phone::{self as bridge, DictationReport, PhoneEvent};
use systemprompt_screens::governance::Fix;
use systemprompt_ui_views::components::theme::rune::{
    AppHandle, FileDialogOptions, FileHandleResult, Tx,
};
use systemprompt_ui_views::phone::{
    Dictation, DictationStop, HostAction, PhoneSession, PhoneShell, PushPermission, Route,
    SignInAsk, approvals, attach, camera_refused, chat_flow, inbox, runs_flow, scanned, session,
};

use crate::approvals_feed::{call_approvals, follow_approvals, stop_approvals};
use crate::chat_feed::{call_chat, follow_chat, stop_chat};
use crate::gate_feed;
use crate::inbox_feed::{call_inbox, follow_inbox, stop_inbox};
use crate::runs_feed::{call_runs, follow_runs, stop_runs};

// Why: the sign-in reports SignedIn a moment before the library hands out
// the session; it is asked for at this pace until it is there.
const HANDOFF_WAIT: Duration = Duration::from_millis(100);
const HANDOFF_TRIES: u32 = 50;

#[derive(Default)]
struct Watches {
    sign_in: Option<Arc<FeatureWatch>>,
    session: Option<Arc<FeatureWatch>>,
}

static WATCHES: Mutex<Watches> = Mutex::new(Watches {
    sign_in: None,
    session: None,
});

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
    gate_feed::adopt(handle);
    bridge::deliver_to(move |event| receive(&events, event));
    watch_sign_in(handle.clone());
}

fn receive(handle: &AppHandle<PhoneShell>, event: PhoneEvent) {
    match event {
        PhoneEvent::SignInOpened => watch_sign_in(handle.clone()),
        PhoneEvent::PairingCode(code) => {
            handle.update(move |s: &mut PhoneShell, _| {
                s.platform.pairing_code = Some(code.clone());
                scanned(s, code);
            });
        },
        PhoneEvent::CameraRefused => handle.update(|s: &mut PhoneShell, _| camera_refused(s)),
        PhoneEvent::Dictation(report) => {
            let dictation = dictation(report);
            handle.update(move |s: &mut PhoneShell, _| s.platform.dictation = Some(dictation));
        },
        PhoneEvent::PushToken(token) => handle.update(move |s: &mut PhoneShell, _| {
            s.platform.push_token = Some(token);
            inbox::token_issued(s);
        }),
        PhoneEvent::PushPermission(permission) => {
            let permission = match permission {
                bridge::PushPermission::Granted => PushPermission::Granted,
                bridge::PushPermission::NotAsked => PushPermission::NotAsked,
                bridge::PushPermission::Denied => PushPermission::Denied,
            };
            handle.update(move |s: &mut PhoneShell, _| {
                s.platform.push_permission = Some(permission);
                inbox::permission_changed(s);
            });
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
        gate_feed::sign_in_changed(&self.handle, state.clone());
        if matches!(state.step, SignInStep::SignedIn) {
            if !watching_session() {
                watch_session(self.handle.clone());
            }
        } else if state.signed_out.is_some() {
            hold(|w| &mut w.session, None);
            stop_inbox();
            stop_approvals();
            stop_chat();
            stop_runs();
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
        gate_feed::session_changed(&self.handle, &state);
        let bound = session(&state, SystemTime::now());
        follow_inbox(&self.handle, bound.admitted.contains(&Feature::Inbox));
        follow_approvals(&self.handle, bound.admitted.contains(&Feature::Approvals));
        follow_chat(&self.handle, bound.admitted.contains(&Feature::Chat));
        follow_runs(&self.handle, bound.admitted.contains(&Feature::Runs));
        self.handle
            .update(move |s: &mut PhoneShell, _| s.set_session(bound));
    }
}

/// The shell's `poll`: lets each destination follow the route on top, then
/// carries out what the shell asked since the last frame. Following a route
/// changes state the view reads and always asks the host for something, so
/// a frame with anything to carry out is reported as changed and drawn.
pub fn perform(shell: &mut PhoneShell, _now: f64, tx: &mut Tx) -> bool {
    inbox::follow(shell);
    approvals::follow_route(shell, SystemTime::now());
    chat_flow::follow(shell);
    runs_flow::follow(shell);
    let actions = shell.take_actions();
    let changed = !actions.is_empty();
    for action in actions {
        let services = bridge::services();
        match (action, services) {
            (HostAction::Fix(Fix::SyncNow | Fix::Wait), _) => sync(),
            // Why: a refused credential is fixed by signing in again, which
            // signing out hands to the gate; a key to review is the gate's
            // own step, and an administrator's fix is the person's to ask.
            (HostAction::Fix(Fix::SignIn), _) => gate_feed::call(SignInAsk::SignOut, tx),
            (HostAction::Fix(fix), _) => {
                eprintln!("systemprompt-ui: the fix {fix:?} has nothing for the host to do");
            },
            (HostAction::ScanPairingCode, Some(s)) => s.scan_pairing_code(),
            (HostAction::StartDictation, Some(s)) => s.start_dictation(),
            (HostAction::StopDictation, Some(s)) => s.stop_dictation(),
            (HostAction::RequestPushToken, Some(s)) => s.request_push_token(),
            (HostAction::RequestPushPermission, Some(s)) => s.request_push_permission(),
            (HostAction::OpenNotificationSettings, Some(s)) => s.open_notification_settings(),
            (HostAction::Inbox(ask), _) => call_inbox(shell, ask),
            (HostAction::SignIn(ask), _) => gate_feed::call(ask, tx),
            (HostAction::Approvals(ask), _) => call_approvals(ask),
            (HostAction::Chat(ask), _) => call_chat(ask),
            (HostAction::Runs(ask), _) => call_runs(ask),
            (HostAction::PickAttachment, _) => pick(tx),
            (other, None) => eprintln!("systemprompt-ui: no platform services for {other:?}"),
        }
    }
    changed
}

// Why: the system's picker hands back the file the person chose; its bytes
// are read here and attached to the held conversation.
fn pick(tx: &mut Tx) {
    tx.pick_file(
        FileDialogOptions::default(),
        |s: &mut PhoneShell, picked: FileHandleResult, _: &mut Tx| match picked {
            Ok(Some(file)) => match file.read_bytes() {
                Ok(bytes) => attach(s, file.name().to_owned(), bytes),
                Err(error) => {
                    eprintln!("systemprompt-ui: the picked file could not be read: {error}")
                },
            },
            Ok(None) => {},
            Err(error) => eprintln!("systemprompt-ui: the file picker failed: {error:?}"),
        },
    );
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
