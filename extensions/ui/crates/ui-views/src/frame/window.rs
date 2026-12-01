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
use systemprompt_screens::store::SessionId;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, KeyEvent, Tx, col, el, row};

use super::commands::chord_intent;
use crate::composer::INPUT_KEY;
use systemprompt_ui_components::drawer::DrawerState;

use super::drawer::{self, Compact, DrawerAccess};
use super::reading::{head, headed, measure, phone_gutter, reading};
use super::sidebar::open_width;
use super::titlebar::caption;
use super::{Dispatch, FrameIntent, FrameOffers, LayoutPrefs, SizeClass, TabLayout, inspector};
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
/// a left-out control does nothing. `tabbed` (set by [`FrameParts::tabbed`])
/// draws no sidebar at Regular and Wide: `titlebar` is then the tab strip,
/// spanning the window over the content. `full_page` sets `main` as a whole
/// page (the Home page), not in the reading column; `selected_tab` is the
/// open tab, the one the close chord acts on. `layer` holds the overlays the
/// parts opened (the sidebar's account menu), drawn over the whole frame.
/// `head`, the session header, sits over the column on a hairline; `layout`
/// sets its width. `side`, the side tab strip, leads the body under `SideTabs`.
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
    pub tabbed: bool,
    pub full_page: bool,
    pub selected_tab: Option<SessionId>,
    pub layer: Vec<El>,
    pub head: Option<El>,
    pub layout: LayoutPrefs,
    pub side: Option<El>,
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
            tabbed: false,
            full_page: false,
            selected_tab: None,
            layer: Vec::new(),
            head: None,
            layout: LayoutPrefs::default(),
            side: None,
        }
    }

    // Why: a desktop window's shell with tabs across the top and no sidebar;
    // a compact window keeps its sidebar drawer and is built with `new`.
    #[must_use]
    pub fn tabbed(strip: El, main: El) -> Self {
        let mut parts = Self::new(strip, el(), main);
        parts.tabbed = true;
        parts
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
    let tab = parts.selected_tab.clone();
    let layer = std::mem::take(&mut parts.layer);
    let root = col()
        .key("frame")
        .w_full()
        .h_full()
        .pt(top)
        .pr(right)
        .pb(bottom)
        .pl(left)
        .fill(systemprompt_ui_components::surface::ground(t));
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
    root.children(layer)
        .on_key_preview(move |state: &mut S, ev: &KeyEvent, tx: &mut Tx| {
            let Some(intent) = chord_intent(ev, offers, tab.as_ref()) else {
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
        tabbed,
        full_page,
        head: session_head,
        layout,
        side,
        ..
    } = parts;
    let width = measure(size, layout.timeline);
    // Why: a session sits in the reading column at the person's width;
    // over the window's material the conversation is one layer with a
    // faintly tinted fill (Terminal, Settings); Home sits on the material.
    let content = if full_page {
        col().key("page").w_full().h_full().child(main)
    } else {
        let column = reading(t, home, main, composer, s.lg, width);
        systemprompt_ui_components::surface::content(
            t,
            headed(t, session_head, column, s.lg, width),
        )
    };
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
        .child(still(content));
    // Why: the sidebar's and the details pane's widths move on the panel
    // token and the main column moves with them as one motion; everything
    // they hold lands at once (`still`).
    let mut body = moving(row())
        .key("body")
        .w_full()
        .grow(1.0)
        .min_h(s.none)
        .children((!tabbed).then_some(sidebar))
        .children(side.filter(|_| layout.tabs == TabLayout::SideTabs))
        .child(column);
    if size.is_wide() {
        body = body.child(inspector::pane(t, inspector));
    }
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
        head: session_head,
        ..
    } = parts;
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
        edge: drawer_edge_drag && inspector.is_none(),
        reduced: reduced_motion,
    };
    let stack = drawer::compact(t, &d, page, sidebar);
    root.child(stack)
        .children(inspector.map(|content| inspector::pushed(t, content, send)))
}
