//! The gate's and home's half of the feed: each sign-in and session state
//! reaches the shell's gate, the gate's asks are carried out on the
//! library's sign-in or session (an update offer through the system's
//! browser), and the library's home is watched while a session is signed
//! in, its state landing in the shell's home.

use std::sync::{Arc, Mutex, PoisonError};

use systemprompt_mobile_app::core::{
    FeatureWatch, Home, HomeListener, HomeSnapshot, MobileError, SessionSnapshot, SignInSnapshot,
    runtime,
};
use systemprompt_mobile_app::phone as bridge;
use systemprompt_ui_views::components::theme::rune::{AppHandle, Tx};
use systemprompt_ui_views::phone::{PhoneShell, SignInAsk, cleartext_refused, library_path};

// Why: a refusal the library throws rather than reports reaches the shell
// through the handle the feed was started with.
static HANDLE: Mutex<Option<AppHandle<PhoneShell>>> = Mutex::new(None);
static HOME: Mutex<Option<Arc<Home>>> = Mutex::new(None);
static HOME_WATCH: Mutex<Option<Arc<FeatureWatch>>> = Mutex::new(None);

pub fn adopt(handle: &AppHandle<PhoneShell>) {
    *HANDLE.lock().unwrap_or_else(PoisonError::into_inner) = Some(handle.clone());
}

pub fn sign_in_changed(handle: &AppHandle<PhoneShell>, state: SignInSnapshot) {
    let signed_out = state.signed_out.is_some();
    handle.update(move |s: &mut PhoneShell, _| {
        s.gate.sign_in = Some(state);
        if signed_out {
            s.gate.session = None;
        }
    });
    if signed_out {
        stop_home();
    }
}

pub fn session_changed(handle: &AppHandle<PhoneShell>, state: &SessionSnapshot) {
    follow_home(handle, state.signed_out.is_none());
    let kept = state.clone();
    handle.update(move |s: &mut PhoneShell, _| s.gate.session = Some(kept));
}

// Why: carries out one of the gate's asks.
pub fn call(ask: SignInAsk, tx: &mut Tx) {
    match ask {
        SignInAsk::OpenUpdate(location) => {
            if tx.open_url(&location).is_err() {
                eprintln!("systemprompt-ui: the update offer could not be opened");
            }
        },
        SignInAsk::TrustKey { changed } => trust(changed),
        SignInAsk::SignOut => sign_out(),
        SignInAsk::EnterAddress(_)
        | SignInAsk::ChoosePath(_)
        | SignInAsk::PairingCode(_)
        | SignInAsk::Back => sign_in(ask),
    }
}

fn sign_in(ask: SignInAsk) {
    let (Some(sign_in), Ok(rt)) = (bridge::sign_in(), runtime::runtime()) else {
        eprintln!("systemprompt-ui: no sign-in to carry the gate's step");
        return;
    };
    drop(rt.spawn(async move {
        let done = match &ask {
            SignInAsk::EnterAddress(address) => sign_in.enter_address(address.clone()).await,
            SignInAsk::ChoosePath(path) => sign_in.choose_path(library_path(*path)).await,
            SignInAsk::PairingCode(code) => sign_in.pairing_code(code.clone()).await,
            SignInAsk::Back => sign_in.back().await,
            SignInAsk::TrustKey { .. } | SignInAsk::SignOut | SignInAsk::OpenUpdate(_) => Ok(()),
        };
        match (done, ask) {
            (Err(MobileError::CleartextRefused), SignInAsk::EnterAddress(address)) => {
                refused(address);
            },
            (Err(error), _) => eprintln!("systemprompt-ui: the sign-in step failed: {error}"),
            (Ok(()), _) => {},
        }
    }));
}

fn refused(address: String) {
    let handle = HANDLE
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone();
    if let Some(handle) = handle {
        handle.update(move |s: &mut PhoneShell, _| cleartext_refused(s, address));
    }
}

fn trust(changed: bool) {
    let (Some(app), Ok(rt)) = (bridge::app(), runtime::runtime()) else {
        return;
    };
    let Ok(session) = app.session() else {
        eprintln!("systemprompt-ui: no session to trust the key of");
        return;
    };
    drop(rt.spawn(async move {
        let done = if changed {
            session.accept_changed_key().await
        } else {
            session.accept_key().await
        };
        if let Err(error) = done {
            eprintln!("systemprompt-ui: the key could not be trusted: {error}");
        }
    }));
}

fn sign_out() {
    let (Some(app), Ok(rt)) = (bridge::app(), runtime::runtime()) else {
        return;
    };
    let Ok(session) = app.session() else {
        eprintln!("systemprompt-ui: no session to sign out of");
        return;
    };
    drop(rt.spawn(async move {
        if let Err(error) = session.sign_out().await {
            eprintln!("systemprompt-ui: the sign-out failed: {error}");
        }
    }));
}

fn hold_home(watch: Option<Arc<FeatureWatch>>) {
    let mut held = HOME_WATCH.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(old) = std::mem::replace(&mut *held, watch) {
        old.cancel();
    }
}

fn stop_home() {
    hold_home(None);
    *HOME.lock().unwrap_or_else(PoisonError::into_inner) = None;
}

// Why: watches home while a session is signed in, once; drops it when not.
fn follow_home(handle: &AppHandle<PhoneShell>, signed_in: bool) {
    if !signed_in {
        stop_home();
        return;
    }
    if HOME
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .is_some()
    {
        return;
    }
    let (Some(app), Ok(rt)) = (bridge::app(), runtime::runtime()) else {
        return;
    };
    let home = match app.session().and_then(|session| session.home()) {
        Ok(home) => home,
        Err(error) => {
            eprintln!("systemprompt-ui: home could not be opened: {error}");
            return;
        },
    };
    *HOME.lock().unwrap_or_else(PoisonError::into_inner) = Some(Arc::clone(&home));
    let listener = Arc::new(HomeFeed {
        handle: handle.clone(),
    });
    drop(rt.spawn(async move {
        match home.watch(listener).await {
            Ok(watch) => hold_home(Some(watch)),
            Err(error) => eprintln!("systemprompt-ui: home could not be watched: {error}"),
        }
    }));
}

struct HomeFeed {
    handle: AppHandle<PhoneShell>,
}

impl HomeListener for HomeFeed {
    fn changed(&self, state: HomeSnapshot) {
        self.handle
            .update(move |s: &mut PhoneShell, _| s.home.snapshot = Some(state));
    }
}
