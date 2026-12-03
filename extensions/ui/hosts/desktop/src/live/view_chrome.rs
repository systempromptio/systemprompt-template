//! What the live view hands the frame beside its parts: the title bar's
//! status and the overlay layers (the palette, dialogs, the update, the
//! session's expiry and the toasts).

use systemprompt_harness::client::screen::governance::{InstanceModel, SyncLine};
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::El;
use systemprompt_ui_views::frame::{Destination, FrameOffers, SizeClass, TitleBarStatus};
use systemprompt_ui_views::pickers::PickerKind;

use super::{LiveApp, palette};

// Why: only what this window wires is offered: the instance and its sync
// line with its fix, the project switcher over the recent folders, the
// command palette and the working pane's toggle; elsewhere it is left out,
// with its chord and palette entry (N13).
pub(super) fn title_status<'a>(
    app: &LiveApp,
    active: Option<&'a InstanceModel>,
    window_controls: f32,
) -> TitleBarStatus<'a> {
    TitleBarStatus {
        locale: app.locale,
        instance: active.map(|row| &row.name),
        sync: Some(active.map_or(SyncLine::SignedOut, |row| row.sync)),
        status_open: false,
        switcher: Some(app.picker.kind() == Some(PickerKind::Project)),
        palette: Some(app.palette.is_open()),
        window_controls,
        pane: Some(app.work.side.open),
        key_review: app.key_awaits_review(),
    }
}

pub(super) fn overlays(
    app: &LiveApp,
    t: &'static Tokens,
    (offers, size): (FrameOffers, SizeClass),
    listed: &[Destination],
) -> Vec<El> {
    let mut layer = Vec::new();
    let mut entries = palette::entries(app, offers, listed);
    entries.extend(super::shell_extras::palette_entries(app));
    entries.extend(super::remote::palette_entries(app));
    entries.extend(super::members::palette::palette_entries(app));
    palette::layer(app, t, &entries, &mut layer);
    super::session_menu::delete_confirmation(app, t, &mut layer);
    super::edits::view::dialogs(app, t, &mut layer);
    super::update::view::layer(app, t, &mut layer);
    super::accounts::expiry_layer(app, t, size, &mut layer);
    layer.extend(super::toasts::region(app, t));
    layer
}
