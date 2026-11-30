//! The shared frame: the header (the drawer toggle at a root, back on a
//! pushed page), the one connection strip, the page, and the navigation:
//! an off-canvas drawer at Compact that a drag from the leading edge opens,
//! a fixed sidebar at Regular and Wide. At Regular a pushed page sits beside
//! the list it came from instead of covering it. Sign-in has no frame.

use systemprompt_ui_components::drawer::Drawer;
use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::icon_button::IconButtonProps;
use systemprompt_ui_components::layout::hairline;
use systemprompt_ui_components::notice::{ConnectionStrip, InlineNotice};
use systemprompt_ui_components::theme::rune::{Drag, El, Phase, SwipeEdge, Tx, col, row};
use systemprompt_ui_components::theme::rune_kit::shell as kit_shell;
use systemprompt_ui_components::typography::page_title;

use super::{Ctx, approvals, chat, home, library, nav, runs, signin};
use crate::clock::relative;
use crate::model::Connection;
use crate::route::Screen;
use crate::state::PhoneState;

pub const TOGGLE_KEY: &str = "toggle-drawer";
pub const BACK_KEY: &str = "back";
pub const DRAWER_KEY: &str = "nav";
pub const PAGE_TITLE_KEY: &str = "page-title";
// Why: the drawer's share of the window at Compact (phone-experience.md
// section 2: about 85 percent), so the page it covers stays in view.
const DRAWER_SHARE: f32 = 0.85;
// Why: the sidebar's width at Regular in the theme's tall rows: room for a
// session title on one line.
const SIDEBAR_IN_ROWS: f32 = 7.0;
// Why: a drag from the edge past this many points, released, goes back.
const BACK_TRAVEL: f32 = 96.0;

fn title(screen: &Screen, s: &PhoneState) -> String {
    match screen {
        Screen::SignIn => "Sign in".to_owned(),
        Screen::Home => s.instance.clone().unwrap_or_else(|| "Home".to_owned()),
        Screen::Approvals => "Approvals".to_owned(),
        Screen::Approval(_) => "Request".to_owned(),
        Screen::Runs => "Runs".to_owned(),
        Screen::Run(_) => s
            .run
            .header
            .as_ref()
            .map_or_else(|| "Run".to_owned(), |header| header.title.clone()),
        Screen::Chat => {
            if s.chat.open {
                s.chat.agent.clone()
            } else {
                "New chat".to_owned()
            }
        },
        Screen::Inbox => "Inbox".to_owned(),
        Screen::Documents => "Documents".to_owned(),
        Screen::Document(_) => s.document.name.clone(),
        Screen::Preferences => "Settings".to_owned(),
    }
}

fn header(c: &Ctx<'_>, s: &PhoneState, screen: &Screen) -> El {
    let sp = &c.t.layout.space;
    let mut bar = row()
        .key("header")
        .w_full()
        .px(sp.sm)
        .pt(c.insets.top + sp.xs)
        .pb(sp.xs)
        .gap(sp.sm)
        .center_y();
    if screen.is_pushed() {
        bar = bar.child(super::touch(
            IconButtonProps::new(BACK_KEY, &glyphs::CHEVRON_LEFT, "Back")
                .size(super::control(c.size))
                .view(c.t, |s: &mut PhoneState| {
                    s.back();
                }),
            c,
        ));
    } else if c.size.is_compact() {
        let waiting = s.approvals.pending.len() + s.inbox.unread as usize;
        let label = if waiting > 0 {
            format!("Open navigation, {waiting} waiting")
        } else {
            "Open navigation".to_owned()
        };
        bar = bar.child(super::touch(
            IconButtonProps::new(TOGGLE_KEY, &kit_shell::SIDEBAR, label)
                .size(super::control(c.size))
                .expanded(s.drawer.is_open())
                .view(c.t, PhoneState::toggle_drawer),
            c,
        ));
    }
    let words = title(screen, s);
    bar.child(
        page_title(c.t, c.size, words.clone())
            .key(PAGE_TITLE_KEY)
            .role("heading")
            .level(1)
            .label(words)
            .truncate()
            .shrink(),
    )
}

fn strip(c: &Ctx<'_>, connection: &Connection) -> Option<El> {
    let message = match connection {
        Connection::Online => return None,
        Connection::Reconnecting { attempt } => format!("Reconnecting (try {attempt})"),
        Connection::Offline => "Offline. Actions wait until the instance is back.".to_owned(),
        Connection::Stale { since, why } => {
            format!("Shown from {}. {why}", relative(c.now, *since))
        },
    };
    Some(ConnectionStrip::new(message).size_class(c.size).build(c.t))
}

fn connection<'a>(s: &'a PhoneState, screen: &Screen) -> &'a Connection {
    let own = match screen {
        Screen::Run(_) => &s.run.connection,
        Screen::Chat => &s.chat.connection,
        _ => &Connection::Online,
    };
    if *own == Connection::Online {
        &s.connection
    } else {
        own
    }
}

/// The page for one screen.
fn screen_view(c: &Ctx<'_>, s: &PhoneState, screen: &Screen) -> El {
    match screen {
        Screen::SignIn => signin::sign_in(c, s),
        Screen::Home => home::home(c, s),
        Screen::Approvals => approvals::queue(c, s),
        Screen::Approval(id) => approvals::card(c, s, id),
        Screen::Runs => runs::list(c, s),
        Screen::Run(_) => runs::detail(c, s),
        Screen::Chat => chat::chat(c, s),
        Screen::Inbox => library::inbox(c, s),
        Screen::Documents => library::documents(c, s),
        Screen::Document(_) => library::document(c, s),
        Screen::Preferences => library::preferences(c, s),
    }
}

/// At Regular a pushed page sits beside its list; at Compact it covers it.
fn page(c: &Ctx<'_>, s: &PhoneState, screen: &Screen) -> El {
    let detail = screen_view(c, s, screen).key(screen.key());
    if c.size.is_compact() || !screen.is_pushed() {
        return detail;
    }
    let root = s.routes.root();
    row()
        .key("split")
        .w_full()
        .h_full()
        .child(
            col()
                .key("split-list")
                .w_frac(0.5)
                .h_full()
                .border_sides([0.0, hairline(c.t), 0.0, 0.0], c.t.kit.c.border_base)
                .child(screen_view(c, s, root).key(root.key())),
        )
        .child(col().key("split-detail").grow(1.0).h_full().child(detail))
}

fn back_drag(state: &mut PhoneState, drag: &mut Drag, _: &mut Tx) {
    if drag.phase == Phase::Up && drag.dx > BACK_TRAVEL {
        state.back();
    }
}

fn open_drag(width: f32) -> impl Fn(&mut PhoneState, &mut Drag, &mut Tx) {
    move |state: &mut PhoneState, drag: &mut Drag, _: &mut Tx| {
        state.drawer.drag_to(drag.dx / width);
        if drag.phase == Phase::Up {
            state.drawer.release();
        }
    }
}

const fn drawer_of(s: &mut PhoneState) -> &mut systemprompt_ui_components::drawer::DrawerState {
    &mut s.drawer
}

/// The frame around the screen on top of the stack.
pub fn frame(c: &Ctx<'_>, s: &PhoneState) -> El {
    let screen = s.routes.top().clone();
    if screen == Screen::SignIn {
        return signin::sign_in(c, s);
    }
    let sp = &c.t.layout.space;
    let mut main = col()
        .key("main")
        .w_full()
        .h_full()
        .fill(c.t.kit.c.page)
        .child(header(c, s, &screen));
    if let Some(strip) = strip(c, connection(s, &screen)) {
        main = main.child(strip);
    }
    if let Some(words) = &s.notice {
        main = main.child(
            col().px(sp.md).child(
                InlineNotice::new("notice", words.clone())
                    .size_class(c.size)
                    .action("Dismiss", |s: &mut PhoneState| s.notice = None)
                    .build(c.t),
            ),
        );
    }
    main = main.child(
        col()
            .key("page")
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .child(page(c, s, &screen)),
    );
    if !c.size.is_compact() {
        let width = c.t.layout.row_tall * SIDEBAR_IN_ROWS;
        let sidebar = col()
            .key("sidebar")
            .w(width)
            .h_full()
            .pt(c.insets.top)
            .padding(sp.md)
            .fill(c.t.kit.c.layer_01)
            .border_sides([0.0, hairline(c.t), 0.0, 0.0], c.t.kit.c.border_base)
            .children(nav::nav(c, s));
        return row()
            .key("frame")
            .w_full()
            .h_full()
            .child(sidebar)
            .child(main.grow(1.0).w_fit());
    }
    let width = (s.viewport.0 * DRAWER_SHARE).max(1.0);
    let f = s.drawer.fraction();
    let spring = if s.drawer.is_dragging() {
        c.t.motion.press
    } else {
        c.t.motion.disclosure
    };
    let main = main.offset(f * sp.lg, sp.none).offset_motion(spring);
    let mut layer = Vec::new();
    let mut drawer = Drawer::new(DRAWER_KEY, "Navigation")
        .bind(drawer_of)
        .opener(TOGGLE_KEY)
        .width(width)
        .reduced_motion(c.reduced);
    for child in nav::nav(c, s) {
        drawer = drawer.child(child);
    }
    drawer.build(c.t, &s.drawer, &mut layer);
    let stack = col()
        .key("frame")
        .w_full()
        .h_full()
        .child(main)
        .children(layer);
    if s.drawer.is_open() {
        stack
    } else if screen.is_pushed() {
        stack.on_edge_drag(SwipeEdge::Left, sp.lg, back_drag)
    } else {
        stack.on_edge_drag(SwipeEdge::Left, sp.lg, open_drag(width))
    }
}
