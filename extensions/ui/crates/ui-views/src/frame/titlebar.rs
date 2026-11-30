//! The one toolbar row across the top of the window, which is also the
//! window's caption: the host drops the system's title bar and passes this
//! row's height ([`title_bar_height`]) to Rune. Over the sidebar's column it
//! carries the brand mark, the product's name and the sidebar toggle; over
//! the content the project switcher (its name only), the session header
//! filling the middle, the sync dot while the sidebar (which carries it at
//! its foot) is out of view, and the details toggle when the main area has
//! details to show. Every empty part of the row moves the window; every
//! control keeps clear of the window's own buttons at either edge. Every
//! control is an icon whose tooltip carries its name and keys. At Compact
//! the row is the drawer toggle, the session's title (or the project's name
//! on the home page), the sync dot and the details toggle.

use systemprompt_screens::frame::TitleBarModel;
use systemprompt_screens::governance::{InstanceName, SyncLine};
use systemprompt_ui_components::button::ButtonSize;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::motion::{moving, still};
use systemprompt_ui_components::surface::brand_mark;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, el, icon, row, text};
use systemprompt_ui_components::theme::rune_kit::shell;
use systemprompt_ui_components::typography::TextRole;

use super::sidebar::{leaf_inset, open_width};
use super::status::{retry, status_button};
use super::{Dispatch, FrameIntent, FrameOffers, SizeClass, hit_target, strings, tip};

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
/// - `inspector`: the details toggle; `Some(open)` only when the main area has
///   real details to show.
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
    pub inspector: Option<bool>,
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
            inspector: self.inspector.is_some(),
            key_review: self.key_review,
        }
    }
}

/// The caption row's height on a desktop window, in points: the density's
/// bar (`SizeClass::bar_height`), the one metrics source. The host passes it
/// to Rune (`platform::window(app, theme, Some(title_bar_height(tokens)))`)
/// so the system's caption buttons are drawn at the same height over the row.
#[must_use]
pub fn title_bar_height(t: &Tokens) -> f32 {
    SizeClass::Regular.bar_height(t)
}

/// The toolbar row. `header` is the open session's
/// [`session_header`](super::session_header), drawn in the row's middle;
/// `None` on the home page and on every destination that is not a session.
pub fn titlebar<S: 'static>(
    t: &Tokens,
    model: &TitleBarModel,
    status: &TitleBarStatus<'_>,
    header: Option<El>,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let s = &t.layout.space;
    let compact = size.is_compact();
    // Why: the brand slot carries the toggle while the sidebar shows; the
    // bar's leading edge takes it over when it does not, so it is never out
    // of reach.
    let hidden = compact || !model.sidebar_open;
    // Why: a phone's bar with a session open holds the toggle, the title
    // and two trailing icons (the sync dot and the details toggle), as a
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
        bar.h(title_bar_height(t))
            .pr(s.xs)
            .child(brand(t, model.sidebar_open, status, size, send))
    };
    if hidden {
        bar = bar
            .child(
                el().key("window-controls")
                    .role("group")
                    .label(strings::WINDOW_CONTROLS)
                    .w(status.window_controls)
                    .a11y_hidden(),
            )
            .child(toggle(t, model.sidebar_open, size, send));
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
    if let Some(sync) = status.sync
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
    if let Some(open) = status.inspector {
        bar = bar.child(details(t, open, size, send));
    }
    bar
}

// Why: over the sidebar's column the bar carries the brand mark, the
// product's name and the toggle, on the sidebar's fill with its trailing
// hairline, so the column reads from the window's top edge as one panel.
// Its width moves with the sidebar's on the panel token; its contents are
// held at the open width and cut by the closing slot, as the sidebar's are.
fn brand<S: 'static>(
    t: &Tokens,
    open: bool,
    status: &TitleBarStatus<'_>,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let width = open_width(t);
    let slot = moving(row())
        .key("titlebar-brand")
        .h_full()
        .fill(k.c.layer_01)
        .border_sides(
            [s.none, t.layout.hairline, s.none, s.none],
            k.c.border_muted,
        )
        .motion(t.motion.panel)
        .clip_soft(s.none);
    if !open {
        return slot.w(s.none).a11y_hidden();
    }
    // Why: the window's buttons at the leading edge (macOS) end at
    // `window_controls`; the mark keeps a step of the space scale clear of
    // them, and starts at the rows' leaf inset where there are none.
    let inset = if status.window_controls <= s.none {
        leaf_inset(t)
    } else {
        status.window_controls + s.sm
    };
    let body = row()
        .key("brand")
        .w(width)
        .h_full()
        .pin(Some(s.none), Some(s.none), None, Some(s.none))
        .pl(inset)
        .pr(s.xs)
        .gap(s.xs)
        .center_y()
        .child(brand_mark(t, "brand-mark", t.icons.md))
        .child(
            text(strings::PRODUCT)
                .key("product-name")
                .font(TextRole::Wordmark.style(t, size))
                .color(k.c.text_base)
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .truncate()
                .a11y_hidden(),
        )
        .child(toggle(t, true, size, send));
    slot.w(width).child(still(body))
}

fn palette<S: 'static>(t: &Tokens, open: bool, size: SizeClass, send: Dispatch<S>) -> El {
    let button = IconButtonProps::new("open-palette", t.kit.glyph.search, strings::OPEN_PALETTE)
        .kind(IconButtonKind::Ghost)
        .size(control_size(size))
        .expanded(open)
        .view(t, move |state: &mut S| {
            send(state, FrameIntent::OpenPalette)
        });
    tip(
        sized(button, t, size),
        strings::OPEN_PALETTE,
        &FrameIntent::OpenPalette,
    )
}

fn details<S: 'static>(t: &Tokens, open: bool, size: SizeClass, send: Dispatch<S>) -> El {
    let label = if open {
        strings::HIDE_DETAILS
    } else {
        strings::SHOW_DETAILS
    };
    let button = IconButtonProps::new("toggle-inspector", &shell::INSPECTOR, label)
        .kind(IconButtonKind::Ghost)
        .size(control_size(size))
        .view(t, move |state: &mut S| {
            send(state, FrameIntent::ToggleInspector)
        });
    tip(
        sized(button, t, size).expanded(open),
        label,
        &FrameIntent::ToggleInspector,
    )
}

pub(super) const fn control_size(size: SizeClass) -> ButtonSize {
    match size {
        SizeClass::Compact => ButtonSize::Large,
        SizeClass::Regular | SizeClass::Wide => ButtonSize::Small,
    }
}

// Why: the ring is drawn inside the control, so a control at the window's
// edge or in a clipped row keeps its whole ring (N6, N8).
pub(super) fn sized(e: El, t: &Tokens, size: SizeClass) -> El {
    let hit = hit_target(t, size);
    let ring = t.layout.space.xxs;
    e.min_w(hit)
        .min_h(hit)
        .focus_ring(ring, -ring, t.kit.c.border_focus)
}

// Why: the bar's leading control is always the sidebar toggle, at Compact
// too, where it opens the drawer: the main column is the root page there,
// and only a pushed page (the details) leads with a way back.
const TOGGLE_KEY: &str = "toggle-sidebar";

fn toggle<S: 'static>(t: &Tokens, open: bool, size: SizeClass, send: Dispatch<S>) -> El {
    let label = if open {
        strings::HIDE_SIDEBAR
    } else {
        strings::SHOW_SIDEBAR
    };
    // Why: the open state is the element's, not the button's look: a ghost
    // button drawn expanded is a filled tile, which reads as pressed.
    let button = IconButtonProps::new(TOGGLE_KEY, &shell::SIDEBAR, label)
        .kind(IconButtonKind::Ghost)
        .size(control_size(size))
        .view(t, move |state: &mut S| {
            send(state, FrameIntent::ToggleSidebar)
        })
        .on_press_tx(move |state: &mut S, tx| {
            send(state, FrameIntent::ToggleSidebar);
            // Why: the toggle is drawn at the brand slot's end while the
            // sidebar shows and at the bar's leading edge while it does not,
            // so a press remounts it; focus follows it to where it lands.
            let ring = tx.focus_visible();
            tx.focus_when_shown(TOGGLE_KEY, ring);
        });
    tip(
        sized(button, t, size).expanded(open),
        label,
        &FrameIntent::ToggleSidebar,
    )
}

fn project<S: 'static>(
    t: &Tokens,
    model: &TitleBarModel,
    open: bool,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let (name, label, ink) = match &model.project {
        Some(entry) => (entry.name.as_str(), strings::SWITCH_PROJECT, k.c.text_base),
        None => (strings::NO_PROJECT, strings::OPEN_PROJECT, k.c.text_muted),
    };
    let switcher = row()
        .key("project-switcher")
        .role("button")
        .label(name)
        .description(label)
        .expanded(open)
        .min_h(hit_target(t, size))
        .shrink()
        .min_w(s.none)
        .px(s.xs)
        .gap(s.xxs)
        .center_y()
        .radius(t.layout.control_radius)
        .child(
            text(name.to_owned())
                .key("project-name")
                .font(TextRole::Body.style(t, size))
                .color(ink)
                .shrink()
                .min_w(s.none)
                .truncate()
                .a11y_hidden(),
        )
        .child(
            icon(k.glyph.chevron_down, t.icons.sm)
                .color(k.c.icon_muted)
                .a11y_hidden(),
        );
    let switcher = k
        .interactive(switcher.focusable(true))
        .focus_ring(s.xxs, -s.xxs, k.c.border_focus)
        .on_press(move |state: &mut S| send(state, FrameIntent::OpenProjectSwitcher));
    row()
        .key("project")
        .gap(s.xs)
        .center_y()
        .shrink()
        .min_w(s.none)
        .child(tip(switcher, label, &FrameIntent::OpenProjectSwitcher))
}
