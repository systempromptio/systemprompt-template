//! The composer's place in the live window: the composer is not drawn while
//! an approval holds its place and comes back with its draft and files once
//! the request is decided; a send that failed holds its notice there, and
//! Edit draft gives the composer back with the text, while Retry sends the
//! draft again and the notice goes once the send is taken.

use systemprompt_engine::run::{CallId, EngineEvent, PermissionAsk, PermissionId};
use systemprompt_models::session::run::AttachmentInput;
use systemprompt_ui_tour::cell::BRAND_SCHEME;
use systemprompt_ui_tour::{Capture, Script};
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::composer::{ComposerIntent, INPUT_KEY, SendPhase};
use systemprompt_ui_views::docks::{
    Attempt, ComposerSlot, DOCK_FOCUS, DockIntent, DockNotice, NoticeKind, composer_slot,
};
use systemprompt_ui_views::transcript::RowRef;

use super::super::prefs::FIRST_SIZE;
use super::super::{Effect, Event, LiveApp, intents, view};
use super::sessions::row;
use super::{failed as cause, session, signed_in};

const DRAFT: &str = "Keep this";

fn writing() -> LiveApp {
    let mut app = signed_in();
    app.on(Event::Started(Ok(row(3, 30))));
    app.composer.draft = TextEdit::new(DRAFT);
    app.composer.attachments = vec![AttachmentInput::Path("/work/acme/notes.md".into())];
    app.take_effects();
    app
}

fn holding() -> LiveApp {
    let mut app = writing();
    let ask = PermissionAsk {
        id: PermissionId::parse(&format!("per_{:026x}", 3)).unwrap_or_else(|e| panic!("{e}")),
        session: session(3),
        call_id: CallId::try_new("call_3".to_owned()).unwrap_or_else(|e| panic!("{e}")),
        tool: "bash".to_owned(),
        permission: "bash".to_owned(),
        patterns: vec!["git push".to_owned()],
        always: Vec::new(),
        title: "Run git push".to_owned(),
        metadata: serde_json::Value::Null,
        input: serde_json::Value::Null,
        target: None,
    };
    app.on(Event::Engine(vec![EngineEvent::PermissionAsked(Box::new(
        ask,
    ))]));
    app.take_effects();
    app
}

fn decided() -> LiveApp {
    let mut app = holding();
    intents::dock(&mut app, DockIntent::Approve(RowRef("call_3".to_owned())));
    app.on(Event::Replied {
        call: "call_3".to_owned(),
        accepted: true,
    });
    app.take_effects();
    app
}

const HOLDING: Script<LiveApp> = Script {
    seed: holding,
    view: view::view,
    regular: FIRST_SIZE,
    steps: &[],
};

const DECIDED: Script<LiveApp> = Script {
    seed: decided,
    view: view::view,
    regular: FIRST_SIZE,
    steps: &[],
};

fn within(got: &Capture, part: &str) -> usize {
    got.geometry
        .iter()
        .filter(|g| g.chain.iter().any(|k| k == part))
        .count()
}

#[test]
fn the_composer_gives_way_to_a_held_approval_and_returns_with_its_draft() {
    let held = HOLDING.capture(BRAND_SCHEME[0]);
    assert!(
        within(&held, DOCK_FOCUS) > 0,
        "the approval is not drawn in the composer's place"
    );
    assert_eq!(
        within(&held, INPUT_KEY),
        0,
        "the composer is drawn beside the held approval"
    );
    let back = DECIDED.capture(BRAND_SCHEME[0]);
    assert!(
        within(&back, INPUT_KEY) > 0,
        "the composer does not come back after the decision"
    );
    assert_eq!(within(&back, DOCK_FOCUS), 0);
    let app = decided();
    assert_eq!(app.composer.draft.text, DRAFT);
    assert_eq!(app.composer.attachments.len(), 1);
}

fn failed() -> LiveApp {
    let mut app = writing();
    intents::composer(&mut app, ComposerIntent::Send);
    assert!(matches!(&app.take_effects()[..], [Effect::Send { .. }]));
    app.on(Event::Sent {
        id: session(3),
        result: Err(cause("the instance refused it")),
    });
    app
}

#[test]
fn a_failed_send_holds_its_notice_and_edit_draft_gives_the_composer_back() {
    let mut app = failed();
    assert!(matches!(
        app.dock.notice(NoticeKind::SendFailed),
        Some(DockNotice::SendFailed(f)) if f.cause.contains("refused")
    ));
    // Why: the notice is the one place the failure is said.
    assert_eq!(app.composer.phase, SendPhase::Idle);
    assert!(matches!(&app.take_effects()[..], [Effect::FocusDock]));
    intents::dock(&mut app, DockIntent::EditDraft);
    assert_eq!(composer_slot(&app.dock), ComposerSlot::Composer);
    assert_eq!(app.composer.draft.text, DRAFT);
    assert!(
        app.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::FocusInput))
    );
}

#[test]
fn retry_sends_the_draft_again_and_the_notice_goes_once_it_is_taken() {
    let mut app = failed();
    app.take_effects();
    intents::dock(&mut app, DockIntent::Retry(NoticeKind::SendFailed));
    assert!(matches!(&app.take_effects()[..], [Effect::Send { .. }]));
    let attempt = app
        .dock
        .notice(NoticeKind::SendFailed)
        .map(DockNotice::attempt);
    assert_eq!(attempt, Some(Attempt::Retrying));
    app.on(Event::Sent {
        id: session(3),
        result: Ok(()),
    });
    assert!(app.dock.notice(NoticeKind::SendFailed).is_none());
}

#[test]
fn discarding_the_draft_clears_it_with_the_failure() {
    let mut app = failed();
    intents::dock(&mut app, DockIntent::DiscardDraft);
    assert!(app.dock.notice(NoticeKind::SendFailed).is_none());
    assert!(app.composer.is_empty());
}
