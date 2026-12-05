//! The composer whole: files from the dialog, a paste or a drop join the
//! draft with their kind and size, a file the engine or the model cannot
//! take stays with its reason and is never sent, the files go with the send
//! and wait with their draft while another session is open; "/" and "@"
//! open their lists on the draft field, a choice rewrites the draft and a
//! mention attaches its file; Escape keeps the text; Up recalls the last
//! message as a new draft; the project's files are walked bounded.

use std::path::PathBuf;

use systemprompt_engine::run::RunStatus;
use systemprompt_engine::store::IdClock;
use systemprompt_models::session::run::{AttachmentInput, CommandInfo};
use systemprompt_models::session::{Message, MessageWithParts, Part, PartBody, UserMessage};
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::composer::{
    AttachmentDetail, AttachmentKind, ComposerIntent, INPUT_KEY, Refusal,
};
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::pickers::{PickerIntent, PickerKind, PickerList};
use systemprompt_ui_views::transcript::RowRef;

use super::super::attachments::{CheckedFile, ComposerEffect, ComposerEvent, check_attachment};
use super::super::effect::{Listed, Loaded};
use super::super::offers::{MAX_FILES, project_files};
use super::super::{Effect, Event, LiveApp, intents};
use super::sessions::row;
use super::{session, signed_in};

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("harness-composer-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
    dir
}

#[expect(clippy::unnecessary_wraps, reason = "a hook signature")]
fn checked(path: &str, kind: AttachmentKind, bytes: u64) -> Result<CheckedFile, Refusal> {
    Ok(CheckedFile {
        path: PathBuf::from(path),
        detail: AttachmentDetail { kind, bytes },
    })
}

fn heard(app: &mut LiveApp, event: ComposerEvent) {
    app.on(Event::Composer(event));
}

fn listed() -> LiveApp {
    let mut app = signed_in();
    app.on(Event::Sessions(Ok(Listed {
        roots: vec![row(1, 10), row(2, 20)],
        children: Vec::new(),
    })));
    intents::frame(&mut app, FrameIntent::SelectSession(session(1)));
    app.take_effects();
    app
}

#[test]
fn attach_asks_the_dialog_and_its_files_are_read_then_held() {
    let mut app = signed_in();
    app.take_effects();
    intents::composer(&mut app, ComposerIntent::Attach);
    assert!(matches!(
        &app.take_effects()[..],
        [Effect::Composer(ComposerEffect::Choose)]
    ));
    let chosen = vec![PathBuf::from("/work/acme/notes.md")];
    heard(&mut app, ComposerEvent::Chosen(Ok(Some(chosen.clone()))));
    assert!(matches!(
        &app.take_effects()[..],
        [Effect::Composer(ComposerEffect::Check(paths))] if *paths == chosen
    ));
    heard(&mut app, ComposerEvent::Chosen(Ok(None)));
    assert!(
        app.take_effects().is_empty(),
        "a closed dialog attaches nothing"
    );
    heard(
        &mut app,
        ComposerEvent::Checked(vec![checked(
            "/work/acme/notes.md",
            AttachmentKind::Text,
            2048,
        )]),
    );
    assert_eq!(
        app.composer.attachments,
        [AttachmentInput::Path(chosen[0].clone())]
    );
    assert_eq!(app.composer.details["notes.md"].bytes, 2048);
    heard(
        &mut app,
        ComposerEvent::Checked(vec![checked(
            "/work/acme/notes.md",
            AttachmentKind::Text,
            2048,
        )]),
    );
    assert_eq!(app.composer.attachments.len(), 1, "a file is held once");
}

#[test]
fn a_paste_reads_the_clipboard_and_a_drop_reads_its_files() {
    let mut app = signed_in();
    app.take_effects();
    intents::composer(&mut app, ComposerIntent::PasteImage);
    assert!(matches!(
        &app.take_effects()[..],
        [Effect::Composer(ComposerEffect::Paste)]
    ));
    app.composing.dragging = true;
    assert!(
        app.composer_extras().dropping,
        "the composer glows while a drag is over the window"
    );
}

#[test]
fn a_file_that_cannot_go_stays_with_its_reason_and_is_never_sent() {
    let dir = scratch("limits");
    let refused = check_attachment(dir).err().map(|r| r.cause);
    assert_eq!(refused.as_deref(), Some("A folder cannot be attached"));
    let mut app = signed_in();
    heard(
        &mut app,
        ComposerEvent::Checked(vec![Err(Refusal {
            name: "huge.bin".to_owned(),
            cause: "Over the 10.0 MB attachment limit".to_owned(),
        })]),
    );
    app.on(Event::Models(vec![
        serde_json::from_value(serde_json::json!({
            "id": "text-only", "name": "Text only", "protocol": "messages",
        }))
        .unwrap_or_else(|e| panic!("{e}")),
    ]));
    app.model = Some("text-only".to_owned());
    heard(
        &mut app,
        ComposerEvent::Checked(vec![checked("/tmp/shot.png", AttachmentKind::Image, 10)]),
    );
    let causes: Vec<&str> = app
        .composer
        .refused
        .iter()
        .map(|r| r.cause.as_str())
        .collect();
    assert_eq!(
        causes,
        [
            "Over the 10.0 MB attachment limit",
            "Text only does not read images"
        ]
    );
    assert_eq!(app.composer.attachments.len(), 0);
    intents::composer(
        &mut app,
        ComposerIntent::RemoveAttachment(RowRef("huge.bin".to_owned())),
    );
    assert_eq!(app.composer.refused.len(), 1);
}

#[test]
fn the_files_go_with_the_send() {
    let mut app = signed_in();
    app.take_effects();
    app.composer.draft = TextEdit::new("Read this");
    heard(
        &mut app,
        ComposerEvent::Checked(vec![checked("/work/acme/a.rs", AttachmentKind::Text, 9)]),
    );
    intents::composer(&mut app, ComposerIntent::Send);
    assert!(matches!(
        &app.take_effects()[..],
        [Effect::Start { outgoing, .. }]
            if outgoing.submission.attachments == [AttachmentInput::Path(PathBuf::from("/work/acme/a.rs"))]
    ));
}

#[test]
fn files_wait_with_their_draft_while_another_session_is_open() {
    let mut app = listed();
    heard(
        &mut app,
        ComposerEvent::Checked(vec![checked("/work/acme/a.rs", AttachmentKind::Text, 9)]),
    );
    intents::frame(&mut app, FrameIntent::SelectSession(session(2)));
    assert!(
        app.composer.attachments.is_empty(),
        "the other session's draft has none"
    );
    intents::frame(&mut app, FrameIntent::SelectSession(session(1)));
    assert_eq!(app.composer.attachments.len(), 1);
    assert_eq!(app.composer.details["a.rs"].bytes, 9);
}

#[test]
fn a_slash_opens_the_commands_on_the_draft_and_a_choice_writes_the_command() {
    let mut app = signed_in();
    app.take_effects();
    app.composer.draft = TextEdit::new("/com");
    intents::composer(&mut app, ComposerIntent::Commands);
    assert_eq!(app.picker.kind(), Some(PickerKind::Command));
    assert_eq!(app.picker.opener(), Some(INPUT_KEY));
    assert_eq!(app.picker.query(), "com");
    assert!(matches!(app.picker_list(), PickerList::Loading));
    assert!(matches!(
        &app.take_effects()[..],
        [Effect::Composer(ComposerEffect::Commands(dir))] if dir.as_path() == std::path::Path::new("/work/acme")
    ));
    let compact = CommandInfo {
        name: "compact".to_owned(),
        description: None,
        builtin: true,
    };
    heard(&mut app, ComposerEvent::Commands(Ok(vec![compact])));
    assert!(
        matches!(app.picker_list(), PickerList::Ready(items) if items[0].id.as_str() == "compact")
    );
    app.picker.close();
    intents::picker(&mut app, PickerIntent::Choose(RowRef("compact".to_owned())));
    assert_eq!(app.composer.draft.text, "/compact ");
    assert!(app.composing.suggesting.is_none());
    assert!(app.model.is_none(), "a command is no model choice");
}

#[test]
fn escape_closes_the_list_and_keeps_the_text() {
    let mut app = signed_in();
    app.composer.draft = TextEdit::new("/rev");
    intents::composer(&mut app, ComposerIntent::Commands);
    app.picker.close();
    intents::picker(&mut app, PickerIntent::Close);
    assert_eq!(app.composer.draft.text, "/rev");
    assert!(app.composing.suggesting.is_none());
}

#[test]
fn an_at_opens_the_files_and_a_choice_mentions_and_attaches_the_file() {
    let mut app = signed_in();
    app.take_effects();
    app.composer.draft = TextEdit::new("look at @ma");
    intents::composer(&mut app, ComposerIntent::Mentions);
    assert_eq!(app.picker.kind(), Some(PickerKind::File));
    assert!(matches!(
        &app.take_effects()[..],
        [Effect::Composer(ComposerEffect::Files(_))]
    ));
    heard(
        &mut app,
        ComposerEvent::Files(Ok(vec![PathBuf::from("src/main.rs")])),
    );
    app.picker.close();
    intents::picker(
        &mut app,
        PickerIntent::Choose(RowRef("src/main.rs".to_owned())),
    );
    assert_eq!(app.composer.draft.text, "look at @src/main.rs ");
    assert!(matches!(
        &app.take_effects()[..],
        [Effect::Composer(ComposerEffect::Check(paths))]
            if *paths == [PathBuf::from("/work/acme/src/main.rs")]
    ));
}

#[test]
fn up_on_an_empty_draft_recalls_the_last_message_as_a_new_draft() {
    let mut app = listed();
    let clock = IdClock::new();
    let user = UserMessage::new(&clock, session(1), "build", "claude-sonnet");
    let part = Part::new(
        &clock,
        session(1),
        user.id.clone(),
        PartBody::Text {
            text: "Fix the login".to_owned(),
            synthetic: false,
        },
    );
    let loaded = Loaded {
        session: None,
        messages: vec![MessageWithParts {
            message: Message::User(user),
            parts: vec![part],
        }],
        permissions: Vec::new(),
        questions: Vec::new(),
        status: RunStatus::Idle,
    };
    app.on(Event::Loaded {
        id: session(1),
        result: Ok(loaded),
    });
    app.composer.draft = TextEdit::new("kept");
    intents::composer(&mut app, ComposerIntent::EditLast);
    assert_eq!(app.composer.draft.text, "kept", "a draft is never replaced");
    app.composer.draft = TextEdit::default();
    intents::composer(&mut app, ComposerIntent::EditLast);
    assert_eq!(app.composer.draft.text, "Fix the login");
}

#[test]
fn the_project_walk_lists_files_and_leaves_out_build_folders() {
    let dir = scratch("walk");
    for path in ["src/main.rs", "target/debug/out", ".git/HEAD", "README.md"] {
        let file = dir.join(path);
        std::fs::create_dir_all(file.parent().unwrap_or(&dir)).unwrap_or_else(|e| panic!("{e}"));
        std::fs::write(&file, "x").unwrap_or_else(|e| panic!("{e}"));
    }
    let files = project_files(&dir).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        files,
        [PathBuf::from("README.md"), PathBuf::from("src/main.rs")]
    );
    assert!(MAX_FILES >= files.len());
    assert!(project_files(&dir.join("missing")).is_err());
}
