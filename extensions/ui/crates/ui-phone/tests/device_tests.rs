// What the phone asks of the device beyond the instance: the clipboard
// behind Settings' diagnostics, a picked file the device would not hand
// over, and the rendered page a host's web pane shows over the Drive's slot.

use std::sync::Arc;

use systemprompt_ui_phone::platform::{Effect, HapticKind, PickRefusal};
use systemprompt_ui_phone::state::drive_device::PagePane;
use systemprompt_ui_phone::{Destination, MemoryPlatform, PhoneState, Screen};
use systemprompt_ui_sections::drive::model::DriveScope;
use systemprompt_ui_sections::drive::{DriveAnswer, DriveIntent, DriveNoticeTitle, DriveProblem};
use systemprompt_ui_sections::settings::{
    SettingsCapability, SettingsIntent, SettingsNoticeTitle, SettingsProblem, SettingsSection,
};

use crate::scenes::drive::{BRIEF, at, drive_page, hear, listing};
use crate::support::{COMPACT, now};

fn signed_in(platform: MemoryPlatform) -> (PhoneState, Arc<MemoryPlatform>) {
    systemprompt_ui_phone::entry::install_theme();
    let platform = Arc::new(platform);
    let mut state = PhoneState::offline(COMPACT, Arc::<MemoryPlatform>::clone(&platform)).at(now());
    state.admitted = systemprompt_ui_phone::model::Admitted::ALL;
    (state, platform)
}

fn copy_diagnostics(platform: MemoryPlatform) -> (PhoneState, Arc<MemoryPlatform>) {
    let (mut state, platform) = signed_in(platform);
    "acme.example".clone_into(&mut state.preferences.instance);
    "0.87.0".clone_into(&mut state.preferences.version);
    state.routes.reset(Screen::Preferences);
    state.routes.push(Screen::Setting(SettingsSection::About));
    state.refresh_settings();
    state.settings_intent(SettingsIntent::CopyDiagnostics);
    (state, platform)
}

#[test]
fn the_diagnostics_go_to_the_devices_clipboard() {
    let (state, platform) = copy_diagnostics(MemoryPlatform::new(true));
    let copied = platform
        .effects()
        .into_iter()
        .find_map(|effect| match effect {
            Effect::TextCopied(text) => Some(text),
            _ => None,
        });
    let text = copied.expect("the diagnostics were copied");
    assert!(
        text.contains("0.87.0") && text.contains("acme.example"),
        "{text}"
    );
    assert!(state.settings.page.copied);
    assert_eq!(state.settings.page.notice, None);
}

#[test]
fn a_device_with_no_clipboard_says_the_diagnostics_were_not_copied() {
    let (state, platform) = copy_diagnostics(MemoryPlatform::default());
    assert!(
        platform
            .effects()
            .iter()
            .all(|e| !matches!(e, Effect::TextCopied(_)))
    );
    let notice = state.settings.page.notice.expect("the refusal is said");
    assert_eq!(notice.title, SettingsNoticeTitle::Copy);
    assert_eq!(
        notice.problem,
        SettingsProblem::Withheld {
            capability: SettingsCapability::Clipboard
        }
    );
    assert!(!state.settings.page.copied);
}

#[test]
fn a_file_the_device_would_not_hand_over_refuses_the_upload_once() {
    let (mut state, platform) = signed_in(MemoryPlatform::new(true));
    state.go(Destination::Documents);
    state.drive_intent(DriveIntent::Show(DriveScope::Mine));
    hear(
        &mut state,
        DriveAnswer::Listed {
            listing: listing(),
            extends: false,
        },
    );
    state.file_refused(PickRefusal::TooLarge);
    assert_eq!(state.drive.notice, None, "nobody asked for a file");
    state.drive_intent(DriveIntent::Upload);
    assert!(platform.effects().contains(&Effect::FilePickRequested));
    state.file_refused(PickRefusal::TooLarge);
    let notice = state.drive.notice.expect("the refusal is said");
    assert_eq!(notice.title, DriveNoticeTitle::Uploaded);
    assert_eq!(notice.problem, DriveProblem::FileUnread);
    assert_eq!(platform.haptics(), vec![HapticKind::Refused]);
    assert!(
        !state
            .drive
            .uploads
            .iter()
            .any(|upload| !upload.is_settled())
    );
    state.file_refused(PickRefusal::Unread);
    assert_eq!(platform.haptics().len(), 1, "the pick was answered once");
}

#[test]
fn the_web_pane_shows_the_open_page_and_hides_under_a_sheet_or_the_drawer() {
    let mut state = drive_page();
    assert_eq!(
        state.page_pane(),
        Some(PagePane {
            html: "<p>Customer brief</p>",
            policy: None,
            covered: false,
        })
    );
    state.toggle_drawer();
    assert!(state.page_pane().is_some_and(|pane| pane.covered));
    state.toggle_drawer();
    state.drive_intent(DriveIntent::AskShare(at(BRIEF)));
    assert!(state.page_pane().is_some_and(|pane| pane.covered));
    state.drive_intent(DriveIntent::CloseSheet);
    assert!(state.page_pane().is_some_and(|pane| !pane.covered));
    state.drive_intent(DriveIntent::Back);
    assert_eq!(state.page_pane(), None, "the page was left");
}
