//! The live app's side of every press: the frame's, the composer's, the
//! transcript's, the composer's place's and the picker's intents, each
//! answered on the state at once and carried to the services as an effect
//! where the engine must act.

use systemprompt_engine::run::Delivery;
use systemprompt_harness::client::screen::governance::Fix;
use systemprompt_ui_views::components::palette::open as open_palette;
use systemprompt_ui_views::composer::{ComposerHost, ComposerIntent, SendPhase};
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::docks::{DockHost, DockIntent, NoticeKind};
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::pickers::{PickerHost, PickerIntent, PickerKind};
use systemprompt_ui_views::settings::SettingsSection;
use systemprompt_ui_views::signin::SignInStage;
use systemprompt_ui_views::transcript::{RowRef, TranscriptHost, TranscriptIntent};

use super::attachments::ComposerEffect;
use super::destinations::{brain, drive, governance, notifications};
use super::settings::SETTINGS_ID;
use super::effect::Outgoing;
use super::{Effect, Gate, LiveApp, Page};

// Why: the composer's model chip, which opens the model picker and takes
// focus back when it closes.
pub const MODEL_CHIP: &str = "model-chip";

// Why: every press that reaches the host is in the log by its kind (never
// its contents, which may be what a person typed), so a press that changed
// nothing on screen can be told from one that never arrived (NF-36).
fn pressed<T>(surface: &'static str, intent: &T) {
    tracing::debug!(surface, intent = ?std::mem::discriminant(intent), "a press reaches the host");
}

pub fn frame(app: &mut LiveApp, intent: FrameIntent) {
    pressed("frame", &intent);
    match intent {
        FrameIntent::ToggleSidebar => app.set_sidebar(!app.sidebar_open()),
        FrameIntent::NewSession => {
            app.stash_draft();
            app.open = None;
            app.page = Page::Session;
            app.reset_talk();
            app.take_draft();
            app.push(Effect::FocusInput);
        },
        FrameIntent::SelectSession(id) | FrameIntent::SelectTab(id) => app.select(id),
        FrameIntent::CloseTab(id) => app.close_tab(&id),
        FrameIntent::CloseOtherTabs(id) => app.close_other_tabs(&id),
        FrameIntent::SessionAction(id, action) => app.session_action(id, action.into()),
        FrameIntent::ConfirmDelete => app.confirm_delete(),
        FrameIntent::CancelDelete => app.cancel_delete(),
        FrameIntent::OpenChange(path) => app.open_change(&path),
        FrameIntent::CloseChange => app.close_change(),
        FrameIntent::ExpandFold(fold) => app.expand_fold(fold),
        FrameIntent::ConfirmRevert => app.confirm_revert(),
        FrameIntent::CancelRevert => app.cancel_revert(),
        FrameIntent::Unrevert => app.unrevert(),
        FrameIntent::ConfirmRename => app.confirm_rename(),
        FrameIntent::CancelRename => app.cancel_rename(),
        FrameIntent::NextTab => app.step_tab(true),
        FrameIntent::PreviousTab => app.step_tab(false),
        FrameIntent::OpenHome => app.page = Page::Home,
        FrameIntent::ToggleExpanded(id) => {
            if !app.expanded.remove(&id) {
                app.expanded.insert(id);
            }
        },
        FrameIntent::ClearSearch => app.search.clear(),
        FrameIntent::FixSync(Fix::SignIn) => {
            app.gate = Some(Gate::at(SignInStage::Instance {
                checking: false,
                problem: None,
            }));
        },
        // Why: waiting out a rate limit or an outage is a retry the person
        // can ask for now.
        FrameIntent::FixSync(Fix::SyncNow | Fix::Wait) => app.retry_sync(),
        // Why: the status dot is all the bar shows of the sync; the account
        // line carries its words and its fix.
        // Why: "Details" asks for the failure in full, which the account
        // line gives.
        FrameIntent::ShowStatus | FrameIntent::FixSync(Fix::AskAdministrator) => {
            app.show_account();
        },
        // Why: the instance's own page is Settings' account section, with
        // Switch instance and Sign out (NF-27).
        FrameIntent::OpenInstance => app.open_settings(Some(SettingsSection::Account)),
        FrameIntent::OpenDestination(id) if id == SETTINGS_ID => app.open_settings(None),
        FrameIntent::OpenDestination(id) if id == notifications::ID => notifications::open(app),
        FrameIntent::OpenDestination(id) if id == brain::ID => brain::open(app),
        FrameIntent::OpenDestination(id) if id == governance::ID => governance::open(app),
        FrameIntent::OpenDestination(id) if id == drive::ID => drive::open(app),
        FrameIntent::RetrySessions => app.list_sessions(),
        FrameIntent::FixSync(Fix::ReviewKey) => app.review_key(),
        // Why: the folders opened lately, with Choose folder for another.
        FrameIntent::OpenProjectSwitcher => app.open_project_switcher(),
        FrameIntent::OpenPalette => open_palette(&mut app.palette),
        FrameIntent::SignOut => app.sign_out(),
        FrameIntent::ToggleInspector => app.toggle_inspector(),
        // Why: the other destinations listed are ones the instance does not
        // admit, which take no press, so their chords are ignored as the
        // views ask.
        FrameIntent::OpenDestination(_) => {},
    }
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
    // Why: a session opens in a folder the person chose, never in one the
    // app picked for them; the draft waits while they choose (NF-37).
    let Some(directory) = directory else {
        app.push(Effect::ChooseProject);
        return;
    };
    let outgoing = Outgoing {
        submission: app.composer.submission(Delivery::default()),
        model: app.model.clone(),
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
        ComposerIntent::PickModel => app.picker.open(PickerKind::Model, MODEL_CHIP),
        ComposerIntent::Attach => app.push(Effect::Composer(ComposerEffect::Choose)),
        ComposerIntent::PasteImage => app.push(Effect::Composer(ComposerEffect::Paste)),
        ComposerIntent::RemoveAttachment(RowRef(name)) => app.remove_attachment(&name),
        ComposerIntent::Commands => app.open_suggestions(PickerKind::Command),
        ComposerIntent::Mentions => app.open_suggestions(PickerKind::File),
        ComposerIntent::Command(RowRef(name)) => app.use_command(&name),
        ComposerIntent::Mention(RowRef(path)) => app.use_mention(&path),
        ComposerIntent::EditLast => app.edit_last(),
        // Why: the empty session is given no suggestions and the window has
        // no dictation, so neither is drawn.
        ComposerIntent::UseSuggestion(_) | ComposerIntent::Dictate => {},
    }
}

pub fn transcript(app: &mut LiveApp, intent: TranscriptIntent) {
    pressed("transcript", &intent);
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
}

pub fn dock(app: &mut LiveApp, intent: DockIntent) {
    pressed("dock", &intent);
    let changed = app.dock.apply(&intent);
    match intent {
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
        PickerIntent::Choose(RowRef(id)) => app.choose_model(id),
        PickerIntent::Retry if app.composing.suggesting.is_some() => app.reread_suggestions(),
        PickerIntent::Retry => app.push(Effect::LoadModels),
        PickerIntent::Open(PickerKind::Model) => app.picker.open(PickerKind::Model, MODEL_CHIP),
        PickerIntent::Open(PickerKind::Project) => app.open_project_switcher(),
        PickerIntent::Close => app.composing.suggesting = None,
        PickerIntent::Open(_) => {},
    }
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
