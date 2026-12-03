//! Leaving Knowledge with an unsaved edit: every kind of navigation asks,
//! Keep editing stays, and Discard goes where the person was going.

use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::knowledge::document::{DocumentSave, KnowledgeDocumentIntent};
use systemprompt_ui_views::settings::SettingsSection;

use super::super::settings::SETTINGS_ID;
use super::super::tests::session;
use super::super::{LiveApp, Page, intents, palette, scheduled};
use super::tests::{Rig, rig};
use super::{ID, document_intent, is_open};

fn make_dirty(rig: &mut Rig) {
    rig.open_doc(0);
    rig.app.knowledge.doc.save = DocumentSave::Dirty;
}

type Reached = Box<dyn Fn(&Page) -> bool>;

fn asks_then_goes(rig: &mut Rig, press: &dyn Fn(&mut LiveApp), reached: &dyn Fn(&Page) -> bool) {
    make_dirty(rig);
    press(&mut rig.app);
    assert!(is_open(&rig.app));
    assert!(rig.app.knowledge.doc.confirm_discard);
    document_intent(&mut rig.app, KnowledgeDocumentIntent::KeepEditing);
    assert!(is_open(&rig.app));
    assert!(rig.app.knowledge.leaving.is_none());
    press(&mut rig.app);
    assert!(is_open(&rig.app));
    document_intent(&mut rig.app, KnowledgeDocumentIntent::ConfirmDiscard);
    rig.pump();
    assert!(reached(&rig.app.page), "reached {:?}", rig.app.page);
}

fn frame_press(intent: FrameIntent) -> impl Fn(&mut LiveApp) {
    move |app| intents::frame(app, intent.clone())
}

fn destination(id: &str) -> impl Fn(&Page) -> bool + '_ {
    move |page| matches!(page, Page::Destination(at) if at == id)
}

#[test]
fn each_frame_navigation_asks_before_leaving_an_unsaved_edit() {
    let cases: Vec<(FrameIntent, Reached)> = vec![
        (
            FrameIntent::OpenDestination(scheduled::ID.to_owned()),
            Box::new(destination(scheduled::ID)),
        ),
        (FrameIntent::OpenHome, Box::new(|p| matches!(p, Page::Home))),
        (
            FrameIntent::SelectSession(session(1)),
            Box::new(|p| matches!(p, Page::Session)),
        ),
        (
            FrameIntent::NewSession,
            Box::new(|p| matches!(p, Page::Session)),
        ),
        (
            FrameIntent::OpenDestination(SETTINGS_ID.to_owned()),
            Box::new(destination(SETTINGS_ID)),
        ),
    ];
    for (intent, reached) in cases {
        let mut rig = rig();
        asks_then_goes(&mut rig, &frame_press(intent), reached.as_ref());
    }
}

#[test]
fn back_and_forward_ask_before_leaving_an_unsaved_edit() {
    let mut rig = rig();
    intents::frame(&mut rig.app, FrameIntent::OpenHome);
    intents::frame(&mut rig.app, FrameIntent::OpenDestination(ID.to_owned()));
    rig.pump();
    asks_then_goes(&mut rig, &frame_press(FrameIntent::GoBack), &|p| {
        matches!(p, Page::Home)
    });
    intents::frame(&mut rig.app, FrameIntent::GoForward);
    rig.pump();
    assert!(is_open(&rig.app));
    intents::frame(
        &mut rig.app,
        FrameIntent::OpenDestination(scheduled::ID.to_owned()),
    );
    intents::frame(&mut rig.app, FrameIntent::GoBack);
    rig.pump();
    assert!(is_open(&rig.app));
    asks_then_goes(
        &mut rig,
        &frame_press(FrameIntent::GoForward),
        &destination(scheduled::ID),
    );
}

#[test]
fn the_palette_asks_before_leaving_an_unsaved_edit() {
    let mut rig = rig();
    let to_scheduled = format!("OpenDestination:{}", scheduled::ID);
    asks_then_goes(
        &mut rig,
        &|app| palette::run(app, &to_scheduled),
        &destination(scheduled::ID),
    );
    let mut rig = super::tests::rig();
    let to_section = format!("Settings:{}", SettingsSection::Account.id());
    asks_then_goes(
        &mut rig,
        &|app| palette::run(app, &to_section),
        &destination(SETTINGS_ID),
    );
}
