//! The window frame: one layout on every size. The sidebar on the panel
//! surface; the main column, with its bar on the app's ground over a raised
//! surface with the brand's notched corner, inset on the space scale; in the
//! surface a minimal session header across the top and a centred reading
//! column with the composer docked at its foot (centred in the page on the
//! home state). The details panel is a pane at Wide, a floating panel at
//! Regular and a pushed page at Compact, where the sidebar is a drawer.
//! Collapsing the sidebar springs its width away and the main column, and
//! the reading column centred in it, move with it as one motion. Core models
//! no window geometry: restoring size and position is the host's.

use systemprompt_harness::client::screen::frame::{FrameModel, MainArea};
use systemprompt_ui_components::surface::{Elevation, Notch, Surface};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, KeyEvent, Tx, col, el, row};

use super::commands::chord_intent;
use crate::composer::INPUT_KEY;
use systemprompt_ui_components::drawer::DrawerState;

use super::drawer::{self, Compact, DrawerAccess};
use super::motion::over_travel;
use super::sidebar::open_width;
use super::titlebar::with_details;
use super::{Dispatch, FrameIntent, SizeClass, header, inspector, strings};

// Why: the reading column's widest line, 720 pt in rows of the theme's
// 32 pt row, a comfortable measure for the conversation's prose. The frame
// owns the measure; the transcript and the composer fill it edge to edge.
const READING_IN_ROWS: f32 = 22.5;

/// The frame's parts, each already drawn by its own view. `header` runs
/// across the top of the main surface and `main` fills the reading column
/// over the `composer` dock. `inspector` is the details panel's content
/// while it is open. `safe_area` is the host's `Cx::safe_area()` (top,
/// right, bottom, left) with the keyboard inset added to the bottom, and
/// `width` the window's width, which sizes the compact drawer and the
/// pushed page. `drawer` and `inspector_drawer` are the compact sidebar's
/// and the regular details panel's kit drawer states, held in the host's
/// state and reached through [`FrameEvents`]; at Compact the host reads
/// the sidebar's openness from `drawer`, since Escape and the scrim close
/// it there. `drawer_edge_drag` lets a caller on a pushed page keep the
/// leading edge for that page's own return, and `reduced_motion` is
/// `Cx::is_reduced_motion`.
pub struct FrameParts {
    pub titlebar: El,
    pub sidebar: El,
    pub header: Option<El>,
    pub main: El,
    pub composer: Option<El>,
    pub gate: Option<El>,
    pub inspector: Option<El>,
    pub safe_area: [f32; 4],
    pub width: f32,
    pub drawer: DrawerState,
    pub inspector_drawer: DrawerState,
    pub drawer_edge_drag: bool,
    pub reduced_motion: bool,
}

impl FrameParts {
    #[must_use]
    pub fn new(titlebar: El, sidebar: El, main: El) -> Self {
        Self {
            titlebar,
            sidebar,
            header: None,
            main,
            composer: None,
            gate: None,
            inspector: None,
            safe_area: [0.0; 4],
            width: 0.0,
            drawer: DrawerState::default(),
            inspector_drawer: DrawerState::default(),
            drawer_edge_drag: true,
            reduced_motion: false,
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
    let root = col()
        .key("frame")
        .w_full()
        .h_full()
        .pt(top)
        .pr(right)
        .pb(bottom)
        .pl(left)
        .fill(t.kit.c.bg_base);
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
        let Some(intent) = chord_intent(ev) else {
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
    let spring = over_travel(t, t.motion.disclosure, open_width(t));
    let FrameParts {
        titlebar,
        sidebar,
        header,
        main,
        composer,
        inspector,
        ..
    } = parts;
    let column = col()
        .key("main")
        .role("main")
        .grow(1.0)
        .shrink()
        .min_w(s.none)
        .h_full()
        .motion(spring)
        .child(titlebar);
    let surface = Surface::new("main-surface")
        .elevation(Elevation::Raised)
        .notch(Notch::Medium)
        .build(t)
        .grow(1.0)
        .w_full()
        .padding(s.none)
        .gap(s.none)
        .clip_soft(s.none)
        .child(header.unwrap_or_else(|| header::slot(t, size)))
        .child(reading(t, home, main, composer, s.lg));
    let column = column.child(
        col()
            .key("main-inset")
            .w_full()
            .grow(1.0)
            .px(s.xs)
            .pb(s.xs)
            .child(surface),
    );
    let mut body = row()
        .key("body")
        .w_full()
        .h_full()
        .child(sidebar)
        .child(column);
    if size.is_wide() {
        body = body.child(inspector::pane(t, inspector));
    }
    root.child(body)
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
        header,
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
        .fill(t.kit.c.surface_raised)
        .child(titlebar);
    let page = page
        .child(match (header, &model.main) {
            (Some(h), MainArea::Session(_)) => with_details(t, h, inspector.is_some(), send),
            (Some(h), _) => h,
            (None, _) => row()
                .key("header-row")
                .w_full()
                .child(header::slot(t, SizeClass::Compact)),
        })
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
        .children(inspector.map(|content| inspector::pushed(t, content, width, send)))
}

// Why: the conversation is a centred column of a reading measure, with the
// composer docked at its foot; on the home state `main` is the empty
// session (the greeting, the composer and its suggestions), centred in the
// page. `gutter` keeps the column off the surface's edges.
// Why: a phone's reading column keeps at least 16 pt from the screen's
// edges whatever spacing step the brand declares (Graphite's md is 8 pt),
// so text never runs to the glass.
const PHONE_GUTTER: f32 = 16.0;

pub(super) fn phone_gutter(t: &Tokens) -> f32 {
    t.layout.space.md.max(PHONE_GUTTER)
}

fn reading(t: &Tokens, home: bool, main: El, composer: Option<El>, gutter: f32) -> El {
    let s = &t.layout.space;
    let mut column = col()
        .key("reading")
        .role("group")
        .label(strings::READING)
        .w(t.layout.row * READING_IN_ROWS)
        .shrink()
        .min_w(s.none)
        .h_full()
        .gap(s.md)
        .pb(s.md);
    let dock = composer.map(|c| {
        col()
            .key("composer-dock")
            .label(strings::COMPOSER)
            .w_full()
            .child(c)
    });
    column = if home {
        column
            .child(el().grow(1.0))
            .child(main)
            .children(dock)
            .child(el().grow(1.0))
    } else {
        column
            .child(
                col()
                    .key("conversation")
                    .w_full()
                    .grow(1.0)
                    .min_h(s.none)
                    .child(main),
            )
            .children(dock)
    };
    row()
        .key("reading-row")
        .w_full()
        .grow(1.0)
        .min_h(s.none)
        .px(gutter)
        .child(el().grow(1.0))
        .child(column)
        .child(el().grow(1.0))
}
