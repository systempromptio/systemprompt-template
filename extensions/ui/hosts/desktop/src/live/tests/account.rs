//! Signing out: from the gate's intent as from Settings, the harness
//! client's sign-out goes out, and once it lands what the account read is
//! cleared; a sign-out that failed says why and keeps the window.

use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::signin::{SignInIntent, SignInStage};

use super::super::{Effect, Event, Gate, gate, intents};
use super::{failed, session, signed_in};

#[test]
fn signing_out_from_the_gate_ends_the_session_and_clears_the_account() {
    let mut app = signed_in();
    app.models_loaded = true;
    app.opened.select(&session(1));
    app.gate = Some(Gate::at(SignInStage::Welcome));
    gate::apply(&mut app, SignInIntent::SignOut);
    assert!(matches!(&app.take_effects()[..], [Effect::SignOut(_)]));
    app.on(Event::SignedOut(Ok(())));
    assert_eq!(app.opened.ids(), []);
    assert!(!app.models_loaded);
    assert!(app.open.is_none());
    assert!(!app.live);
    assert_eq!(app.settings.failure, None);
}

#[test]
fn the_frame_s_sign_out_ends_the_session_of_the_active_account() {
    let mut app = signed_in();
    app.take_effects();
    intents::frame(&mut app, FrameIntent::SignOut);
    assert!(matches!(&app.take_effects()[..], [Effect::SignOut(_)]));
}

#[test]
fn a_sign_out_that_failed_says_why_and_keeps_the_window() {
    let mut app = signed_in();
    app.opened.select(&session(1));
    app.on(Event::SignedOut(Err(failed(
        "the credential store is locked",
    ))));
    assert_eq!(
        app.settings.failure.as_deref(),
        Some("the credential store is locked")
    );
    assert_eq!(app.opened.ids(), [session(1)]);
}
