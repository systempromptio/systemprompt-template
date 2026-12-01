//! The live app's side of the frame's intents: the tabs, the sessions, the
//! destinations, back and forward, and the app's own commands, each
//! answered on the state at once and carried out as an effect where the
//! window or the services must act.

use systemprompt_harness::client::screen::governance::Fix;
use systemprompt_ui_views::components::palette::open as open_palette;
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::settings::SettingsSection;
use systemprompt_ui_views::signin::SignInStage;

use super::destinations::{brain, drive, governance, notifications};
use super::intents::pressed;
use super::settings::SETTINGS_ID;
use super::{Effect, Gate, LiveApp, Page};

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
        FrameIntent::GoBack => app.go_back(),
        FrameIntent::GoForward => app.go_forward(),
        FrameIntent::PrevSession => app.step_session(false, false),
        FrameIntent::NextSession => app.step_session(true, false),
        FrameIntent::PrevUnseen => app.step_session(false, true),
        FrameIntent::NextUnseen => app.step_session(true, true),
        FrameIntent::SearchSessions => app.search_sessions(),
        FrameIntent::ReopenClosedTab => app.reopen_closed_tab(),
        FrameIntent::ToggleFullscreen => app.toggle_full_screen(),
        FrameIntent::About => app.about(),
        FrameIntent::ExportLogs => app.reveal_log_folder(),
        FrameIntent::Quit => app.push(Effect::Quit),
        FrameIntent::SetTabLayout(layout) => app.set_tab_layout(layout),
        FrameIntent::ZoomIn => app.zoom_in(),
        FrameIntent::ZoomOut => app.zoom_out(),
        FrameIntent::ZoomReset => app.zoom_reset(),
    }
    // Why: the route an intent reached is recorded at once, so back and
    // forward hold it before the next frame.
    app.follow_route();
}
