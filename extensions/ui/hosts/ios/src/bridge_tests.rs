//! The device's answers reach the phone state on its next poll.
//!
//! A push token becomes the token intent, a scanned code fills the pairing step and a
//! refused camera leaves it typed, dictation's settled words join the
//! composer, the notification permission and reduced motion are kept, a
//! tapped notification's route opens once the phone can, and the requests
//! the shell serves are taken once.

use std::ffi::CString;
use std::sync::Arc;

use systemprompt_ui_phone::model::Camera;
use systemprompt_ui_phone::platform::PushPermission;
use systemprompt_ui_phone::{DevicePlatform, Effect, Intent, MemoryPlatform, PhoneState, Screen};

use crate::bridge::{
    self, Answer, REQUEST_DICTATION_START, REQUEST_DICTATION_STOP, REQUEST_PAIRING_SCAN,
    REQUEST_PUSH_PERMISSION, REQUEST_PUSH_TOKEN, sp_ui_phone_dictation, sp_ui_phone_pairing_closed,
    sp_ui_phone_take_requests, sp_ui_phone_theme,
};
use crate::phone::IosDevice;

fn phone() -> (PhoneState, Arc<MemoryPlatform>) {
    let platform = Arc::new(MemoryPlatform::default());
    let device: Arc<dyn DevicePlatform> = Arc::<MemoryPlatform>::clone(&platform);
    (PhoneState::offline((393.0, 852.0), device), platform)
}

// Why: the bridge queues are process-wide, so the cases share one test to run
// in order.
#[test]
fn answers_reach_the_phone_state_on_its_next_poll() {
    let (mut state, platform) = phone();
    assert!(!bridge::deliver(&mut state), "nothing is held at first");

    let device = IosDevice::default();
    device.request_push_token();
    device.request_pairing_scan();
    device.start_dictation();
    device.stop_dictation();
    device.request_push_permission();
    assert_eq!(
        sp_ui_phone_take_requests(),
        REQUEST_PUSH_TOKEN
            | REQUEST_PAIRING_SCAN
            | REQUEST_DICTATION_START
            | REQUEST_DICTATION_STOP
            | REQUEST_PUSH_PERMISSION
    );
    assert_eq!(sp_ui_phone_take_requests(), 0, "a request is served once");

    bridge::answer(Answer::PushToken("ab12".to_owned()));
    bridge::answer(Answer::Scanned("PAIR-SHELL-01".to_owned()));
    assert!(bridge::deliver(&mut state));
    assert!(state.outbox.contains(&Intent::PushToken("ab12".to_owned())));
    assert_eq!(state.pairing.text, "PAIR-SHELL-01");
    bridge::answer(Answer::ScanRefused);
    bridge::deliver(&mut state);
    assert_eq!(state.camera, Camera::Denied);
    state.camera = Camera::Scanning;
    sp_ui_phone_pairing_closed(false);
    bridge::deliver(&mut state);
    assert_eq!(
        state.camera,
        Camera::Off,
        "a closed scanner leaves the code typed"
    );

    state.start_dictation();
    assert!(platform.effects().contains(&Effect::DictationStarted));
    state.conversation.draft = systemprompt_ui_components::theme::rune::TextEdit::new("Please");
    let partial = CString::new("tidy the").expect("no NUL");
    let last = CString::new("tidy the docs").expect("no NUL");
    // SAFETY: both are NUL-terminated strings.
    unsafe {
        sp_ui_phone_dictation(0, partial.as_ptr());
        sp_ui_phone_dictation(1, last.as_ptr());
    }
    bridge::deliver(&mut state);
    assert_eq!(state.conversation.draft.text, "Please tidy the docs");
    // SAFETY: a NUL-terminated string.
    unsafe { sp_ui_phone_dictation(9, last.as_ptr()) };
    assert!(
        !bridge::deliver(&mut state),
        "a dictation report of an unknown kind is dropped"
    );

    bridge::answer(Answer::PushPermission(PushPermission::Denied));
    bridge::answer(Answer::ReducedMotion(true));
    bridge::deliver(&mut state);
    assert_eq!(state.push_permission, Some(PushPermission::Denied));
    assert!(state.reduced_motion);

    bridge::answer(Answer::Route("approvals".to_owned()));
    bridge::deliver(&mut state);
    assert_eq!(state.routes.top(), &Screen::SignIn, "held while signed out");
    state.routes.reset(Screen::Home);
    state.admitted.approvals = true;
    assert!(bridge::deliver(&mut state));
    assert_eq!(state.routes.top(), &Screen::Approvals);

    assert!(device.pick_file(), "the shell has a picker");
    assert_eq!(sp_ui_phone_take_requests(), bridge::REQUEST_FILE_PICK);
    bridge::answer(Answer::FileClosed);
    assert!(
        bridge::deliver(&mut state),
        "a pick nobody waits on is taken"
    );
    assert_eq!(state.drive.notice, None);

    state.dark = Some(true);
    bridge::note_theme(&state);
    assert_eq!(sp_ui_phone_theme(), 1);
    state.dark = None;
    bridge::note_theme(&state);
    assert_eq!(sp_ui_phone_theme(), -1);
}

#[test]
fn what_the_device_keeps_survives_a_restart_and_a_bad_file_reads_as_nothing() {
    let dir = std::env::temp_dir().join(format!("sp-ios-kept-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a scratch directory");
    let device = IosDevice::in_dir(&dir);
    assert!(device.write_kept("systemprompt.instance", "https://a.example"));
    assert!(
        !dir.join("device.json.partial").exists(),
        "the write is renamed into place"
    );
    let again = IosDevice::in_dir(&dir);
    assert_eq!(
        again.read_kept("systemprompt.instance").as_deref(),
        Some("https://a.example")
    );
    std::fs::write(dir.join("device.json"), b"{not json").expect("a broken file");
    assert_eq!(
        IosDevice::in_dir(&dir).read_kept("systemprompt.instance"),
        None
    );
    std::fs::remove_dir_all(&dir).expect("the scratch directory is removed");
}
