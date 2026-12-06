//! The reading column of the shell: the open session's transcript over its
//! docked composer, or the empty session's centred composer under the
//! welcome.

use systemprompt_models::session::Session;
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::{El, col};
use systemprompt_ui_views::composer::{EmptyParts, Placement, composer_with, empty_session_with};
use systemprompt_ui_views::docks::slot_view;
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::pickers::PickerKind;
use systemprompt_ui_views::transcript::transcript;

use super::intents::{self, C_HOST, D_HOST, T_HOST};
use super::{LiveApp, shell_extras, work};

fn switch_project(s: &mut LiveApp) {
    intents::frame(
        s,
        systemprompt_ui_views::frame::FrameIntent::OpenProjectSwitcher,
    );
}

// Why: the open session's composer place, the subject chip over it while
// the conversation is bound; the slot under the chip is the dock's.
fn composer_place(app: &LiveApp, t: &'static Tokens, size: SizeClass, slot: El) -> El {
    match work::view::chip(t, app, size) {
        Some(chip) => col()
            .key("composer-place")
            .w_full()
            .gap(t.layout.space.xxs)
            .child(chip)
            .child(slot),
        None => slot,
    }
}

// Why: a child is a subagent's unless its metadata marks it a conversation
// (a scheduled task's run), which keeps the full composer (DynWork patch 7,
// `isSubagentSession`).
pub(super) fn is_subagent(session: &Session) -> bool {
    session.parent_id.is_some()
        && session
            .metadata
            .get("conversation")
            .and_then(serde_json::Value::as_bool)
            != Some(true)
}

pub(super) fn reading(
    app: &LiveApp,
    t: &'static Tokens,
    size: SizeClass,
    project: Option<&str>,
) -> (El, Option<El>) {
    let mut chips = app.composer.clone();
    chips.model = app.model_name().map(str::to_owned);
    chips.picking_model = app.picker.kind() == Some(PickerKind::Model);
    app.effort_chip(&mut chips);
    if let Some(open) = app.open.as_ref() {
        // Why: a subagent's session is read, not written to.
        if open.session.as_ref().is_some_and(is_subagent) {
            return (
                transcript(app.chat_tokens(t), &app.transcript, T_HOST, size),
                None,
            );
        }
        let docked = composer_with(
            app.chat_tokens(t),
            &chips,
            C_HOST,
            (size, Placement::Docked),
            &app.composer_extras(),
        );
        // Why: whatever blocks the conversation takes the composer's place.
        let slot = slot_view(t, &app.dock, size, D_HOST, docked);
        let place = composer_place(app, t, size, slot);
        return (
            transcript(app.chat_tokens(t), &app.transcript, T_HOST, size),
            Some(place),
        );
    }
    let extras = app.composer_extras();
    let centred = composer_with(
        app.chat_tokens(t),
        &chips,
        C_HOST,
        (size, Placement::Centred),
        &extras,
    );
    // Why: a subject bound from the pane before any session is open still
    // goes with the first send, so the empty page's composer names it too.
    let centred = composer_place(app, t, size, centred);
    // Why: the welcome greets the person over the empty session's composer.
    let welcome = shell_extras::welcome(
        t,
        &app.shell_extras,
        (app.locale, &app.accounts),
        (size, extras.reduced_motion),
    );
    let centred = match welcome {
        Some(hero) => col()
            .w_full()
            .gap(t.layout.space.lg)
            .child(hero)
            .child(centred),
        None => centred,
    };
    // Why: the empty page names where a send would go: the project.
    let parts = EmptyParts {
        project: project.map(str::to_owned),
        switch_project: Some(switch_project),
        ..EmptyParts::default()
    };
    (
        empty_session_with(t, &[], centred, (size, intents::composer), &parts),
        None,
    )
}
