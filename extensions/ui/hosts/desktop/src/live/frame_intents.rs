//! The live app's side of the frame's intents:
//!
//! the sides and the working pane, the open sessions, the destinations, back
//! and forward, and the app's own commands, each answered on the state at once
//! and carried out as an effect where the window or the services must act.

use systemprompt_harness::client::screen::governance::Fix;
use systemprompt_ui_views::components::palette::open as open_palette;
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::frame::work::{DestinationView, WorkIntent, WorkSubject};
use systemprompt_ui_views::settings::SettingsSection;
use systemprompt_ui_views::signin::SignInStage;

use super::intents::pressed;
use super::settings::SETTINGS_ID;
use super::{Effect, Gate, LiveApp, Page, work};

fn status_intent(app: &mut LiveApp, intent: &FrameIntent) {
    match intent {
        FrameIntent::FixSync(Fix::SignIn) => {
            app.gate = Some(Gate::at(SignInStage::Instance {
                checking: false,
                problem: None,
            }));
        },
        // Why: waiting out a rate limit or an outage is a retry the person
        // can ask for now.
        FrameIntent::FixSync(Fix::SyncNow | Fix::Wait) => app.retry_sync(),
        // Why: the status control opens the flyout with the sync and the
        // update; "Details" asks for the failure in full, which the account
        // line gives.
        FrameIntent::ShowStatus => app.toggle_status_flyout(),
        FrameIntent::FixSync(Fix::AskAdministrator) => app.show_account(),
        FrameIntent::FixSync(Fix::ReviewKey) => app.review_key(),
        // Why: the instance's own page is Settings' account section, with
        // Switch instance and Sign out (NF-27).
        FrameIntent::OpenInstance => app.open_settings(Some(SettingsSection::Account)),
        _ => {},
    }
}

fn window_command(app: &mut LiveApp, intent: &FrameIntent) {
    match intent {
        FrameIntent::SignOut => app.sign_out(),
        FrameIntent::GoBack => app.go_back(),
        FrameIntent::GoForward => app.go_forward(),
        FrameIntent::PrevSession => app.step_session(false, false),
        FrameIntent::NextSession => app.step_session(true, false),
        FrameIntent::PrevUnseen => app.step_session(false, true),
        FrameIntent::NextUnseen => app.step_session(true, true),
        FrameIntent::SearchSessions => app.search_sessions(),
        FrameIntent::ReopenClosedSession => app.reopen_closed(),
        FrameIntent::ToggleFullscreen => app.toggle_full_screen(),
        FrameIntent::About => app.about(),
        FrameIntent::ExportLogs => app.reveal_log_folder(),
        FrameIntent::Quit => {
            super::platform_requests::quitting(app);
            app.push(Effect::Quit);
        },
        FrameIntent::ZoomIn => app.zoom_in(),
        FrameIntent::ZoomOut => app.zoom_out(),
        FrameIntent::ZoomReset => app.zoom_reset(),
        FrameIntent::CheckForUpdates
        | FrameIntent::UpdateDownload
        | FrameIntent::UpdateCancel
        | FrameIntent::UpdateRestart
        | FrameIntent::UpdateLater
        | FrameIntent::ShowReleaseNotes => app.update_intent(intent),
        FrameIntent::SelectLayer(key) => super::layers::select(app, key),
        _ => {},
    }
}

pub fn frame(app: &mut LiveApp, intent: FrameIntent) {
    pressed("frame", &intent);
    match intent {
        FrameIntent::Work(intent) => work::work(app, intent),
        FrameIntent::NewSession => {
            app.stash_draft();
            app.open = None;
            app.page = Page::Session;
            app.reset_talk();
            app.take_draft();
            app.push(Effect::FocusInput);
        },
        FrameIntent::SelectSession(id) => app.select(id),
        FrameIntent::CloseSession(id) => app.close_session(&id),
        FrameIntent::CloseOtherSessions(id) => app.close_other_sessions(&id),
        FrameIntent::SessionAction(id, action) => app.session_action(id, action.into()),
        FrameIntent::ConfirmDelete => app.confirm_delete(),
        FrameIntent::CancelDelete => app.cancel_delete(),
        // Why: a diff opens in the working pane, never in the centre, and
        // its Back goes back through the pane.
        FrameIntent::OpenChange(path) => {
            if let Some(session) = app.current().cloned() {
                work::work(app, WorkIntent::Open(WorkSubject::Change { session, path }));
            }
        },
        FrameIntent::CloseChange => {
            app.close_change();
            work::leave_detail(app, |s| matches!(s, WorkSubject::Change { .. }));
        },
        FrameIntent::ExpandFold(fold) => app.expand_fold(fold),
        FrameIntent::ConfirmRevert => app.confirm_revert(),
        FrameIntent::CancelRevert => app.cancel_revert(),
        FrameIntent::Unrevert => app.unrevert(),
        FrameIntent::ConfirmRename => app.confirm_rename(),
        FrameIntent::CancelRename => app.cancel_rename(),
        FrameIntent::NextOpenSession => app.step_open(true),
        FrameIntent::PrevOpenSession => app.step_open(false),
        FrameIntent::OpenHome => app.page = Page::Home,
        FrameIntent::ToggleExpanded(id) => {
            if !app.expanded.remove(&id) {
                app.expanded.insert(id);
            }
        },
        FrameIntent::ClearSearch => app.search.clear(),
        FrameIntent::FixSync(_) | FrameIntent::ShowStatus | FrameIntent::OpenInstance => {
            status_intent(app, &intent);
        },
        FrameIntent::OpenDestination(id) if id == SETTINGS_ID => app.open_settings(None),
        FrameIntent::OpenDestination(id) if id == super::accounts::ID => super::accounts::open(app),
        FrameIntent::OpenDestination(id) if id == super::scheduled::ID => {
            super::scheduled::open(app);
        },
        // Why: Members is no destination of its own; an old link or route to
        // it opens Messages, where people are reached.
        FrameIntent::OpenDestination(id) if id == super::members::MEMBERS_ID => {
            work::open_destination(app, DestinationView::Messages);
        },
        FrameIntent::OpenDestination(id) => {
            if let Some(view) = work::view_of(&id) {
                work::open_destination(app, view);
            }
        },
        FrameIntent::RetrySessions => app.list_sessions(),
        // Why: the folders opened lately, with Choose folder for another.
        FrameIntent::OpenProjectSwitcher => app.open_project_switcher(),
        FrameIntent::OpenPalette => open_palette(&mut app.palette),
        intent => window_command(app, &intent),
    }
    // Why: the route an intent reached is recorded at once, so back and
    // forward hold it before the next frame.
    app.follow_route();
}
