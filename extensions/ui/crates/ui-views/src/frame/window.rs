//! The window frame. At Regular and Wide the one header row spans the
//! window at its top and is its caption, its three zones over the three
//! columns; it is the window's only banner: neither the sidebar nor the
//! working pane draws a header row of its own. Under it the columns as the
//! [`Fit`] shares the window's width: the sidebar on the window's material,
//! the conversation as opaque content holding a centred reading column with
//! the composer docked at its foot (centred in the page on the home state),
//! a full page (a destination, settings) on the same opaque content,
//! and the working pane, docked or floating over the conversation. At
//! Compact the sidebar is a drawer and the working pane a pushed page.
//! Opening, closing and resizing a side changes its column's width on the
//! panel token; nothing else in the frame moves. Core models no window
//! geometry: restoring size and position is the host's.

use systemprompt_ui_components::drawer::DrawerState;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::motion::still;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, KeyEvent, Tx, col};
use systemprompt_ui_screens::frame::{FrameModel, MainArea};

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

systemprompt_ui_components::opaque_debug!(FrameParts);

/// The frame's parts, each already drawn by its own view; `safe_area` is
/// the host's `Cx::safe_area()` with the keyboard inset added to the bottom.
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
    pub locale: Locale,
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
            locale: Locale::En,
        }
    }
}

/// How the frame reaches the host:
///
/// `send` takes every frame intent, `work` every side and working pane intent
/// (the chords, the dividers, the pushed page's way back), `drawer` the compact
/// drawer's state and `columns` the [`ColumnDrag`] in the host's state.
#[derive(Debug)]
pub struct FrameEvents<S> {
    pub send: Dispatch<S>,
    pub drawer: DrawerAccess<S>,
    pub work: WorkDispatch<S>,
    pub columns: ColumnAccess<S>,
}

impl<S> Clone for FrameEvents<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for FrameEvents<S> {}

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
    let root = systemprompt_ui_components::motion::still_root(root);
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
            if let Some(intent) = work_chord(ev, offers) {
                work(state, intent);
                return true;
            }
            let Some(intent) = chord_intent(ev, offers, open.as_ref()) else {
                return false;
            };
            let new = intent == FrameIntent::NewSession;
            send(state, intent);
            if new {
                let ring = tx.focus_visible();
                tx.focus_when_shown(INPUT_KEY, ring);
            }
            true
        })
}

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
        locale,
        ..
    } = parts;
    let fit = if pane.is_some() {
        fit
    } else {
        without_pane(fit)
    };
    let width = measure(layout.timeline, s.lg.mul_add(-2.0, fit.chat));
    let content = if full_page {
        // Why: a page paints the page ground only as wide as its column
        // scrolls, so the frame lays the same ground under the whole area
        // and no lighter band shows beside a page's measure.
        systemprompt_ui_components::page::ground(t, col().key("page").w_full().h_full().child(main))
    } else {
        let column = reading(t, home, (main, composer), s.lg, (Some(width), locale));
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
        locale,
    };
    let on = ColumnEvents {
        send: events.work,
        drag: events.columns,
    };
    let body = columns(t, &c, [sidebar, chat, pane.unwrap_or_else(col)], on);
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
        head: session_head,
        locale,
        ..
    } = parts;
    let gutter = phone_gutter(t);
    let column = col()
        .key("main")
        .role("main")
        .w_full()
        .h_full()
        .child(titlebar)
        .children(session_head.map(|h| head(t, h, gutter, None)))
        .child(reading(t, home, (main, composer), gutter, (None, locale)));
    let d = Compact {
        state,
        access: events.drawer,
        window: width,
        edge: drawer_edge_drag && pane.is_none(),
        reduced: reduced_motion,
        locale,
    };
    let stack = drawer::compact(
        t,
        &d,
        systemprompt_ui_components::surface::content(t, column),
        sidebar,
    );
    let work = events.work;
    root.child(stack).children(
        pane.map(|pane| {
            super::details::sheet(t, SizeClass::Compact, pushed(t, pane, work, locale))
        }),
    )
}
