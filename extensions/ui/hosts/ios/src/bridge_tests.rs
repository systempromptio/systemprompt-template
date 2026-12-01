//! The device's answers reach the phone state on its next poll: a push token
//! becomes the token intent, a scanned code fills the pairing step, dictation
//! fills the composer after what was typed, a tapped notification opens its
//! destination, and the requests the shell serves are taken once.

use std::ffi::CString;
use std::sync::Arc;

use systemprompt_ui_phone::{
    Destination, DevicePlatform, Effect, Intent, MemoryPlatform, PhoneState, Screen,
};

use crate::bridge::{
    self, Answer, REQUEST_DICTATION, REQUEST_PAIRING_SCAN, REQUEST_PUSH_TOKEN,
    sp_ui_phone_dictated, sp_ui_phone_take_requests, sp_ui_phone_theme,
};

fn phone() -> (PhoneState, Arc<MemoryPlatform>) {
    let platform = Arc::new(MemoryPlatform::default());
    let device: Arc<dyn DevicePlatform> = platform.clone();
    (PhoneState::offline((393.0, 852.0), device), platform)
}

// One test: the queues are process-wide, so the cases run in order.
#[test]
fn answers_reach_the_phone_state_on_its_next_poll() {
    let (mut state, platform) = phone();
    assert!(!bridge::deliver(&mut state), "nothing is held at first");

    bridge::request(REQUEST_PUSH_TOKEN);
    bridge::request(REQUEST_PAIRING_SCAN);
    assert_eq!(
        sp_ui_phone_take_requests(),
        REQUEST_PUSH_TOKEN | REQUEST_PAIRING_SCAN
    );
    assert_eq!(sp_ui_phone_take_requests(), 0, "a request is served once");

    bridge::answer(Answer::PushToken("ab12".to_owned()));
    bridge::answer(Answer::Scanned("PAIR-SHELL-01".to_owned()));
    assert!(bridge::deliver(&mut state));
    assert!(state.outbox.contains(&Intent::PushToken("ab12".to_owned())));
    assert!(
        state
            .outbox
            .contains(&Intent::PairingCode("PAIR-SHELL-01".to_owned()))
    );
    assert_eq!(state.pairing.text, "PAIR-SHELL-01");

    state.dictate();
    assert!(platform.effects().contains(&Effect::DictationRequested));
    bridge::request(REQUEST_DICTATION);
    assert_eq!(sp_ui_phone_take_requests(), REQUEST_DICTATION);
    state.composer.text = "Please".to_owned();
    let partial = CString::new("tidy the").expect("no NUL");
    let last = CString::new("tidy the docs").expect("no NUL");
    // SAFETY: both are NUL-terminated strings.
    unsafe {
        sp_ui_phone_dictated(partial.as_ptr(), false);
        sp_ui_phone_dictated(last.as_ptr(), true);
    }
    bridge::deliver(&mut state);
    assert_eq!(state.composer.text, "Please tidy the docs");

    bridge::answer(Answer::NotificationOpened {
        id: "n-1".to_owned(),
        category: "notification".to_owned(),
    });
    bridge::deliver(&mut state);
    assert_eq!(state.routes.top(), &Destination::Inbox.screen());
    assert!(state.outbox.contains(&Intent::MarkRead("n-1".to_owned())));

    bridge::answer(Answer::NotificationOpened {
        id: "call-1".to_owned(),
        category: "approval".to_owned(),
    });
    bridge::deliver(&mut state);
    assert_eq!(state.routes.top(), &Screen::Approvals);

    state.dark = Some(true);
    bridge::note_theme(&state);
    assert_eq!(sp_ui_phone_theme(), 1);
    state.dark = None;
    bridge::note_theme(&state);
    assert_eq!(sp_ui_phone_theme(), -1);
}
