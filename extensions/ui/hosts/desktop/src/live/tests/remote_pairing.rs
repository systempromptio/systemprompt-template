//! The window's remote effects carried out on a real remote member with no
//! instance followed: the switch is kept, the page names remote control as
//! not offered, a pairing is refused with the handle's words, an unknown
//! phone is named, and the countdown's tick answers with the clock.

use std::path::PathBuf;

use systemprompt_device_members::remote::RemoteDeskHandle;
use systemprompt_ui_views::remote::{PairingPanel, RelayState, RemoteIntent, RemoteNotOffered};
use systemprompt_ui_views::transcript::RowRef;
use tokio::runtime::{Builder, Runtime};

use super::super::remote::{self, RemoteEffect, RemoteEvent, answer, page_model};
use super::remote::PHONE;
use super::signed_in;

fn runtime() -> Runtime {
    Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap_or_else(|e| panic!("{e}"))
}

fn state_dir() -> PathBuf {
    std::env::temp_dir().join(format!("harness-remote-{}", uuid::Uuid::new_v4()))
}

fn attached() -> (RemoteDeskHandle, PathBuf) {
    let dir = state_dir();
    let handle = RemoteDeskHandle::default();
    handle.attach_state(&dir).unwrap_or_else(|e| panic!("{e}"));
    (handle, dir)
}

#[test]
fn turning_on_is_kept_and_signed_out_is_not_offered() {
    let rt = runtime();
    let (handle, dir) = attached();
    let mut app = signed_in();
    remote::on_event(&mut app, RemoteEvent::View(Box::new(handle.view())));
    assert_eq!(page_model(&app).relay, RelayState::Off);
    remote::intent(&mut app, RemoteIntent::Toggle);
    remote::intent(&mut app, RemoteIntent::ConfirmEnable);
    let done = rt.block_on(answer(&handle, RemoteEffect::SetEnabled(true)));
    assert_eq!(done, RemoteEvent::Done(Ok(())));
    remote::on_event(&mut app, done);
    remote::on_event(&mut app, RemoteEvent::View(Box::new(handle.view())));
    let model = page_model(&app);
    assert!(model.enabled);
    assert!(!model.busy);
    assert_eq!(
        model.relay,
        RelayState::NotOffered(RemoteNotOffered::SignedOut)
    );
    let again = RemoteDeskHandle::default();
    again.attach_state(&dir).unwrap_or_else(|e| panic!("{e}"));
    assert!(again.view().enabled, "the switch outlives the window");
    // Why: discard-ok: a temporary folder left behind is harmless.
    let _removed = std::fs::remove_dir_all(dir);
}

#[test]
fn a_pairing_with_no_relay_fails_with_the_handles_words() {
    let rt = runtime();
    let (handle, dir) = attached();
    let mut app = signed_in();
    remote::intent(&mut app, RemoteIntent::Pair);
    let heard = rt.block_on(answer(&handle, RemoteEffect::Pair));
    remote::on_event(&mut app, heard);
    assert!(matches!(
        page_model(&app).pairing,
        PairingPanel::Failed { .. }
    ));
    let renamed = rt.block_on(answer(
        &handle,
        RemoteEffect::Rename {
            phone: RowRef(PHONE.to_owned()),
            name: "Pixel".to_owned(),
        },
    ));
    assert!(matches!(renamed, RemoteEvent::Done(Err(_))));
    let revoked = rt.block_on(answer(
        &handle,
        RemoteEffect::Revoke(vec![RowRef(PHONE.to_owned())]),
    ));
    assert!(matches!(revoked, RemoteEvent::Done(Err(_))));
    assert_eq!(
        rt.block_on(answer(&handle, RemoteEffect::CancelPairing)),
        RemoteEvent::Done(Ok(()))
    );
    // Why: discard-ok: a temporary folder left behind is harmless.
    let _removed = std::fs::remove_dir_all(dir);
}

#[test]
fn the_countdown_tick_answers_with_the_clock() {
    let rt = runtime();
    let handle = RemoteDeskHandle::default();
    let before = chrono::Utc::now().timestamp_millis();
    let RemoteEvent::Ticked(at) = rt.block_on(answer(&handle, RemoteEffect::Tick)) else {
        panic!("no tick");
    };
    assert!(at >= before + 900);
}
