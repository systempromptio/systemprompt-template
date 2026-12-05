//! The one header row across the top of the window, which is also the
//! window's caption: the host drops the system's title bar and passes this
//! row's height ([`title_bar_height`]) to Rune. It is unfilled, so it shows
//! the window's material, and it spans the window in three zones lined up
//! with the three columns (`titlebar_zones`): lead over the sidebar (its
//! toggle, the brand mark and the one app menu, from which File, View, Go,
//! Window and Help cascade; a Mac keeps its own menu bar), centre over the
//! conversation (the project switcher, then the page's layer, the session
//! header or nothing) and trail over the working pane (the pane's layer
//! tabs with Back, Forward and Close, the palette opener, the status and
//! update control, which shows whether the sidebar is open or not, and the
//! pane's toggle), then the window's own buttons' space. Every empty part of
//! the row moves the window. Every control is an icon or a tab whose
//! tooltip or label carries its name.
//! At Compact the row is the drawer toggle, the session's title (or the
//! project's name on the home page), the sync dot and the pane toggle.

use crate::frame::strings::FrameWords;
use systemprompt_screens::governance::{InstanceName, SyncLine};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::motion::still;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, el, row};
use systemprompt_ui_screens::frame::TitleBarModel;

use super::app_menu::AppMenu;
use super::layers::HeaderLayers;
use super::status_bar::UpdateBar;
use super::titlebar_controls::{palette, project};
use super::titlebar_zones::{centre, lead, live, status_controls, trail, widths};
use super::work::{ColumnDrag, Fit, WorkIntent, pane_toggle_in, sidebar_toggle_in};
use super::{Dispatch, FrameIntent, FrameOffers, SizeClass, hit_target};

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
/// - `locale`: the language the bar and the sidebar's foot speak.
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
    pub locale: Locale,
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
pub const fn title_bar_height(t: &Tokens) -> f32 {
    SizeClass::Regular.bar_height(t)
}

// Why: The header row. `header` is the open session's
// [`session_header`](super::session_header), drawn in the centre zone;
// `None` on the home page and on every destination that is not a session.
// The side toggles raise their intents as `FrameIntent::Work` through
// `send`.
pub fn titlebar<S: 'static>(
    t: &Tokens,
    bar: (&TitleBarModel, &TitleBarStatus<'_>),
    header: Option<El>,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    titlebar_with(t, bar, header, None, (size, send))
}

systemprompt_ui_components::opaque_debug!(BarExtras<'_, '_, S>; S);

/// What the bar adds beside its models:
///
/// the app menu in the lead zone, the update beside the sync, the page's layer
/// for the centre zone and the working pane's for the trail, the columns'
/// [`Fit`] the zones line up with (`None` lets each zone take its controls'
/// width) with the divider the pointer holds (`drag`), what the window's own
/// buttons take at the trailing edge (`caption_trailing`, which the row leaves
/// clear), and the window's layer the menus and the status flyout open into.
pub struct BarExtras<'a, 'l, S> {
    pub menu: Option<&'a AppMenu<S>>,
    pub update: Option<&'a UpdateBar<'a, S>>,
    pub centre: Option<HeaderLayers>,
    pub pane: Option<HeaderLayers>,
    pub fit: Option<Fit>,
    pub drag: ColumnDrag,
    pub caption_trailing: f32,
    pub layer: &'l mut Vec<El>,
}

// Why: as [`titlebar`], with the app menu in the lead zone, its menus
// opening into `layer`.
pub fn titlebar_with<S: 'static>(
    t: &Tokens,
    bar: (&TitleBarModel, &TitleBarStatus<'_>),
    header: Option<El>,
    menu: Option<(&AppMenu<S>, &mut Vec<El>)>,
    at: (SizeClass, Dispatch<S>),
) -> El {
    let mut no_layer = Vec::new();
    let (menu, layer) = match menu {
        Some((menu, layer)) => (Some(menu), layer),
        None => (None, &mut no_layer),
    };
    let extras = BarExtras {
        menu,
        update: None,
        centre: None,
        pane: None,
        fit: None,
        drag: ColumnDrag::default(),
        caption_trailing: 0.0,
        layer,
    };
    compose(t, bar, header, extras, at)
}

pub(super) fn compose<S: 'static>(
    t: &Tokens,
    (model, status): (&TitleBarModel, &TitleBarStatus<'_>),
    header: Option<El>,
    extras: BarExtras<'_, '_, S>,
    (size, send): (SizeClass, Dispatch<S>),
) -> El {
    // Why: the row is the window's caption: its empty parts move the window
    // and its controls keep their presses (Rune's `window_drag`).
    let locale = status.locale;
    let bar = row()
        .key("titlebar")
        .role("banner")
        .label(FrameWords::TitleBar.text(locale))
        .w_full()
        .center_y()
        .window_drag();
    if size.is_compact() {
        return compact(t, (model, status), (header, extras), bar, send);
    }
    let BarExtras {
        menu,
        update,
        centre: page,
        pane,
        fit,
        drag,
        caption_trailing,
        layer,
    } = extras;
    let w = widths(fit.map(|fit| live(fit, &drag)), caption_trailing);
    let both = (model, status);
    bar.h(title_bar_height(t))
        .pr(t.layout.space.xs)
        .child(lead(t, both, (menu, w.lead), (size, send), layer))
        .child(centre(t, both, (page, header), w.centre, (size, send)))
        .child(trail(t, both, (pane, update, w), (size, send), layer))
}

// Why: a phone's bar keeps its one simple row: the drawer toggle, one name,
// the status and the pane toggle; the palette, which a phone reaches
// without a keyboard through the drawer, leaves it while a session is open
// so the title keeps its words.
fn compact<S: 'static>(
    t: &Tokens,
    (model, status): (&TitleBarModel, &TitleBarStatus<'_>),
    (header, extras): (Option<El>, BarExtras<'_, '_, S>),
    bar: El,
    send: Dispatch<S>,
) -> El {
    let s = &t.layout.space;
    let size = SizeClass::Compact;
    let locale = status.locale;
    let work = move |state: &mut S, intent: WorkIntent| send(state, FrameIntent::Work(intent));
    let paged = header.is_some();
    let mut bar = bar
        .gap(s.xs)
        .min_h(hit_target(t, size))
        .px(s.xs)
        .child(sidebar_toggle_in(
            t,
            model.sidebar_open,
            (size, locale),
            work,
        ));
    if let Some(open) = status.switcher
        && !paged
    {
        bar = bar.child(project(t, model, open, (size, locale), send));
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
    bar = bar.children(status_controls(
        t,
        (model, status),
        extras.update,
        (size, send),
        extras.layer,
    ));
    if let Some(open) = status.palette
        && !paged
    {
        bar = bar.child(palette(t, open, (size, locale), send));
    }
    if let Some(open) = status.pane {
        bar = bar.child(pane_toggle_in(t, open, (size, locale), work));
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
