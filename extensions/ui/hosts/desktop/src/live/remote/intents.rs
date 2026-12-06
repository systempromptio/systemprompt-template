//! Presses on the Remote control page and the handle's answers, applied to
//! the window's state.

use systemprompt_engine::store::SessionId;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::remote::{RemoteIntent, RevokeAsk};
use systemprompt_ui_views::transcript::RowRef;

use super::super::{Effect, LiveApp};
use super::effect::{RemoteEffect, RemoteEvent};
use super::model::{phone_row, seconds_left};
use super::now_ms;

fn ask(app: &mut LiveApp, effect: RemoteEffect) {
    app.push(Effect::Remote(effect));
}

fn switch(app: &mut LiveApp, on: bool) {
    app.remote.busy = true;
    ask(app, RemoteEffect::SetEnabled(on));
}

fn toggle(app: &mut LiveApp) {
    if app.remote.view.enabled {
        switch(app, false);
    } else if app.remote.view.confirmed {
        switch(app, true);
    } else {
        app.remote.asking = true;
    }
}

fn pair(app: &mut LiveApp) {
    let desk = &mut app.remote;
    desk.creating = true;
    desk.pair_failed = None;
    desk.copied = false;
    ask(app, RemoteEffect::Pair);
}

fn rename(app: &mut LiveApp, row: RowRef) {
    let name = app
        .remote
        .view
        .phones
        .iter()
        .find(|p| phone_row(p) == row)
        .map(|p| p.name.clone())
        .unwrap_or_default();
    app.remote.name = TextEdit::new(name);
    app.remote.rename_empty = false;
    app.remote.renaming = Some(row);
}

fn save_rename(app: &mut LiveApp) {
    let name = app.remote.name.text.trim().to_owned();
    if name.is_empty() {
        app.remote.rename_empty = true;
        return;
    }
    if let Some(phone) = app.remote.renaming.take() {
        ask(app, RemoteEffect::Rename { phone, name });
    }
}

fn confirm_revoke(app: &mut LiveApp) {
    let rows = match app.remote.revoking.take() {
        Some(RevokeAsk::One(row)) => vec![row],
        Some(RevokeAsk::All) => app.remote.view.phones.iter().map(phone_row).collect(),
        None => return,
    };
    app.remote.busy = true;
    ask(app, RemoteEffect::Revoke(rows));
}

fn copy(app: &mut LiveApp) {
    if let Some(shown) = app.remote.view.pairing.clone() {
        app.remote.copied = true;
        app.push(Effect::Copy(shown.qr));
    }
}

fn open_shared(app: &mut LiveApp, row: &RowRef) {
    if let Ok(id) = SessionId::parse(row.as_str()) {
        super::super::intents::frame(app, FrameIntent::SelectSession(id));
    }
}

pub fn intent(app: &mut LiveApp, intent: RemoteIntent) {
    tracing::debug!(surface = "remote", intent = ?std::mem::discriminant(&intent), "a press reaches the host");
    match intent {
        RemoteIntent::Toggle => toggle(app),
        RemoteIntent::ConfirmEnable => {
            app.remote.asking = false;
            switch(app, true);
        },
        RemoteIntent::CancelEnable => app.remote.asking = false,
        RemoteIntent::Retry => switch(app, true),
        RemoteIntent::Pair | RemoteIntent::RefreshPairing => pair(app),
        RemoteIntent::ClosePairing => {
            app.remote.pair_failed = None;
            app.remote.copied = false;
            ask(app, RemoteEffect::CancelPairing);
        },
        RemoteIntent::CopyCode => copy(app),
        RemoteIntent::Rename(row) => rename(app, row),
        RemoteIntent::SaveRename => save_rename(app),
        RemoteIntent::CancelRename => app.remote.renaming = None,
        RemoteIntent::Revoke(row) => app.remote.revoking = Some(RevokeAsk::One(row)),
        RemoteIntent::RevokeAll => {
            if !app.remote.view.phones.is_empty() {
                app.remote.revoking = Some(RevokeAsk::All);
            }
        },
        RemoteIntent::ConfirmRevoke => confirm_revoke(app),
        RemoteIntent::CancelRevoke => app.remote.revoking = None,
        RemoteIntent::AcknowledgeKey => {
            if let Some(key) = app.remote.key_changed.take() {
                app.remote.known_key = Some(key);
            }
        },
        RemoteIntent::OpenShared(row) => open_shared(app, &row),
        // Why: core's remote member names no session a phone drives and has
        // no call to end one; the window stops showing the share.
        RemoteIntent::StopSharing(row) => app.remote.shares.retain(|s| s.session != row),
        RemoteIntent::ShowMoreLog => app.remote.log_open = true,
    }
}

// Why: the desktop key is trusted as first seen; a different one is held
// for the person to acknowledge before it is trusted in turn.
fn follow_key(app: &mut LiveApp) {
    let Some(seen) = app.remote.view.fingerprint.clone() else {
        return;
    };
    match &app.remote.known_key {
        None => app.remote.known_key = Some(seen),
        Some(known) if *known != seen => app.remote.key_changed = Some(seen),
        Some(_) => {},
    }
}

// Why: one tick is in flight while a code shows and has time left.
fn follow_countdown(app: &mut LiveApp) {
    let running = app
        .remote
        .view
        .pairing
        .as_ref()
        .is_some_and(|shown| seconds_left(shown, app.remote.now_ms) > 0);
    if running && !app.remote.ticking {
        app.remote.ticking = true;
        ask(app, RemoteEffect::Tick);
    }
}

pub fn on_event(app: &mut LiveApp, heard: RemoteEvent) {
    match heard {
        RemoteEvent::View(view) => {
            if view.pairing != app.remote.view.pairing {
                app.remote.copied = false;
            }
            app.remote.view = *view;
            app.remote.heard = true;
            app.remote.now_ms = now_ms();
            follow_key(app);
        },
        RemoteEvent::Paired(result) => {
            app.remote.creating = false;
            app.remote.pair_failed = result.err();
        },
        RemoteEvent::Done(result) => {
            app.remote.busy = false;
            if let Err(cause) = result {
                tracing::warn!(%cause, "a remote control change did not go through");
            }
        },
        RemoteEvent::Ticked(now) => {
            app.remote.ticking = false;
            app.remote.now_ms = now;
        },
    }
    follow_countdown(app);
}
