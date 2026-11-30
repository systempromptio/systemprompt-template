//! The inbox between the shared library and the phone shell: watched while
//! the session admits it, each state put in the shell through the app
//! handle, and the Inbox destination's asks carried out on the library's
//! runtime. A push token is registered with FCM, Android's provider, and
//! never written to the log.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::SystemTime;

use systemprompt_mobile_app::core::{
    FeatureWatch, Inbox, InboxListener, InboxSnapshot, NotificationId, PushProvider, runtime,
};
use systemprompt_mobile_app::phone as bridge;
use systemprompt_ui_views::components::theme::rune::AppHandle;
use systemprompt_ui_views::phone::PhoneShell;
use systemprompt_ui_views::phone::inbox::{self, InboxAsk, InboxSlot};

// Why: the inbox the shell's asks are carried out on and its watch, held
// while the session admits it.
static CLIENT: Mutex<Option<Arc<Inbox>>> = Mutex::new(None);
static WATCH: Mutex<Option<Arc<FeatureWatch>>> = Mutex::new(None);

fn client() -> Option<Arc<Inbox>> {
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

pub fn stop_inbox() {
    hold(None);
    *CLIENT.lock().unwrap_or_else(PoisonError::into_inner) = None;
}

/// Watches the inbox while the session admits it, once; drops it when not.
pub fn follow_inbox(handle: &AppHandle<PhoneShell>, admitted: bool) {
    if !admitted {
        stop_inbox();
        return;
    }
    if client().is_some() {
        return;
    }
    let (Some(app), Ok(rt)) = (bridge::app(), runtime::runtime()) else {
        return;
    };
    let opened = match app.inbox() {
        Ok(opened) => opened,
        Err(error) => {
            eprintln!("systemprompt-ui: the inbox could not be opened: {error}");
            return;
        },
    };
    *CLIENT.lock().unwrap_or_else(PoisonError::into_inner) = Some(Arc::clone(&opened));
    let listener = Arc::new(InboxFeed {
        handle: handle.clone(),
    });
    drop(rt.spawn(async move {
        match opened.watch(listener).await {
            Ok(watch) => hold(Some(watch)),
            Err(error) => eprintln!("systemprompt-ui: the inbox could not be watched: {error}"),
        }
    }));
}

struct InboxFeed {
    handle: AppHandle<PhoneShell>,
}

impl InboxListener for InboxFeed {
    fn changed(&self, state: InboxSnapshot) {
        let now = SystemTime::now();
        self.handle
            .update(move |s: &mut PhoneShell, _| inbox::receive(s, state, now));
    }
}

/// Carries out one of the Inbox destination's asks on the library's inbox.
pub fn call_inbox(shell: &PhoneShell, ask: InboxAsk) {
    let (Some(client), Ok(rt)) = (client(), runtime::runtime()) else {
        eprintln!("systemprompt-ui: no inbox for {ask:?}");
        return;
    };
    let held = shell.slots.get::<InboxSlot>(inbox::ID);
    let ids: Vec<_> = match (&ask, held) {
        (InboxAsk::MarkRead(row), Some(slot)) => slot
            .snapshot
            .notifications
            .iter()
            .filter(|n| n.id.as_str() == row.as_str())
            .map(|n| n.id.clone())
            .collect(),
        (InboxAsk::RetryMark, Some(slot)) => slot
            .snapshot
            .action_fault
            .as_ref()
            .map(|failed| failed.marking.ids.clone())
            .unwrap_or_default(),
        _ => Vec::new(),
    };
    // Why: a notification opened by its id (a push) may not be held yet;
    // its id is read from the route, and one that is not an id names none.
    let named = match &ask {
        InboxAsk::Resolve(row) | InboxAsk::ClearResolution(row) => {
            NotificationId::try_new(row.as_str()).ok()
        },
        _ => None,
    };
    drop(rt.spawn(async move {
        let done = match (&ask, named) {
            (InboxAsk::MarkRead(_) | InboxAsk::RetryMark, _) if ids.is_empty() => Ok(()),
            (InboxAsk::MarkRead(_) | InboxAsk::RetryMark, _) => client.mark_read(ids).await,
            (InboxAsk::MarkAllRead, _) => client.mark_all_read().await,
            (InboxAsk::Refresh, _) => client.refresh().await,
            (InboxAsk::NextPage, _) => client.next_page().await,
            (InboxAsk::Resolve(_), Some(id)) => client.resolve(id).await.map(drop),
            (InboxAsk::ClearResolution(_), Some(id)) => client.clear_resolution(id).await,
            (InboxAsk::Resolve(row) | InboxAsk::ClearResolution(row), None) => {
                eprintln!("systemprompt-ui: {row:?} names no notification");
                Ok(())
            },
            (InboxAsk::RegisterPush(token), _) => {
                client
                    .register_push_token(PushProvider::Fcm, token.clone())
                    .await
            },
            (InboxAsk::RevokePush, _) => client.revoke_push_token().await,
        };
        if let Err(error) = done {
            eprintln!("systemprompt-ui: the inbox could not carry out {ask:?}: {error}");
        }
    }));
}
