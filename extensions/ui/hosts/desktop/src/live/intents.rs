//! The live app's side of every press:
//!
//! the frame's, the composer's, the transcript's, the composer's place's and
//! the picker's intents, each answered on the state at once and carried to the
//! services as an effect where the engine must act.

use systemprompt_harness::client::screen::governance::Fix;
use systemprompt_models::session::Message;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::composer::{ComposerHost, ComposerIntent, SendPhase};
use systemprompt_ui_views::docks::{DockHost, DockIntent, NoticeKind};
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::pickers::{PickerHost, PickerIntent, PickerKind};
use systemprompt_ui_views::transcript::{RowRef, TranscriptHost, TranscriptIntent};

use super::attachments::ComposerEffect;
use super::effect::Outgoing;
use super::{Effect, LiveApp};

pub use super::frame_intents::frame;

// Why: the composer's model chip, which opens the model picker and takes
// focus back when it closes.
pub const MODEL_CHIP: &str = "model-chip";

// Why: every press that reaches the host is in the log by its kind (never
// its contents, which may be what a person typed), so a press that changed
// nothing on screen can be told from one that never arrived (NF-36).
pub(super) fn pressed<T>(surface: &'static str, intent: &T) {
    tracing::debug!(surface, intent = ?std::mem::discriminant(intent), "a press reaches the host");
}

fn send(app: &mut LiveApp) {
    if !app.composer.can_send() {
        return;
    }
    let directory = app
        .open
        .as_ref()
        .and_then(|o| o.session.as_ref())
        .map(|s| s.directory.clone())
        .or_else(|| app.project.clone());
    // Why: launch adopts the default work folder when no project was
    // chosen, so a window reaches here with none only when that folder could
    // not be made; then, and only then, the person picks one while the draft
    // waits.
    let Some(directory) = directory else {
        app.push(Effect::ChooseProject);
        return;
    };
    let outgoing = Outgoing {
        submission: app.composer.submission(app.delivery()),
        model: app.model.clone(),
        effort: app.sent_effort(),
    };
    app.composer.phase = SendPhase::Sending;
    let effect = match app.open.as_ref() {
        Some(open) => Effect::Send {
            id: open.id.clone(),
            directory,
            outgoing,
        },
        None => Effect::Start {
            directory,
            outgoing,
        },
    };
    app.push(effect);
}

pub fn composer(app: &mut LiveApp, intent: ComposerIntent) {
    pressed("composer", &intent);
    match intent {
        ComposerIntent::Send => {
            send(app);
            app.follow_busy();
        },
        ComposerIntent::Stop => {
            if let Some(open) = app.open.as_ref().filter(|o| o.is_busy()) {
                let id = open.id.clone();
                app.push(Effect::Abort(id));
            }
            app.composer.phase = SendPhase::Idle;
        },
        ComposerIntent::PickModel if !app.model_locked() => {
            app.picker.open(PickerKind::Model, MODEL_CHIP);
        },
        ComposerIntent::Attach => app.push(Effect::Composer(ComposerEffect::Choose)),
        ComposerIntent::PasteImage => app.push(Effect::Composer(ComposerEffect::Paste)),
        ComposerIntent::RemoveAttachment(RowRef(name)) => app.remove_attachment(&name),
        ComposerIntent::Commands => app.open_suggestions(PickerKind::Command),
        ComposerIntent::Mentions => app.open_suggestions(PickerKind::File),
        ComposerIntent::Command(RowRef(name)) => app.use_command(&name),
        ComposerIntent::Mention(RowRef(path)) => app.use_mention(&path),
        ComposerIntent::EditLast => app.edit_last(),
        ComposerIntent::PickEffort => app.toggle_efforts(),
        ComposerIntent::Effort(RowRef(level)) => app.choose_effort(&level),
        // Why: the empty session is given no suggestions and the window has
        // no dictation, so neither is drawn; a cloud chat's model is locked.
        ComposerIntent::PickModel | ComposerIntent::UseSuggestion(_) | ComposerIntent::Dictate => {
        },
    }
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "the views' Dispatch fn pointer hands the intent over by value"
)]
pub fn transcript(app: &mut LiveApp, intent: TranscriptIntent) {
    pressed("transcript", &intent);
    if let TranscriptIntent::Artifact(inline) = &intent {
        super::artifact::dispatch_artifact(app, inline.clone());
        return;
    }
    let changed = app.transcript.apply(&intent);
    if let TranscriptIntent::CopyMessage(RowRef(message)) = &intent
        && changed
    {
        match super::clipboard::message_text(app, message) {
            Some(text) => {
                app.push(Effect::Copy(text));
                app.push(Effect::ForgetCopied(message.clone()));
            },
            None => app.transcript.copied = None,
        }
    }
    if let TranscriptIntent::RevertTo(RowRef(message)) = &intent {
        app.ask_revert(message);
    }
    // Why: the waiting line on a held call brings its request forward in
    // the composer's place and focuses it.
    if let TranscriptIntent::FocusHeld(row) = &intent {
        dock(app, DockIntent::BringForward(row.clone()));
        dock(app, DockIntent::FocusDock);
    }
    if intent == TranscriptIntent::RetryLoad
        && let Some(id) = app.current().cloned()
    {
        app.push(Effect::Load(id));
    }
    if let TranscriptIntent::OpenReference(reference) = &intent {
        super::members::messages::open_reference(app, reference);
    }
    if let TranscriptIntent::Retry(RowRef(reply)) = &intent {
        retry_reply(app, reply);
    }
    // Why: the live window loads a session whole (its rows carry no earlier
    // count), so Load earlier is never drawn and has nothing to read.
    if intent == TranscriptIntent::LoadEarlier {
        tracing::debug!("load earlier pressed on a session loaded whole");
    }
}

// Why: Retry on a failed reply sends the prompt it answered once more,
// through the composer's own send. A draft the person is writing is theirs:
// the retry waits until the composer is empty rather than replace it.
fn retry_reply(app: &mut LiveApp, reply: &str) {
    let Some(prompt) = prompt_of(app, reply) else {
        tracing::debug!("a retried reply has no prompt in the open session");
        return;
    };
    let Some(text) = super::clipboard::message_text(app, &prompt) else {
        return;
    };
    if !app.composer.is_empty() {
        tracing::debug!("a retry waits for the composer's own draft");
        return;
    }
    app.composer.draft = TextEdit::new(text);
    retry_send(app);
}

fn prompt_of(app: &LiveApp, reply: &str) -> Option<String> {
    app.open
        .as_ref()?
        .visible()
        .iter()
        .find_map(|m| match &m.message {
            Message::Assistant(a) if a.id.as_str() == reply => {
                Some(a.parent_id.as_str().to_owned())
            },
            _ => None,
        })
}

pub fn dock(app: &mut LiveApp, intent: DockIntent) {
    pressed("dock", &intent);
    if super::artifact::kept::dock(app, &intent) {
        return;
    }
    let changed = app.dock.apply(&intent);
    match intent {
        DockIntent::OpenReason(RowRef(call)) if changed => {
            app.push(Effect::FocusReason(format!("dock-reason-{call}-input")));
        },
        DockIntent::Answer(RowRef(call)) | DockIntent::Dismiss(RowRef(call)) if changed => {
            app.send_answer(&call);
        },
        DockIntent::Approve(RowRef(call))
        | DockIntent::Deny {
            row: RowRef(call), ..
        }
        | DockIntent::ConfirmWiden(RowRef(call))
            if changed =>
        {
            app.send_reply(call);
        },
        DockIntent::Restore(_) if changed => app.unrevert(),
        DockIntent::Retry(NoticeKind::SendFailed) if changed => retry_send(app),
        DockIntent::Retry(NoticeKind::Offline) if changed => app.retry_sync(),
        DockIntent::SignIn => frame(app, FrameIntent::FixSync(Fix::SignIn)),
        DockIntent::DiscardDraft => {
            app.composer.draft = TextEdit::default();
            app.composer.attachments.clear();
            app.composer.details.clear();
            app.composer.refused.clear();
            app.composer.phase = SendPhase::Idle;
        },
        DockIntent::FocusDock => app.push(Effect::FocusDock),
        _ => {},
    }
    app.sync_dock();
}

// Why: the failed send's draft is still the composer's; the retry is the
// composer's own send, and one that cannot go settles the notice's retry.
fn retry_send(app: &mut LiveApp) {
    if app.composer.can_send() {
        send(app);
        app.follow_busy();
    } else {
        app.dock.refuse(NoticeKind::SendFailed.id(), String::new());
    }
}

pub fn picker(app: &mut LiveApp, intent: PickerIntent) {
    pressed("picker", &intent);
    match intent {
        // Why: the picker has closed by the time its choice arrives; a
        // project's id is a folder the switcher listed.
        PickerIntent::Choose(RowRef(id)) if app.suggests(&id) => app.chose_suggestion(&id),
        PickerIntent::Choose(RowRef(id)) if app.lists_project(&id) => app.choose_project(&id),
        PickerIntent::Choose(RowRef(id)) if app.lists_session(&id) => app.choose_session(&id),
        PickerIntent::Choose(RowRef(id)) => app.choose_model(id),
        PickerIntent::Retry if app.composing.suggesting.is_some() => app.reread_suggestions(),
        PickerIntent::Retry => app.push(Effect::LoadModels),
        PickerIntent::Open(PickerKind::Model) => app.picker.open(PickerKind::Model, MODEL_CHIP),
        PickerIntent::Open(PickerKind::Project) => app.open_project_switcher(),
        PickerIntent::Open(PickerKind::Session) => app.search_sessions(),
        PickerIntent::Close => app.composing.suggesting = None,
        PickerIntent::Open(_) => {},
    }
    app.settle_effort();
}

pub const T_HOST: TranscriptHost<LiveApp> = TranscriptHost {
    read: |s| &s.transcript,
    write: |s| &mut s.transcript,
    send: transcript,
};

pub const C_HOST: ComposerHost<LiveApp> = ComposerHost {
    state: |s| &mut s.composer,
    send: composer,
    offers: super::offers::OFFERS,
};

pub const D_HOST: DockHost<LiveApp> = DockHost {
    state: |s| &mut s.dock,
    send: dock,
};

pub const P_HOST: PickerHost<LiveApp> = PickerHost {
    state: |s| &mut s.picker,
    send: picker,
};
