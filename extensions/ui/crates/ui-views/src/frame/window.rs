//! The window frame. At Regular and Wide the one header row spans the
//! window at its top and is its caption, its three zones over the three
//! columns; it is the window's only banner: neither the sidebar nor the
//! working pane draws a header row of its own. Under it the columns as the
//! [`Fit`] shares the window's width: the sidebar on the window's material,
//! the conversation as tinted content holding a centred reading column with
//! the composer docked at its foot (centred in the page on the home state),
//! and the working pane, docked or floating over the conversation. At
//! Compact the sidebar is a drawer and the working pane a pushed page.
//! Opening, closing and resizing a side changes its column's width on the
//! panel token; nothing else in the frame moves. Core models no window
//! geometry: restoring size and position is the host's.

use systemprompt_screens::frame::{FrameModel, MainArea};
use systemprompt_ui_components::drawer::DrawerState;
use systemprompt_ui_components::motion::still;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, KeyEvent, Tx, col};

use super::commands::{chord_intent, work_chord};
use super::drawer::{self, Compact, DrawerAccess};
use super::reading::{head, headed, measure, phone_gutter, reading};
use super::sidebar::open_width;
use super::titlebar::caption;
use super::work::{
    ColumnAccess, ColumnDrag, ColumnEvents, Columns, Fit, Shown, WorkDispatch, columns, pushed,
};
use super::{Dispatch, FrameIntent, FrameOffers, LayoutPrefs, SizeClass};
use crate::composer::INPUT_KEY;

/// The frame's parts, each already drawn by its own view. `titlebar` is the
/// one header row (the session header rides in it), and `main` fills the
/// reading column over the `composer` dock. `sidebar` is the
/// [`sidebar`](super::sidebar): the leading column at Regular and Wide, the
/// drawer at Compact. `pane` is the working pane, already wrapped by
/// [`work_pane`](super::work::work_pane); `None` when there is nothing to
/// draw, which closes its column. `gate` replaces the whole window while the
/// model is gated (sign-in). `safe_area` is the host's `Cx::safe_area()`
/// (top, right, bottom, left) with the keyboard inset added to the bottom.
/// `caption_trailing` is what the window's own buttons take at the bar's
/// trailing edge (`Cx::chrome_insets().trailing`: the Windows caption
/// buttons; 0 where there are none), which the bar keeps clear of. `width`
/// is the window's width, which sizes the compact drawer. `fit` is
/// [`fit`](super::work::fit) over the window's width and the host's side
/// preferences; `columns` the divider the pointer holds. `drawer` is the
/// compact sidebar's kit drawer state, held in the host's state and reached
/// through [`FrameEvents`]; at Compact the host reads the sidebar's openness
/// from it, since Escape and the scrim close it there. `drawer_edge_drag`
/// lets a caller on a pushed page keep the leading edge for that page's own
/// return, `reduced_motion` is `Cx::is_reduced_motion`, and `offers` is the
/// title bar's [`TitleBarStatus::offers`](super::TitleBarStatus::offers), so
/// a chord for a left-out control does nothing. `full_page` sets `main` as
/// a whole page (Home, Settings) beside the sidebar, with no pane. `layer`
/// holds the overlays the parts opened (the sidebar's menus), drawn over the
/// whole frame. `head`, the session header, sits over the column on a
/// hairline; `layout` sets its width.
pub struct FrameParts {
    pub titlebar: El,
    pub sidebar: El,
    pub main: El,
    pub composer: Option<El>,
    pub gate: Option<El>,
    pub pane: Option<El>,
    pub safe_area: [f32; 4],
    pub caption_trailing: f32,
    pub width: f32,
    pub fit: Fit,
    pub columns: ColumnDrag,
    pub drawer: DrawerState,
    pub drawer_edge_drag: bool,
    pub reduced_motion: bool,
    pub offers: FrameOffers,
    pub full_page: bool,
    pub layer: Vec<El>,
    pub head: Option<El>,
    pub layout: LayoutPrefs,
}

impl FrameParts {
    // Why: until the host sets `fit`, both sides are closed and the
    // conversation is as wide as the reading measure asks.
    #[must_use]
    pub fn new(titlebar: El, sidebar: El, main: El) -> Self {
        Self {
            titlebar,
            sidebar,
            main,
            composer: None,
            gate: None,
            pane: None,
            safe_area: [0.0; 4],
            caption_trailing: 0.0,
            width: 0.0,
            fit: Fit {
                sidebar: Shown::Closed,
                pane: Shown::Closed,
                chat: f32::INFINITY,
            },
            columns: ColumnDrag::default(),
            drawer: DrawerState::default(),
            drawer_edge_drag: true,
            reduced_motion: false,
            offers: FrameOffers::ALL,
            full_page: false,
            layer: Vec::new(),
            head: None,
            layout: LayoutPrefs::default(),
        }
    }
}

/// How the frame reaches the host: `send` takes every frame intent, `work`
/// every side and working pane intent (the chords, the dividers, the pushed
/// page's way back), `drawer` the compact drawer's state and `columns` the
/// [`ColumnDrag`] in the host's state.
pub struct FrameEvents<S> {
    pub send: Dispatch<S>,
    pub drawer: DrawerAccess<S>,
    pub work: WorkDispatch<S>,
    pub columns: ColumnAccess<S>,
}

pub fn frame<K, S: 'static>(
    t: &Tokens,
    model: &FrameModel<K>,
    size: SizeClass,
    mut parts: FrameParts,
    events: FrameEvents<S>,
) -> El {
    let [top, right, bottom, left] = parts.safe_area;
    let (send, work) = (events.send, events.work);
    let offers = parts.offers;
    let open = match &model.main {
        MainArea::Session(id) => Some(id.clone()),
        _ => None,
    };
    let layer = std::mem::take(&mut parts.layer);
    let root = systemprompt_ui_components::surface::window_ground(
        t,
        col()
            .key("frame")
            .w_full()
            .h_full()
            .pt(top)
            .pr(right)
            .pb(bottom)
            .pl(left),
    );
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
    } else {
        regular(t, model, parts, &events, root)
    };
    root.children(layer)
        .on_key_preview(move |state: &mut S, ev: &KeyEvent, tx: &mut Tx| {
            // Why: the side toggles' chords are the working pane's own, asked
            // before the frame's table.
            if let Some(intent) = work_chord(ev, offers) {
                work(state, intent);
                return true;
            }
            let Some(intent) = chord_intent(ev, offers, open.as_ref()) else {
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

// Why: a page drawn whole (Home, Settings) keeps the sidebar and drops the
// pane, whose width goes back to the conversation.
fn without_pane(fit: Fit) -> Fit {
    Fit {
        chat: fit.chat + fit.pane.taken(),
        pane: Shown::Closed,
        ..fit
    }
}

fn regular<K, S: 'static>(
    t: &Tokens,
    model: &FrameModel<K>,
    parts: FrameParts,
    events: &FrameEvents<S>,
    root: El,
) -> El {
    let s = &t.layout.space;
    let home = matches!(model.main, MainArea::Home);
    let FrameParts {
        titlebar,
        sidebar,
        main,
        composer,
        pane,
        caption_trailing,
        fit,
        columns: drag,
        reduced_motion,
        full_page,
        head: session_head,
        layout,
        ..
    } = parts;
    let pane = pane.filter(|_| !full_page);
    let fit = if pane.is_some() {
        fit
    } else {
        without_pane(fit)
    };
    // Why: the reading measure is the person's width, never wider than the
    // conversation's column leaves inside its gutters.
    let width = measure(layout.timeline, fit.chat - s.lg * 2.0);
    // Why: a session sits in the reading column at the person's width;
    // over the window's material the conversation is one layer with a
    // faintly tinted fill (Terminal, Settings); Home sits on the material.
    let content = if full_page {
        col().key("page").w_full().h_full().child(main)
    } else {
        let column = reading(t, home, main, composer, s.lg, Some(width));
        systemprompt_ui_components::surface::content(
            t,
            headed(t, session_head, column, s.lg, Some(width)),
        )
    };
    let chat = col()
        .key("main")
        .role("main")
        .w_full()
        .h_full()
        .child(still(content));
    let c = Columns {
        fit,
        drag,
        reduced: reduced_motion,
    };
    let on = ColumnEvents {
        send: events.work,
        drag: events.columns,
    };
    let body = columns(t, &c, sidebar, chat, pane.unwrap_or_else(col), on);
    root.child(caption(t, titlebar, caption_trailing))
        .child(body)
}

fn compact<K, S: 'static>(
    t: &Tokens,
    model: &FrameModel<K>,
    parts: FrameParts,
    events: &FrameEvents<S>,
    root: El,
) -> El {
    let home = matches!(model.main, MainArea::Home);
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
        pane,
        drawer: state,
        drawer_edge_drag,
        reduced_motion,
        full_page,
        head: session_head,
        ..
    } = parts;
    let pane = pane.filter(|_| !full_page);
    let gutter = phone_gutter(t);
    let page = col()
        .key("main")
        .role("main")
        .w_full()
        .h_full()
        .fill(t.kit.c.bg_base)
        .child(titlebar)
        .children(session_head.map(|h| head(t, h, gutter, None)))
        .child(reading(t, home, main, composer, gutter, None));
    let d = Compact {
        state,
        access: events.drawer,
        window: width,
        edge: drawer_edge_drag && pane.is_none(),
        reduced: reduced_motion,
    };
    let stack = drawer::compact(t, &d, page, sidebar);
    let work = events.work;
    root.child(stack)
        .children(pane.map(|pane| pushed(t, pane, work)))
}
