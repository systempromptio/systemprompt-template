//! The approval queue between the shared library and the phone shell:
//! watched while the session admits it, each state put in the shell through
//! the app handle, and the Approvals destination's asks carried out on the
//! library's runtime. A call is named by the id the shell read from the
//! snapshot or from a notification's route.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::SystemTime;

use systemprompt_mobile_app::core::{
    ApprovalDecision, Approvals, ApprovalsListener, ApprovalsSnapshot, CallId, FeatureWatch,
    runtime,
};
use systemprompt_mobile_app::phone as bridge;
use systemprompt_ui_views::components::theme::rune::AppHandle;
use systemprompt_ui_views::phone::PhoneShell;
use systemprompt_ui_views::phone::approvals::{self, ApprovalsAsk, Decision};

// Why: the queue the shell's asks are carried out on and its watch, held
// while the session admits it.
static CLIENT: Mutex<Option<Arc<Approvals>>> = Mutex::new(None);
static WATCH: Mutex<Option<Arc<FeatureWatch>>> = Mutex::new(None);

fn client() -> Option<Arc<Approvals>> {
    CLIENT
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

fn hold(watch: Option<Arc<FeatureWatch>>) {
    let mut held = WATCH.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(old) = std::mem::replace(&mut *held, watch) {
        old.cancel();
    }
}

pub fn stop_approvals() {
    hold(None);
    *CLIENT.lock().unwrap_or_else(PoisonError::into_inner) = None;
}

/// Watches the queue while the session admits it, once, and reads it the
/// first time; drops it when not admitted.
pub fn follow_approvals(handle: &AppHandle<PhoneShell>, admitted: bool) {
    if !admitted {
        stop_approvals();
        return;
    }
    if client().is_some() {
        return;
    }
    let (Some(app), Ok(rt)) = (bridge::app(), runtime::runtime()) else {
        return;
    };
    let opened = match app.approvals() {
        Ok(opened) => opened,
        Err(error) => {
            eprintln!("systemprompt-ui: the approvals could not be opened: {error}");
            return;
        },
    };
    *CLIENT.lock().unwrap_or_else(PoisonError::into_inner) = Some(Arc::clone(&opened));
    let listener = Arc::new(ApprovalsFeed {
        handle: handle.clone(),
    });
    drop(rt.spawn(async move {
        match opened.watch(listener).await {
            Ok(watch) => hold(Some(watch)),
            Err(error) => {
                eprintln!("systemprompt-ui: the approvals could not be watched: {error}");
                return;
            },
        }
        if let Err(error) = opened.refresh().await {
            eprintln!("systemprompt-ui: the approvals could not be read: {error}");
        }
    }));
}

struct ApprovalsFeed {
    handle: AppHandle<PhoneShell>,
}

impl ApprovalsListener for ApprovalsFeed {
    fn changed(&self, state: ApprovalsSnapshot) {
        let now = SystemTime::now();
        self.handle
            .update(move |s: &mut PhoneShell, _| approvals::receive(s, state, now));
    }
}

fn decision(decision: Decision) -> ApprovalDecision {
    match decision {
        Decision::Allow => ApprovalDecision::Allow,
        Decision::AllowForSession => ApprovalDecision::AllowForSession,
        Decision::Deny { feedback } => ApprovalDecision::Deny { feedback },
    }
}

/// Carries out one of the Approvals destination's asks on the library's
/// queue.
pub fn call_approvals(ask: ApprovalsAsk) {
    let (Some(client), Ok(rt)) = (client(), runtime::runtime()) else {
        eprintln!("systemprompt-ui: no approvals for {ask:?}");
        return;
    };
    let named = |call: &str| match CallId::try_new(call) {
        Ok(id) => Some(id),
        Err(error) => {
            eprintln!("systemprompt-ui: {call:?} names no held call: {error}");
            None
        },
    };
    drop(rt.spawn(async move {
        let done = match ask {
            ApprovalsAsk::Refresh => client.refresh().await,
            ApprovalsAsk::ReleaseOpened => client.release_opened().await,
            ApprovalsAsk::Tick => client.tick().await,
            ApprovalsAsk::Open(call) => match named(&call) {
                Some(id) => client.open(id).await,
                None => Ok(()),
            },
            ApprovalsAsk::Decide {
                call,
                decision: chosen,
            } => match named(&call) {
                Some(id) => client.decide(id, decision(chosen)).await,
                None => Ok(()),
            },
        };
        if let Err(error) = done {
            eprintln!("systemprompt-ui: the approvals could not carry out an ask: {error}");
        }
    }));
}
