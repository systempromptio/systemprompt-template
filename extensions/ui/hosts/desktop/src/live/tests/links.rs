//! Links into the live window: each kind the window has is opened, a prompt
//! is sent only where the channel allows, and a link to something the
//! window does not have changes nothing.

use std::path::PathBuf;

use systemprompt_device::accounts::AccountsSnapshot;
use systemprompt_messaging_wire::ConversationId;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::signin::SignInStage;

use crate::headless::deeplink::{Link, Picker};

use super::super::launch::launch_request;
use super::super::links::apply;
use super::super::work::WorkEffect;
use super::super::{Effect, Event, LiveApp, intents};
use super::{app, failed, session, signed_in};

fn here() -> PathBuf {
    std::env::temp_dir()
}

#[test]
fn an_open_link_makes_the_directory_the_project_and_lists_it() {
    let mut app = signed_in();
    apply(&mut app, Link::OpenProject { directory: here() }, false);
    assert_eq!(app.project, Some(here()));
    assert!(
        matches!(&app.take_effects()[..], [Effect::FocusInput, Effect::ListSessions(dir)] if *dir == here())
    );
}

#[test]
fn a_link_to_a_missing_directory_opens_nothing() {
    let mut app = signed_in();
    let gone = here().join("no-such-project-for-the-link-test");
    apply(
        &mut app,
        Link::OpenProject {
            directory: gone.clone(),
        },
        false,
    );
    apply(
        &mut app,
        Link::NewSession {
            directory: Some(gone),
            prompt: Some("hi".to_owned()),
        },
        false,
    );
    assert_eq!(app.project, Some(PathBuf::from("/work/acme")));
    assert_eq!(app.composer.draft.text, "");
    assert_eq!(app.take_effects().len(), 0);
}

#[test]
fn a_new_session_link_leaves_the_open_one_with_its_prompt_as_the_draft() {
    let mut app = signed_in();
    intents::frame(&mut app, FrameIntent::SelectSession(session(4)));
    app.take_effects();
    apply(
        &mut app,
        Link::NewSession {
            directory: None,
            prompt: Some("Explain this".to_owned()),
        },
        false,
    );
    assert!(app.open.is_none());
    assert_eq!(app.composer.draft.text, "Explain this");
    assert!(matches!(&app.take_effects()[..], [Effect::FocusInput]));
}

#[test]
fn a_session_link_opens_it_or_waits_for_sign_in() {
    let mut app = signed_in();
    apply(
        &mut app,
        Link::OpenSession {
            session: session(5),
        },
        false,
    );
    assert_eq!(app.current(), Some(&session(5)));
    assert!(
        matches!(&app.take_effects()[..], [Effect::Load(id), Effect::Work(WorkEffect::LoadArtifacts(_))] if *id == session(5))
    );
    let mut gated = app_signed_out();
    apply(
        &mut gated,
        Link::OpenSession {
            session: session(6),
        },
        false,
    );
    assert_eq!(gated.restore, Some(session(6)));
    assert_eq!(gated.take_effects().len(), 0);
}

fn app_signed_out() -> LiveApp {
    let mut app = app(AccountsSnapshot::default());
    app.take_effects();
    app
}

#[test]
fn a_sign_in_link_checks_only_the_address_it_names() {
    let mut app = app_signed_out();
    apply(
        &mut app,
        Link::SignIn {
            instance: "acme.example".to_owned(),
        },
        false,
    );
    let checking = SignInStage::Instance {
        checking: true,
        problem: None,
    };
    assert_eq!(app.gate.as_ref().map(|g| g.stage.clone()), Some(checking));
    assert!(
        matches!(&app.take_effects()[..], [Effect::Probe(url)] if url == "https://acme.example")
    );
}

#[test]
fn a_prompt_link_is_sent_only_on_the_dev_channel() {
    let mut app = signed_in();
    app.model = Some("claude-sonnet".to_owned());
    apply(
        &mut app,
        Link::SubmitPrompt {
            text: "Fix the test".to_owned(),
        },
        false,
    );
    assert_eq!(app.composer.draft.text, "Fix the test");
    assert_eq!(app.take_effects().len(), 0);
    app.composer.draft = TextEdit::default();
    apply(
        &mut app,
        Link::SubmitPrompt {
            text: "/compact".to_owned(),
        },
        true,
    );
    assert_eq!(app.take_effects().len(), 0);
    apply(
        &mut app,
        Link::SubmitPrompt {
            text: "Fix the test".to_owned(),
        },
        true,
    );
    assert!(matches!(&app.take_effects()[..], [Effect::Start { .. }]));
}

#[test]
fn the_model_picker_link_opens_the_picker_once_signed_in() {
    let mut app = signed_in();
    apply(
        &mut app,
        Link::OpenPicker {
            picker: Picker::Model,
        },
        false,
    );
    assert!(app.picker.is_open());
    let mut gated = app_signed_out();
    apply(
        &mut gated,
        Link::OpenPicker {
            picker: Picker::Model,
        },
        false,
    );
    assert!(!gated.picker.is_open());
}

#[test]
fn a_link_to_what_the_window_lacks_changes_nothing() {
    let mut app = signed_in();
    for link in [
        Link::OpenSettings { page: None },
        Link::OpenPicker {
            picker: Picker::Agent,
        },
    ] {
        apply(&mut app, link, true);
    }
    assert!(app.open.is_none());
    assert!(!app.picker.is_open());
    assert_eq!(app.take_effects().len(), 0);
}
#[test]
fn a_conversation_link_opens_its_thread_once_signed_in() {
    let mut app = signed_in();
    let id = ConversationId::new("k1");
    apply(&mut app, Link::OpenConversation { id: id.clone() }, false);
    assert_eq!(app.members.messages.open.as_ref().map(|t| &t.id), Some(&id));
    let mut gated = app_signed_out();
    apply(&mut gated, Link::OpenConversation { id }, false);
    assert!(gated.members.messages.open.is_none());
}

#[test]
fn a_failed_session_list_names_its_cause_and_retries() {
    let mut app = signed_in();
    app.on(Event::Sessions(Err(failed("the store is locked"))));
    assert_eq!(app.list_failed.as_deref(), Some("the store is locked"));
    intents::frame(&mut app, FrameIntent::RetrySessions);
    assert!(app.list_failed.is_none());
    assert!(app.listing);
    assert!(matches!(&app.take_effects()[..], [Effect::ListSessions(_)]));
}

#[test]
fn a_launch_takes_its_directory_and_links_and_leaves_rune_its_flags() {
    let dir = std::env::temp_dir().display().to_string();
    let args = vec![
        "--size".to_owned(),
        dir.clone(),
        dir.clone(),
        "app://session?id=x".to_owned(),
        "--theme".to_owned(),
        "dark".to_owned(),
    ];
    let (request, rune) = launch_request("app", args);
    assert_eq!(request.directory, Some(PathBuf::from(&dir)));
    assert_eq!(request.links, vec!["app://session?id=x".to_owned()]);
    assert_eq!(
        rune,
        vec![
            "--size".to_owned(),
            dir,
            "--theme".to_owned(),
            "dark".to_owned()
        ]
    );
}
