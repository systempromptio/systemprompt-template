//! The platform requests in the host loop: a save and its three ends, a
//! folder chosen, Present taking and giving back full screen and the
//! keep-awake hold, files dropped on a folder, and a notification's click.

use std::path::PathBuf;
use std::sync::Arc;

use crate::platform::file_drop::{DropFolder, DropHover};
use crate::platform::folder_picker::FolderRequest;
use crate::platform::full_screen::PresentKey;
use crate::platform::keep_awake::AwakeAsk;
use crate::platform::notify_click::{ClickStep, Notice, NoticeKind, NoticeTarget};
use crate::platform::save_dialog::SaveRequest;
use systemprompt_ui_views::components::theme::rune::FileDialogError;

use super::super::platform_requests::{
    PlatformEffect, PlatformEvent, SaveEnd, choose_folder, keep_awake, present, present_key,
    quitting, save,
};
use super::super::{Effect, Event, LiveApp};
use super::{session, signed_in};

fn platform(app: &mut LiveApp) -> Vec<PlatformEffect> {
    app.take_effects()
        .into_iter()
        .filter_map(|e| match e {
            Effect::Platform(p) => Some(p),
            _ => None,
        })
        .collect()
}

fn request() -> SaveRequest {
    SaveRequest {
        title: "Save".to_owned(),
        file_name: "notes.md".to_owned(),
        directory: None,
    }
}

#[test]
fn a_save_asks_once_and_records_each_end() {
    let mut app = signed_in();
    let bytes: Arc<[u8]> = Arc::from(b"hello".as_slice());
    save(&mut app, request(), Arc::clone(&bytes));
    save(&mut app, request(), Arc::clone(&bytes));
    let asked = platform(&mut app);
    assert_eq!(asked.len(), 1);
    assert!(
        matches!(&asked[0], PlatformEffect::Save { request, .. } if request.file_name == "notes.md")
    );
    assert!(app.platform.saving);
    for end in [
        SaveEnd::Cancelled,
        SaveEnd::Failed(FileDialogError("no portal".to_owned()).into()),
        SaveEnd::Saved(PathBuf::from("/tmp/notes.md")),
    ] {
        let said = format!("{end:?}");
        app.on(Event::Platform(PlatformEvent::Saved(end)));
        assert!(!app.platform.saving);
        assert_eq!(format!("{:?}", app.platform.saved), format!("Some({said})"));
    }
}

#[test]
fn a_folder_chosen_is_kept_and_a_closed_dialog_is_none() {
    let mut app = signed_in();
    let ask = FolderRequest {
        title: "Choose".to_owned(),
        start: None,
    };
    choose_folder(&mut app, ask.clone());
    assert_eq!(platform(&mut app), vec![PlatformEffect::ChooseFolder(ask)]);
    app.on(Event::Platform(PlatformEvent::FolderChosen(Ok(Some(
        "/work/b".into(),
    )))));
    assert_eq!(
        app.platform.folder,
        Some(Ok(Some(PathBuf::from("/work/b"))))
    );
    assert!(!app.platform.choosing);
}

#[test]
fn present_takes_full_screen_and_the_hold_and_escape_gives_both_back() {
    let mut app = signed_in();
    present(&mut app, true);
    assert_eq!(
        platform(&mut app),
        vec![
            PlatformEffect::FullScreen(true),
            PlatformEffect::KeepAwake(AwakeAsk::Hold)
        ]
    );
    app.on(Event::Platform(PlatformEvent::FullScreenChanged(true)));
    assert!(app.platform.present.is_some());
    assert!(!present_key(&mut app, PresentKey::Other));
    assert!(present_key(&mut app, PresentKey::Escape));
    assert_eq!(
        platform(&mut app),
        vec![
            PlatformEffect::FullScreen(false),
            PlatformEffect::KeepAwake(AwakeAsk::Release)
        ]
    );
    assert!(!app.platform.awake.held());
}

#[test]
fn leaving_full_screen_elsewhere_ends_present_and_lets_go() {
    let mut app = signed_in();
    present(&mut app, true);
    app.on(Event::Platform(PlatformEvent::FullScreenChanged(true)));
    platform(&mut app);
    app.on(Event::Platform(PlatformEvent::FullScreenChanged(false)));
    assert!(app.platform.present.is_none());
    assert_eq!(
        platform(&mut app),
        vec![PlatformEffect::KeepAwake(AwakeAsk::Release)]
    );
}

#[test]
fn a_window_already_full_screen_stays_so_after_present() {
    let mut app = signed_in();
    app.on(Event::Platform(PlatformEvent::FullScreenChanged(true)));
    present(&mut app, true);
    assert_eq!(
        platform(&mut app),
        vec![PlatformEffect::KeepAwake(AwakeAsk::Hold)]
    );
    present(&mut app, false);
    assert_eq!(
        platform(&mut app),
        vec![PlatformEffect::KeepAwake(AwakeAsk::Release)]
    );
}

#[test]
fn runs_share_one_hold_and_quitting_releases_it() {
    let mut app = signed_in();
    keep_awake(&mut app, "run-1", true);
    keep_awake(&mut app, "run-2", true);
    keep_awake(&mut app, "run-1", false);
    assert_eq!(
        platform(&mut app),
        vec![PlatformEffect::KeepAwake(AwakeAsk::Hold)]
    );
    present(&mut app, true);
    platform(&mut app);
    quitting(&mut app);
    assert_eq!(
        platform(&mut app),
        vec![PlatformEffect::KeepAwake(AwakeAsk::Release)],
        "a closing window is not taken out of full screen first"
    );
    assert!(!app.platform.awake.held());
    assert!(app.platform.present.is_none());
}

#[test]
fn files_dropped_on_a_folder_become_one_upload() {
    let mut app = signed_in();
    let folder = DropFolder {
        id: "f1".to_owned(),
        name: "Reports".to_owned(),
    };
    let paths = vec![
        PathBuf::from("/a.txt"),
        PathBuf::from("/a.txt"),
        PathBuf::from("/b.txt"),
    ];
    app.platform.drop.hovered(Some(&folder), true, Some(&paths));
    assert!(matches!(
        app.platform.drop.hover,
        DropHover::Over { count: 2, .. }
    ));
    app.on(Event::Platform(PlatformEvent::FilesDropped(paths)));
    let upload = app
        .platform
        .upload
        .clone()
        .unwrap_or_else(|| panic!("no upload"));
    assert_eq!(upload.folder, folder);
    assert_eq!(upload.paths.len(), 2);
    assert_eq!(app.platform.drop.hover, DropHover::Idle);
}

#[test]
fn files_dropped_with_no_folder_under_them_upload_nothing() {
    let mut app = signed_in();
    app.on(Event::Platform(PlatformEvent::FilesDropped(vec![
        "/a.txt".into(),
    ])));
    assert_eq!(app.platform.upload, None);
}

#[test]
fn a_notice_click_brings_the_window_forward_then_opens_its_run() {
    let mut app = signed_in();
    let id = session(7);
    let notice = Notice::Run {
        kind: NoticeKind::Finished,
        routine: "Digest".to_owned(),
        run_title: "Monday".to_owned(),
        target: NoticeTarget::Run {
            backend: "local".to_owned(),
            run: id.to_string(),
        },
    };
    app.on(Event::Platform(PlatformEvent::NoticeClicked(notice)));
    let forward = vec![ClickStep::Restore, ClickStep::Show, ClickStep::Focus];
    assert!(app.take_effects().iter().any(
        |e| matches!(e, Effect::Platform(PlatformEffect::Forward(steps)) if *steps == forward)
    ));
    assert!(app.current() == Some(&id) || app.restore.as_ref() == Some(&id));
}

#[test]
fn a_while_closed_click_only_brings_the_window_forward() {
    let mut app = signed_in();
    let Some(notice) = Notice::while_closed(3) else {
        panic!("three runs make a notice");
    };
    app.on(Event::Platform(PlatformEvent::NoticeClicked(notice)));
    assert_eq!(
        platform(&mut app),
        vec![PlatformEffect::Forward(vec![
            ClickStep::Restore,
            ClickStep::Show,
            ClickStep::Focus
        ])]
    );
}
