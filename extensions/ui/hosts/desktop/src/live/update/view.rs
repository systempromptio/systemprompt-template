//! The update as the window draws it:
//!
//! the view model the title bar, the status flyout and Settings read, the bar
//! with the status control and its flyout, Settings' Updates access, and the
//! What's New dialog.

use systemprompt_harness::client::screen::frame::TitleBarModel;
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::El;
use systemprompt_ui_views::frame::work::{ColumnDrag, Fit};
use systemprompt_ui_views::frame::{
    AppMenu, BarExtras, HeaderLayers, SizeClass, TitleBarStatus, UpdateBar, UpdateLine, UpdateView,
    WhatsNewHost, titlebar_updating, whats_new_dialog,
};
use systemprompt_ui_views::settings::UpdatesAccess;
use systemprompt_update::UpdatePhase;

use super::super::{LiveApp, intents};
use super::Disabled;

/// The header row's inputs beside the update:
///
/// its model, the status, the session header, the app menu, the page's and the
/// working pane's layers, the columns' fit its zones line up with and the
/// divider the pointer holds, what the window's own buttons take at the
/// trailing edge, and whether motion is reduced.
#[expect(
    missing_debug_implementations,
    reason = "Rune elements and callbacks have no Debug"
)]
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
    let bar = UpdateBar {
        view: &view,
        open: app.update.flyout,
        close,
        reduced_motion: parts.reduced_motion,
    };
    let extras = BarExtras {
        menu: parts.menu,
        update: Some(&bar),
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
        parts.header,
        extras,
        (size, intents::frame),
    )
}

#[must_use]
pub fn settings_access<'a>(app: &LiveApp, view: &'a UpdateView) -> UpdatesAccess<'a, LiveApp> {
    UpdatesAccess {
        view,
        auto_download: app.update.saved.auto_download,
        release_notes: app.update.saved.release_notes,
        frame: intents::frame,
        set_auto_download: LiveApp::set_auto_download,
        set_release_notes: LiveApp::set_release_notes,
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
    whats_new_dialog(t, app.update.whats_new.as_ref(), host, layer);
}
