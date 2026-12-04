//! The update as the window draws it:
//!
//! the view model the title bar, the status flyout and Settings read, the bar
//! with the status control and its flyout, Settings' Updates access, and the
//! What's New dialog.

use systemprompt_harness::client::screen::frame::TitleBarModel;
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::{El, col, row};
use systemprompt_ui_views::frame::work::{ColumnDrag, Fit};
use systemprompt_ui_views::frame::{
    AppMenu, BarExtras, HeaderLayers, SizeClass, TitleBarStatus, UpdateBar, UpdateLine, UpdateView,
    WhatsNewHost, titlebar_updating, whats_new_dialog_in,
};
use systemprompt_ui_views::settings::UpdatesAccess;
use systemprompt_ui_views::update::{
    UpdateFlowIntent, keep_running_note, keep_running_settings_row, update_flow, update_pill,
};
use systemprompt_update::UpdatePhase;

use super::super::{LiveApp, intents};
use super::Disabled;

systemprompt_ui_views::components::opaque_debug!(BarParts<'_>);

/// The header row's inputs beside the update:
///
/// its model, the status, the session header, the app menu, the page's and the
/// working pane's layers, the columns' fit its zones line up with and the
/// divider the pointer holds, what the window's own buttons take at the
/// trailing edge, and whether motion is reduced.
pub struct BarParts<'a> {
    pub model: &'a TitleBarModel,
    pub status: &'a TitleBarStatus<'a>,
    pub header: Option<El>,
    pub menu: Option<&'a AppMenu<LiveApp>>,
    pub centre: Option<HeaderLayers>,
    pub pane: Option<HeaderLayers>,
    pub fit: Option<Fit>,
    pub drag: ColumnDrag,
    pub caption_trailing: f32,
    pub reduced_motion: bool,
}

#[must_use]
pub fn line(phase: &UpdatePhase, off: Option<Disabled>) -> UpdateLine {
    match phase {
        UpdatePhase::Unknown => UpdateLine::Idle,
        UpdatePhase::Disabled => {
            UpdateLine::Disabled(off.unwrap_or(Disabled::Unpackaged).reason().to_owned())
        },
        UpdatePhase::Checking => UpdateLine::Checking,
        UpdatePhase::UpToDate { .. } => UpdateLine::UpToDate,
        UpdatePhase::Available { version, .. } => UpdateLine::Available {
            version: version.clone(),
        },
        UpdatePhase::Downloading {
            version,
            received,
            total,
        } => UpdateLine::Downloading {
            version: version.clone(),
            received: *received,
            total: *total,
        },
        UpdatePhase::Ready { version } => UpdateLine::Ready {
            version: version.clone(),
        },
        UpdatePhase::Installing { version } => UpdateLine::Installing {
            version: version.clone(),
        },
        UpdatePhase::Failed { message } => UpdateLine::Failed(message.clone()),
    }
}

impl LiveApp {
    #[must_use]
    pub fn update_view(&self) -> UpdateView {
        let u = &self.update;
        UpdateView {
            current: u.policy.version.clone(),
            channel: u.policy.channel.to_owned(),
            line: line(&u.phase, u.policy.off),
            error: u.error.clone(),
            notes: u
                .manifest
                .as_ref()
                .is_some_and(|m| m.notes.is_some() || m.notes_url.is_some()),
            snoozed: u.snoozed,
        }
    }
}

const fn close(app: &mut LiveApp) {
    app.close_status_flyout();
}

// Why: the bar with the update beside the sync, the flyout opening into the
// window's layer.
pub fn titlebar(
    app: &LiveApp,
    t: &'static Tokens,
    parts: BarParts<'_>,
    size: SizeClass,
    layer: &mut Vec<El>,
) -> El {
    let view = app.update_view();
    // Why: while the update prompt shows its pill the bar keeps the sync
    // mark alone, so the update is said once, in the pill.
    let pill = update_pill(
        t,
        &app.update_pill_model(),
        LiveApp::update_flow_intent,
        size,
    );
    let pill_shown = pill.is_some();
    let header = match (parts.header, pill) {
        (Some(header), Some(pill)) => Some(
            row()
                .items_center()
                .gap(t.layout.space.sm)
                .child(header)
                .child(pill),
        ),
        (header, None) => header,
        (None, pill) => pill,
    };
    let bar = UpdateBar {
        view: &view,
        open: app.update.flyout,
        close,
        reduced_motion: parts.reduced_motion,
    };
    let extras = BarExtras {
        menu: parts.menu,
        update: (!pill_shown).then_some(&bar),
        centre: parts.centre,
        pane: parts.pane,
        fit: parts.fit,
        drag: parts.drag,
        caption_trailing: parts.caption_trailing,
        layer,
    };
    titlebar_updating(
        t,
        (parts.model, parts.status),
        header,
        extras,
        (size, intents::frame),
    )
}

#[must_use]
pub fn settings_access<'a>(
    app: &LiveApp,
    view: &'a UpdateView,
    t: &'static Tokens,
) -> UpdatesAccess<'a, LiveApp> {
    UpdatesAccess {
        view,
        auto_download: app.update.saved.auto_download,
        release_notes: app.update.saved.release_notes,
        frame: intents::frame,
        set_auto_download: LiveApp::set_auto_download,
        set_release_notes: LiveApp::set_release_notes,
        cohort: app.update_about_model().cohort,
        support: Some(|app: &mut LiveApp| app.update_flow_intent(UpdateFlowIntent::Support)),
        more: vec![settings_rows(app, t)],
    }
}

fn link_failed(_: &mut LiveApp, url: &str) {
    tracing::info!(url, "a link in the release notes could not be opened");
}

pub fn layer(app: &LiveApp, t: &'static Tokens, layer: &mut Vec<El>) {
    let host = WhatsNewHost {
        done: LiveApp::whats_new_done,
        mute: LiveApp::whats_new_mute,
        link_failed,
    };
    whats_new_dialog_in(t, app.update.whats_new.as_ref(), host, layer, app.locale);
    let size = SizeClass::from_width(app.window.frame.width);
    update_flow(
        t,
        &app.update_flow_model(),
        LiveApp::update_flow_intent,
        size,
        layer,
    );
    keep_running_note(
        t,
        &app.keep_running_model(),
        LiveApp::update_flow_intent,
        layer,
    );
}

// Why: Settings → Updates beside the switches `settings_access` hands over:
// the keep-running row. The version, channel and cohort are the section's
// own facts, so they are not drawn a second time here.
#[must_use]
pub fn settings_rows(app: &LiveApp, t: &'static Tokens) -> El {
    col()
        .w_full()
        .gap(t.layout.space.md)
        .child(keep_running_settings_row(
            t,
            SizeClass::from_width(app.window.frame.width),
            &app.keep_running_model(),
            LiveApp::update_flow_intent,
        ))
}
