//! Links into the app (`headless::deeplink`) acted on in the live window.
//!
//! What the live app has is opened: a directory as the project, a new
//! session with an optional draft, a saved session, the sign-in at an
//! address, the model picker, a prompt, a conversation's thread in Messages,
//! and a revert, which opens the session and asks to confirm as Revert to here
//! does. A link to something this
//! window does not have (Settings, an extension's screen, the agent picker)
//! is logged and ignored, never half-opened (N13).

use std::path::PathBuf;

use systemprompt_engine::store::SessionId;
use systemprompt_harness::client::screen::sidebar::SessionList;
use systemprompt_ui_views::components::theme::rune::{TextEdit, Tx};
use systemprompt_ui_views::composer::ComposerIntent;
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::pickers::PickerKind;
use systemprompt_ui_views::signin::{SignInIntent, SignInStage};

use crate::headless::deeplink::{Link, MAX_PROMPT_CHARS, Picker, submits_prompts};

use super::intents::{self, MODEL_CHIP};
use super::{Gate, LiveApp, gate};

pub fn open_link(app: &mut LiveApp, link: Link, _tx: &mut Tx) {
    let channel = systemprompt_harness_brand::identity().channel();
    apply(app, link, submits_prompts(channel));
}

// Why: Acts on one parsed link. `submits` is whether a prompt link is sent as
// it arrives (the Dev channel) rather than left in the composer.
pub fn apply(app: &mut LiveApp, link: Link, submits: bool) {
    match link {
        Link::OpenProject { directory } => {
            open_project(app, directory);
        },
        Link::NewSession { directory, prompt } => {
            if let Some(directory) = directory
                && !open_project(app, directory)
            {
                return;
            }
            intents::frame(app, FrameIntent::NewSession);
            if let Some(prompt) = prompt {
                draft(app, &prompt);
            }
        },
        Link::OpenSession { session } => open_session(app, session),
        Link::SignIn { instance } => sign_in(app, &instance),
        Link::OpenPicker {
            picker: Picker::Model,
        } if !app.needs_sign_in() => app.picker.open(PickerKind::Model, MODEL_CHIP),
        Link::SubmitPrompt { text } => prompt(app, &text, submits),
        Link::ConfirmRevert { session, prompt } => app.revert_link(session, prompt),
        Link::OpenConversation { id } if !app.needs_sign_in() => {
            super::members::messages::open_conversation(app, id);
        },
        other => {
            tracing::info!(link = ?other, "a link to something this window does not have was ignored");
        },
    }
}

// Why: a directory that is not one on this machine opens nothing; the
// project changes only with a list to read for it.
pub(super) fn open_project(app: &mut LiveApp, directory: PathBuf) -> bool {
    if !directory.is_dir() {
        tracing::info!(directory = %directory.display(), "a link named a directory that does not exist");
        return false;
    }
    if app.project.as_ref() == Some(&directory) {
        return true;
    }
    app.project = Some(directory);
    app.restore = None;
    app.expanded.clear();
    app.sessions = SessionList::default();
    intents::frame(app, FrameIntent::NewSession);
    if app.live {
        app.list_sessions();
    }
    true
}

// Why: before sign-in there is nothing to read the session from, so it is
// opened once the list arrives, as a restored window's session is.
fn open_session(app: &mut LiveApp, session: SessionId) {
    if app.live {
        app.select(session);
    } else {
        app.restore = Some(session);
    }
}

fn draft(app: &mut LiveApp, text: &str) {
    let bounded: String = text.chars().take(MAX_PROMPT_CHARS).collect();
    app.composer.draft = TextEdit::new(bounded);
}

// Why: the link names the address to check; only that address is probed,
// and signing in still takes the person's own step in the browser.
fn sign_in(app: &mut LiveApp, instance: &str) {
    let Some(url) = gate::normalise(instance) else {
        tracing::info!("a sign-in link named no address");
        return;
    };
    app.address = TextEdit::new(url);
    if app.gate.is_none() {
        app.gate = Some(Gate::at(SignInStage::Instance {
            checking: false,
            problem: None,
        }));
    }
    gate::apply(app, SignInIntent::SubmitAddress);
}

// Why: a prompt from outside the app is sent only by a Dev build, signed
// in, with a model to send to, and never as a slash command; everywhere
// else it waits in the composer for the person to send.
fn prompt(app: &mut LiveApp, text: &str, submits: bool) {
    draft(app, text);
    let sends = submits
        && !app.needs_sign_in()
        && app.model_name().is_some()
        && !text.trim_start().starts_with('/');
    if sends {
        intents::composer(app, ComposerIntent::Send);
    }
}
