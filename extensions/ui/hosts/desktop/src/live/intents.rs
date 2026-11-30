//! The live app's side of every press: the frame's, the composer's, the
//! transcript's, the dock's and the picker's intents, each answered on the
//! state at once and carried to the services as an effect where the engine
//! must act.

use systemprompt_engine::run::{Delivery, Reply};
use systemprompt_engine::store::SessionId;
use systemprompt_harness::client::screen::governance::Fix;
use systemprompt_ui_views::composer::{
    ComposerHost, ComposerIntent, ComposerOffers, ComposerState, SendPhase,
};
use systemprompt_ui_views::docks::{DockHost, DockIntent, DockState};
use systemprompt_ui_views::frame::{FrameIntent, SizeClass};
use systemprompt_ui_views::pickers::{PickerHost, PickerIntent, PickerKind};
use systemprompt_ui_views::settings::SettingsSection;
use systemprompt_ui_views::signin::SignInStage;
use systemprompt_ui_views::transcript::{
    RowRef, TranscriptHost, TranscriptIntent, TranscriptState,
};

use super::approvals::ANSWER_LAPSED;
use super::destinations::notifications;
use super::settings::SETTINGS_ID;
use super::effect::Outgoing;
use super::{Effect, Gate, LiveApp, OpenSession, Page};

// Why: the composer's model chip, which opens the model picker and takes
// focus back when it closes.
pub const MODEL_CHIP: &str = "model-chip";
const RECENT_MODELS: usize = 5;

// Why: every press that reaches the host is in the log by its kind (never
// its contents, which may be what a person typed), so a press that changed
// nothing on screen can be told from one that never arrived (NF-36).
fn pressed<T>(surface: &'static str, intent: &T) {
    tracing::debug!(surface, intent = ?std::mem::discriminant(intent), "a press reaches the host");
}

impl LiveApp {
    pub(super) fn select(&mut self, id: SessionId) {
        self.open_tab(&id);
        self.page = Page::Session;
        if self.current() == Some(&id) {
            return;
        }
        self.stash_draft();
        let mut open = OpenSession::new(id.clone());
        open.reading = true;
        self.open = Some(open);
        self.reset_talk();
        self.take_draft();
        self.push(Effect::Load(id));
        // Why: on a phone-narrow window the open session replaces the list.
        if self.drawer.is_open() && SizeClass::from_width(self.window.frame.width).is_compact() {
            self.drawer.close();
        }
    }

    pub(super) fn reset_talk(&mut self) {
        self.transcript = TranscriptState::default();
        self.dock = DockState::default();
        self.docked.clear();
        self.answering.clear();
        let draft = std::mem::take(&mut self.composer.draft);
        self.composer = ComposerState {
            draft,
            ..ComposerState::default()
        };
    }

    // Why: the account line (the instance, the sync in words and its fix)
    // is the drawer's foot on a phone-narrow window and Home's elsewhere.
    fn show_account(&mut self) {
        if SizeClass::from_width(self.window.frame.width).is_compact() {
            self.set_sidebar(true);
        } else {
            self.page = Page::Home;
        }
    }

    // Why: the model sends go to, from the picker or Settings' default,
    // first among the recent ones.
    pub(super) fn choose_model(&mut self, id: String) {
        self.recent_models.retain(|r| r != &id);
        self.recent_models.insert(0, id.clone());
        self.recent_models.truncate(RECENT_MODELS);
        self.model = Some(id);
    }

    pub(super) fn set_sidebar(&mut self, open: bool) {
        self.window.sidebar.open = open;
        if open {
            self.drawer.open();
        } else {
            self.drawer.close();
        }
    }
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
        FrameIntent::FixSync(Fix::SyncNow | Fix::Wait) => app.push(Effect::SyncNow),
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
        FrameIntent::RetrySessions => app.list_sessions(),
        // Why: the window has no key review and says so (`key_review: false`),
        // so the views neither draw the control nor admit this intent.
        FrameIntent::FixSync(Fix::ReviewKey) => {
            tracing::info!("the sync asks for a key review, which this window does not offer");
        },
        // Why: the window keeps one project, so its switcher is the system's
        // folder dialog.
        FrameIntent::OpenProjectSwitcher => app.push(Effect::ChooseProject),
        // Why: none of these is drawn. The palette is left out of the title
        // bar with its chord; the inspector toggle is left out and has no
        // details to show; the other destinations listed are ones the
        // instance does not admit, which take no press, so their chords are
        // ignored as the views ask.
        FrameIntent::ToggleInspector
        | FrameIntent::OpenDestination(_)
        | FrameIntent::OpenPalette => {},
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
        // Why: none is drawn: attaching and editing the last message are
        // left out of the composer (C_HOST's offers), so no attachment is
        // ever held, and the empty session is given no suggestions.
        ComposerIntent::EditLast
        | ComposerIntent::Attach
        | ComposerIntent::RemoveAttachment(_)
        | ComposerIntent::UseSuggestion(_)
        | ComposerIntent::Dictate => {},
    }
}

pub fn transcript(app: &mut LiveApp, intent: TranscriptIntent) {
    pressed("transcript", &intent);
    app.transcript.apply(&intent);
    if intent == TranscriptIntent::RetryLoad
        && let Some(id) = app.current().cloned()
    {
        app.push(Effect::Load(id));
    }
}

pub fn dock(app: &mut LiveApp, intent: DockIntent) {
    pressed("dock", &intent);
    let changed = app.dock.apply(&intent);
    let (call, reply) = match intent {
        DockIntent::Answer(RowRef(call)) | DockIntent::Dismiss(RowRef(call)) => {
            if changed {
                app.send_answer(&call);
            }
            return;
        },
        DockIntent::Approve(RowRef(call)) => (call, Reply::Once),
        DockIntent::Deny(RowRef(call)) => (call, Reply::Reject { feedback: None }),
        DockIntent::ConfirmWiden(RowRef(call)) => (call, Reply::Always),
        _ => return,
    };
    let permission = app
        .open
        .as_ref()
        .and_then(|o| o.permission(&call))
        .map(|ask| ask.id.clone());
    let Some(permission) = permission else {
        app.dock.refuse(&call, ANSWER_LAPSED);
        return;
    };
    // Why: a second press while the first answer is in flight must not
    // send the engine a second reply.
    if !app.answering.insert(call.clone()) {
        return;
    }
    app.push(Effect::Reply {
        call,
        permission,
        reply,
    });
}

// Why: the dock draws the transcript's own approval card; its buttons send
// transcript intents, which become the dock's.
pub fn card(app: &mut LiveApp, intent: TranscriptIntent) {
    if let Some(intent) = DockIntent::from_card(intent) {
        dock(app, intent);
    }
}

pub fn picker(app: &mut LiveApp, intent: PickerIntent) {
    pressed("picker", &intent);
    match intent {
        PickerIntent::Choose(RowRef(id)) => app.choose_model(id),
        PickerIntent::Retry => app.push(Effect::LoadModels),
        PickerIntent::Open(PickerKind::Model) => app.picker.open(PickerKind::Model, MODEL_CHIP),
        PickerIntent::Open(_) | PickerIntent::Close => {},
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
    offers: ComposerOffers {
        attach: false,
        edit_last: false,
    },
};

pub const D_HOST: DockHost<LiveApp> = DockHost {
    state: |s| &mut s.dock,
    send: dock,
    card,
};

pub const P_HOST: PickerHost<LiveApp> = PickerHost {
    state: |s| &mut s.picker,
    send: picker,
};
