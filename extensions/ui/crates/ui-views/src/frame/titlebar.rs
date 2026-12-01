//! The one toolbar row across the top of the window, which is also the
//! window's caption: the host drops the system's title bar and passes this
//! row's height ([`title_bar_height`]) to Rune. At its leading edge the
//! sidebar's toggle; then the project switcher (its name only), the session
//! header filling the middle, the sync dot while the sidebar (which carries
//! it at its foot) is out of view, the palette opener, and at its trailing
//! edge the working pane's toggle. Every empty part of the row moves the
//! window; every control keeps clear of the window's own buttons at either
//! edge. Every control is an icon whose tooltip carries its name and keys.
//! At Wide, off a Mac, the menu bar's titles follow the sidebar's toggle
//! where the host draws them ([`titlebar_with`]).
//! At Compact the row is the drawer toggle, the session's title (or the
//! project's name on the home page), the sync dot and the pane toggle.

use systemprompt_screens::frame::TitleBarModel;
use systemprompt_screens::governance::{InstanceName, SyncLine};
use systemprompt_ui_components::motion::still;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, el, row};

use super::menubar_view::{WindowMenuBar, menu_bar};
use super::status::{retry, status_button};
use super::status_bar::{UpdateBar, slot};
use super::titlebar_controls::{palette, project};
use super::work::{WorkIntent, pane_toggle, sidebar_toggle};
use super::{Dispatch, FrameIntent, FrameOffers, SizeClass, hit_target, strings};

pub(super) use super::titlebar_controls::{control_size, sized};

/// What the toolbar and the sidebar's foot show beside their models. Every
/// optional control is an `Option`: `None` leaves it out (not drawn, no
/// space, no tab stop, no chord, no palette entry).
/// - `instance`: the active instance, for the instance control.
/// - `sync`: the sync line, for the status dot and its Retry.
/// - `status_open`: whether the host shows the full status (the popup the dot
///   opens), which marks the dot expanded.
/// - `switcher`: the project switcher; `Some(open)` while its picker is open,
///   which marks it expanded.
/// - `palette`: the palette opener; `Some(open)` while the palette shows.
/// - `pane`: the working pane's toggle; `Some(open)` where the host draws a
///   working pane, with whether it is open.
/// - `key_review`: whether the host can review a changed signing key; when
///   false a failure that needs one shows its line without the Review key
///   control.
/// - `window_controls`: the width the window's own buttons take at the leading
///   edge (`Cx::chrome_insets().leading`: the macOS traffic lights). The
///   trailing edge's (the Windows caption buttons) is the frame's
///   [`FrameParts::caption_trailing`](super::FrameParts::caption_trailing).
#[derive(Debug, Clone, Copy)]
pub struct TitleBarStatus<'a> {
    pub instance: Option<&'a InstanceName>,
    pub sync: Option<SyncLine>,
    pub status_open: bool,
    pub switcher: Option<bool>,
    pub palette: Option<bool>,
    pub window_controls: f32,
    pub pane: Option<bool>,
    pub key_review: bool,
}

impl TitleBarStatus<'_> {
    // Why: the frame's chords and the palette follow the same choices the
    // bar draws from.
    #[must_use]
    pub const fn offers(&self) -> FrameOffers {
        FrameOffers {
            project_switcher: self.switcher.is_some(),
            palette: self.palette.is_some(),
            instance: self.instance.is_some(),
            status: self.sync.is_some(),
            pane: self.pane.is_some(),
            key_review: self.key_review,
        }
    }
}

// Why: The caption row's height on a desktop window, in points: the density's
// bar (`SizeClass::bar_height`), the one metrics source. The host passes it
// to Rune (`platform::window(app, theme, Some(title_bar_height(tokens)))`)
// so the system's caption buttons are drawn at the same height over the row.
#[must_use]
pub fn title_bar_height(t: &Tokens) -> f32 {
    SizeClass::Regular.bar_height(t)
}

// Why: The toolbar row. `header` is the open session's
// [`session_header`](super::session_header), drawn in the row's middle;
// `None` on the home page and on every destination that is not a session.
// The side toggles raise their intents as `FrameIntent::Work` through
// `send`.
pub fn titlebar<S: 'static>(
    t: &Tokens,
    model: &TitleBarModel,
    status: &TitleBarStatus<'_>,
    header: Option<El>,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    titlebar_with(t, model, status, header, None, size, send)
}

/// What the bar adds beside its models: the menu bar's titles, the update
/// beside the sync, and the window's layer their menus and the status
/// flyout open into.
pub struct BarExtras<'a, 'l, S> {
    pub menus: Option<&'a WindowMenuBar<S>>,
    pub update: Option<&'a UpdateBar<'a, S>>,
    pub layer: &'l mut Vec<El>,
}

// Why: as [`titlebar`], with the menu bar: where it draws its titles they
// sit right after the sidebar's toggle and their menus open into `layer`.
pub fn titlebar_with<S: 'static>(
    t: &Tokens,
    model: &TitleBarModel,
    status: &TitleBarStatus<'_>,
    header: Option<El>,
    menus: Option<(&WindowMenuBar<S>, &mut Vec<El>)>,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let mut no_layer = Vec::new();
    let (menus, layer) = match menus {
        Some((menus, layer)) => (Some(menus), layer),
        None => (None, &mut no_layer),
    };
    let extras = BarExtras {
        menus,
        update: None,
        layer,
    };
    compose(t, model, status, header, extras, size, send)
}

pub(super) fn compose<S: 'static>(
    t: &Tokens,
    model: &TitleBarModel,
    status: &TitleBarStatus<'_>,
    header: Option<El>,
    extras: BarExtras<'_, '_, S>,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let s = &t.layout.space;
    let compact = size.is_compact();
    let work = move |state: &mut S, intent: WorkIntent| send(state, FrameIntent::Work(intent));
    // Why: the sync dot is the sidebar's foot's while the sidebar shows; the
    // bar carries it while the sidebar is closed or a drawer.
    let hidden = compact || !model.sidebar_open;
    // Why: a phone's bar with a session open holds the toggle, the title
    // and two trailing icons (the sync dot and the pane toggle), as a
    // native top bar does; the palette, which a phone reaches without a
    // keyboard through the drawer, leaves it so the title keeps its words.
    let paged = compact && header.is_some();
    // Why: the row is the window's caption: its empty parts move the window
    // and its controls keep their presses (Rune's `window_drag`).
    let mut bar = row()
        .key("titlebar")
        .role("banner")
        .label(strings::TITLE_BAR)
        .w_full()
        .gap(s.xs)
        .center_y()
        .window_drag();
    bar = if compact {
        bar.min_h(hit_target(t, size)).px(s.xs)
    } else {
        bar.h(title_bar_height(t)).pr(s.xs).child(
            el().key("window-controls")
                .role("group")
                .label(strings::WINDOW_CONTROLS)
                .w(status.window_controls)
                .a11y_hidden(),
        )
    };
    // Why: the sidebar's toggle leads the bar on every size, where it docks
    // the sidebar or, at Compact, opens the drawer.
    bar = bar.child(sidebar_toggle(t, model.sidebar_open, size, work));
    if let Some(menus) = extras.menus.filter(|m| m.titles && !compact) {
        bar = bar.child(menu_bar(t, menus, size, send, extras.layer));
    }
    // Why: a phone's row has room for one name: the session's when one is
    // open, else the project's.
    if let Some(open) = status.switcher
        && !paged
    {
        bar = bar.child(project(t, model, open, size, send));
    }
    bar = match header {
        Some(header) => bar.child(
            row()
                .key("header-slot")
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .child(header),
        ),
        None => bar.child(col().key("spacer").grow(1.0)),
    };
    if let Some(update) = extras.update.filter(|_| model.signed_in) {
        bar = bar.child(slot(t, status, update, hidden, size, send, extras.layer));
        if let Some(sync) = status.sync.filter(|_| hidden && !compact) {
            bar = bar.children(retry(t, sync, status.key_review, size, send));
        }
    } else if let Some(sync) = status.sync
        && model.signed_in
        && hidden
    {
        bar = bar.child(status_button(
            t,
            sync,
            status.status_open,
            false,
            size,
            send,
        ));
        if !compact {
            bar = bar.children(retry(t, sync, status.key_review, size, send));
        }
    }
    if let Some(open) = status.palette
        && !paged
    {
        bar = bar.child(palette(t, open, size, send));
    }
    // Why: the working pane's toggle ends the bar, over the pane's column.
    if let Some(open) = status.pane {
        bar = bar.child(pane_toggle(t, open, size, work));
    }
    bar
}

// Why: the bar spans the window and is its caption; the window's own buttons
// at the trailing edge (Windows) are drawn by Rune over a space the bar
// leaves for them, which moves the window like the bar's other empty parts.
pub(super) fn caption(t: &Tokens, titlebar: El, trailing: f32) -> El {
    let none = t.layout.space.none;
    let band = row().key("caption").w_full().window_drag().child(
        col()
            .key("caption-bar")
            .grow(1.0)
            .shrink()
            .min_w(none)
            .child(titlebar),
    );
    let band = if trailing > none {
        band.child(
            el().key("caption-controls")
                .w(trailing)
                .h_full()
                .a11y_hidden(),
        )
    } else {
        band
    };
    still(band)
}
