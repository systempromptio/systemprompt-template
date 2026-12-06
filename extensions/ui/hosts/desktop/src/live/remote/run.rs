//! Remote control's effects carried out on the tokio side through core's
//! remote member, its view followed into the window, and the member given
//! the engine and the desktop key's sealer at startup.

use std::time::Duration;

use systemprompt_device::accounts::computer_name;
use systemprompt_device::secure::platform_sealer;
use systemprompt_device_members::remote::{
    DeskPhone, RemoteDeskError, RemoteDeskExtension, RemoteDeskHandle, RemoteDeskHost,
};
use systemprompt_engine::run::Engine;
use systemprompt_harness::extension::SpContext;
use systemprompt_harness_brand::Identity;
use systemprompt_ui_views::components::theme::rune::Tx;
use systemprompt_ui_views::transcript::RowRef;

use super::super::LiveApp;
use super::super::runner::{ServiceLink, settle};
use super::effect::{PairFailure, RemoteEffect, RemoteEvent, RemoteFault};
use super::{intents, now_ms};

const TICK: Duration = Duration::from_secs(1);

// Why: the desktop key is sealed as the accounts' credentials are; a key
// that cannot be sealed leaves remote control unavailable, which the
// handle's view names, and the window starts either way.
pub fn attach(
    handle: &RemoteDeskHandle,
    context: &SpContext,
    engine: &Engine,
    identity: &Identity,
) {
    let host = RemoteDeskHost {
        engine: engine.clone(),
        sealer: platform_sealer(identity.app_id()),
        name: identity.device_label(&computer_name()),
        protocol: crate::live::product::remote_protocol(),
    };
    let dir = context.paths.extension_state(&RemoteDeskExtension::ID);
    if let Err(error) = handle.attach_host(&dir, host) {
        tracing::warn!(%error, "remote control could not keep its key on this machine");
    }
}

fn found(handle: &RemoteDeskHandle, row: &RowRef) -> Option<DeskPhone> {
    handle
        .view()
        .phones
        .into_iter()
        .find(|phone| phone.id.to_string() == row.as_str())
}

const fn refused(error: &RemoteDeskError) -> bool {
    matches!(
        error,
        RemoteDeskError::Relay { status: 401 | 403 } | RemoteDeskError::Credentials
    )
}

async fn revoke(handle: &RemoteDeskHandle, rows: &[RowRef]) -> Result<(), RemoteDeskError> {
    for row in rows {
        let phone = found(handle, row).ok_or(RemoteDeskError::UnknownPhone)?;
        handle.revoke(&phone.id).await?;
    }
    Ok(())
}

pub(crate) async fn answer(handle: &RemoteDeskHandle, effect: RemoteEffect) -> RemoteEvent {
    match effect {
        RemoteEffect::SetEnabled(on) => {
            RemoteEvent::Done(handle.set_enabled(on).map_err(RemoteFault::from))
        },
        RemoteEffect::Pair => RemoteEvent::Paired(handle.pair().await.map(|_| ()).map_err(|e| {
            if refused(&e) {
                PairFailure::Refused
            } else {
                PairFailure::Failed(RemoteFault::from(e))
            }
        })),
        RemoteEffect::CancelPairing => {
            handle.cancel_pairing();
            RemoteEvent::Done(Ok(()))
        },
        RemoteEffect::Rename { phone, name } => RemoteEvent::Done(match found(handle, &phone) {
            Some(found) => handle
                .rename(&found.id, &name)
                .map(|_| ())
                .map_err(RemoteFault::from),
            None => Err(RemoteFault::from(RemoteDeskError::UnknownPhone)),
        }),
        RemoteEffect::Revoke(rows) => {
            RemoteEvent::Done(revoke(handle, &rows).await.map_err(RemoteFault::from))
        },
        RemoteEffect::Tick => {
            tokio::time::sleep(TICK).await;
            RemoteEvent::Ticked(now_ms())
        },
    }
}

fn deliver(link: &'static ServiceLink, heard: RemoteEvent) {
    link.handle.update(move |app: &mut LiveApp, _: &mut Tx| {
        intents::on_event(app, heard);
        settle(app);
    });
}

pub fn run(link: &'static ServiceLink, effect: RemoteEffect) {
    let handle = link.services.remote.clone();
    link.spawn_task("remote answer", async move {
        let heard = answer(&handle, effect).await;
        deliver(link, heard);
    });
}

// Why: every change the handle announces (the relay's state, a phone's
// presence, a pairing used) reaches the window as a fresh view.
pub fn watch(link: &'static ServiceLink) {
    let handle = link.services.remote.clone();
    link.follow_task("remote watch", async move {
        let mut changes = handle.changes();
        loop {
            deliver(link, RemoteEvent::View(Box::new(handle.view())));
            if changes.changed().await.is_err() {
                break;
            }
        }
    });
}
