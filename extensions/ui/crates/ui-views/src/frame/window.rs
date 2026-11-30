//! The window frame: one layout on every size. The one toolbar row spans the
//! window at its top and is its caption; under it the sidebar on the panel
//! surface, a hairline, and the main column on the window's own ground (no
//! card, no inset), holding a centred reading column with the composer
//! docked at its foot (centred in the page on the home state). The details
//! panel, only when the caller has details to show, is a pane at Wide, a
//! floating panel at Regular and a pushed page at Compact, where the sidebar is
//! a drawer. Opening and closing the sidebar or the pane changes their width on
//! the disclosure token; nothing else in the frame moves. Core models no window
//! geometry: restoring size and position is the host's.

use systemprompt_screens::frame::{FrameModel, MainArea};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, KeyEvent, Tx, col, el, row};

use super::commands::chord_intent;
use crate::composer::INPUT_KEY;
use systemprompt_ui_components::drawer::DrawerState;

use super::drawer::{self, Compact, DrawerAccess};
use super::reading::{phone_gutter, reading};
use super::sidebar::open_width;
use super::{Dispatch, FrameIntent, FrameOffers, SizeClass, inspector};
use systemprompt_ui_components::motion::{moving, still};

/// The frame's parts, each already drawn by its own view. `titlebar` is
/// the one toolbar row (the session header rides in it), and `main` fills
/// the reading column over the `composer` dock. `gate` replaces the whole
/// window while the model is gated (sign-in). `inspector` is the details
/// panel's real content while it is open; `None` draws no panel. `safe_area` is
/// the host's `Cx::safe_area()` (top, right, bottom, left) with the keyboard
/// inset added to the bottom. `caption_trailing` is what the window's own
/// buttons take at the bar's trailing edge (`Cx::chrome_insets().trailing`:
/// the Windows caption buttons; 0 where there are none), which the bar keeps
/// clear of. `width` the window's width, which sizes the
/// compact drawer and the pushed page. `drawer` and `inspector_drawer` are the
/// compact sidebar's and the regular details panel's kit drawer states, held in
/// the host's state and reached through [`FrameEvents`]; at Compact the host
/// reads the sidebar's openness from `drawer`, since Escape and the scrim close
/// it there. `drawer_edge_drag` lets a caller on a pushed page keep the
/// leading edge for that page's own return, `reduced_motion` is
/// `Cx::is_reduced_motion`, and `offers` is the title bar's
/// [`TitleBarStatus::offers`](super::TitleBarStatus::offers), so a chord for
/// a left-out control does nothing.
pub struct FrameParts {
    pub titlebar: El,
    pub sidebar: El,
    pub main: El,
    pub composer: Option<El>,
    pub gate: Option<El>,
    pub inspector: Option<El>,
    pub safe_area: [f32; 4],
    pub caption_trailing: f32,
    pub width: f32,
    pub drawer: DrawerState,
    pub inspector_drawer: DrawerState,
    pub drawer_edge_drag: bool,
    pub reduced_motion: bool,
    pub offers: FrameOffers,
}

impl FrameParts {
    #[must_use]
    pub fn new(titlebar: El, sidebar: El, main: El) -> Self {
        Self {
            titlebar,
            sidebar,
            main,
            composer: None,
            gate: None,
            inspector: None,
            safe_area: [0.0; 4],
            caption_trailing: 0.0,
            width: 0.0,
            drawer: DrawerState::default(),
            inspector_drawer: DrawerState::default(),
            drawer_edge_drag: true,
            reduced_motion: false,
            offers: FrameOffers::ALL,
        }
    }
}

/// How the frame reaches the host: `send` takes every intent, `drawer`
/// and `inspector` reach the two drawer states in the host's state.
pub struct FrameEvents<S> {
    pub send: Dispatch<S>,
    pub drawer: DrawerAccess<S>,
    pub inspector: DrawerAccess<S>,
}

pub fn frame<K, S: 'static>(
    t: &Tokens,
    model: &FrameModel<K>,
    size: SizeClass,
    mut parts: FrameParts,
    events: FrameEvents<S>,
) -> El {
    let [top, right, bottom, left] = parts.safe_area;
    let send = events.send;
    let offers = parts.offers;
    let root = col()
        .key("frame")
        .w_full()
        .h_full()
        .pt(top)
        .pr(right)
        .pb(bottom)
        .pl(left)
        .fill(t.kit.c.bg_base);
    // Why: stillness is structural (N1): nothing in the window enters,
    // leaves or moves unless a kit motion helper re-enables it.
    let root = systemprompt_ui_components::motion::still_root(root);
    // Why: while the frame is gated (sign-in) the gate is the whole window:
    // no title bar, sidebar or project text behind it.
    if model.gated
        && let Some(gate) = parts.gate.take()
    {
        let gate = col().key("gate").w_full().grow(1.0).child(gate);
        return root.child(gate);
    }
    let root = if size.is_compact() {
        compact(t, model, parts, &events, root)
    } else if size.is_wide() {
        regular(t, model, size, parts, root)
    } else {
        let content = parts.inspector.take();
        let (state, reduced) = (parts.inspector_drawer, parts.reduced_motion);
        regular(t, model, size, parts, root).children(inspector::floating(
            t,
            content,
            &state,
            events.inspector,
            reduced,
        ))
    };
    root.on_key_preview(move |state: &mut S, ev: &KeyEvent, tx: &mut Tx| {
        let Some(intent) = chord_intent(ev, offers) else {
            return false;
        };
        // Why: a new session is for typing in, so its composer takes focus
        // wherever the chord was pressed.
        let new = intent == FrameIntent::NewSession;
        send(state, intent);
        if new {
            let ring = tx.focus_visible();
            tx.focus_when_shown(INPUT_KEY, ring);
        }
        true
    })
}

fn regular<K>(
    t: &Tokens,
    model: &FrameModel<K>,
    size: SizeClass,
    parts: FrameParts,
    root: El,
) -> El {
    let s = &t.layout.space;
    let home = matches!(model.main, MainArea::Home);
    let FrameParts {
        titlebar,
        sidebar,
        main,
        composer,
        inspector,
        caption_trailing,
        ..
    } = parts;
    // Why: the content is the window's ground, not a card set in it (N4,
    // N5): the sidebar's trailing hairline is the one divider.
    let column = col()
        .key("main")
        .role("main")
        .grow(1.0)
        .shrink()
        .min_w(s.none)
        .h_full()
        .motion(t.motion.panel)
        .child(still(reading(t, home, main, composer, s.lg)));
    // Why: the sidebar's and the details pane's widths move on the panel
    // token and the main column moves with them as one motion; everything
    // they hold lands at once (`still`).
    let mut body = moving(row())
        .key("body")
        .w_full()
        .grow(1.0)
        .min_h(s.none)
        .child(sidebar)
        .child(column);
    if size.is_wide() {
        body = body.child(inspector::pane(t, inspector));
    }
    root.child(caption(t, titlebar, caption_trailing))
        .child(body)
}

// Why: the bar spans the window and is its caption; the window's own buttons
// at the trailing edge (Windows) are drawn by Rune over a space the bar
// leaves for them, which moves the window like the bar's other empty parts.
fn caption(t: &Tokens, titlebar: El, trailing: f32) -> El {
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

fn compact<K, S: 'static>(
    t: &Tokens,
    model: &FrameModel<K>,
    parts: FrameParts,
    events: &FrameEvents<S>,
    root: El,
) -> El {
    let home = matches!(model.main, MainArea::Home);
    let send = events.send;
    let width = if parts.width > 0.0 {
        parts.width
    } else {
        open_width(t)
    };
    let FrameParts {
        titlebar,
        sidebar,
        main,
        composer,
        inspector,
        drawer: state,
        drawer_edge_drag,
        reduced_motion,
        ..
    } = parts;
    let page = col()
        .key("main")
        .role("main")
        .w_full()
        .h_full()
        .fill(t.kit.c.bg_base)
        .child(titlebar)
        .child(reading(t, home, main, composer, phone_gutter(t)));
    let d = Compact {
        state,
        access: events.drawer,
        window: width,
        edge: drawer_edge_drag && inspector.is_none(),
        reduced: reduced_motion,
    };
    let stack = drawer::compact(t, &d, page, sidebar);
    root.child(stack)
        .children(inspector.map(|content| inspector::pushed(t, content, send)))
}
