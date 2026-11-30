//! The sidebar, the one navigation surface on every size: the brand mark
//! and its toggle, New session (the primary action), the search field with
//! its filter, the project's sessions grouped by day under sticky labels,
//! and at its foot the destinations and the account line. It sits on the
//! panel surface with a hairline at its trailing edge. At Regular and Wide
//! it collapses to nothing on the disclosure token timed for its width while
//! its contents keep their open width, clipped and fading; once closed they
//! leave the tree. At Compact it is the drawer's content, and the frame
//! places and moves it.

mod empty;
mod foot;
mod row;

pub use foot::Destination;

use systemprompt_harness::client::screen::sidebar::{DayBucket, SidebarModel, SidebarRow};
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::layout::hairline;
use systemprompt_ui_components::scroll::ScrollArea;
use systemprompt_ui_components::surface::brand_mark;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Shadow, col, row, text};
use systemprompt_ui_components::theme::rune_kit::shell;

use super::motion::over_travel;
use super::status::account;
use super::{Dispatch, FrameIntent, SizeClass, TitleBarStatus, strings};

/// What the sidebar shows beside the session list: the destinations at its
/// foot, the caller's search field and its filter, and the account line's
/// instance and sync state (whose `window_controls` also clears the window's
/// own buttons in the top row).
pub struct SidebarParts<'a> {
    pub destinations: &'a [Destination],
    pub search: Option<El>,
    pub filter: Option<El>,
    pub status: TitleBarStatus<'a>,
    pub signed_in: bool,
    pub open: bool,
}

pub(super) use row::leaf_inset;

// Why: the sidebar's open width in rows of the theme's tall row height; the
// theme names no sidebar width yet, and 7 tall rows is the width the desktop
// shell draws today.
const OPEN_WIDTH_IN_ROWS: f32 = 7.0;

pub(super) fn open_width(t: &Tokens) -> f32 {
    t.layout.row_tall * OPEN_WIDTH_IN_ROWS
}

pub fn sidebar<S: 'static>(
    t: &Tokens,
    model: &SidebarModel,
    parts: SidebarParts<'_>,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let open = parts.open;
    let none = t.layout.space.none;
    let width = open_width(t);
    let slot = col()
        .key("sidebar")
        .role("navigation")
        .label(strings::SIDEBAR)
        .expanded(open)
        .h_full()
        .fill(t.kit.c.layer_01)
        .motion(over_travel(t, t.motion.disclosure, width))
        .clip_soft(none);
    if size.is_compact() {
        return slot.w_full().children(content(t, model, parts, size, send));
    }
    // Why: the hairline at the trailing edge separates the panel from the
    // main surface where the panel and the ground are close in tone.
    let slot = slot.border_sides([none, hairline(t), none, none], t.kit.c.border_muted);
    if !open {
        return slot.w(none).a11y_hidden();
    }
    // Why: pinned to the leading edge at the open width, the contents are
    // cut by the closing slot rather than squeezed by it.
    let body = col()
        .key("sidebar-body")
        .w(width)
        .h_full()
        .pin(Some(none), Some(none), None, Some(none))
        .opacity_motion(t.motion.disclosure);
    slot.w(width)
        .child(body.children(content(t, model, parts, size, send)))
}

fn content<S: 'static>(
    t: &Tokens,
    model: &SidebarModel,
    parts: SidebarParts<'_>,
    size: SizeClass,
    send: Dispatch<S>,
) -> [El; 6] {
    let account = parts.signed_in.then(|| account(t, &parts.status, send));
    [
        top(t, &parts.status, size, send),
        new_session(t, size, send),
        search(t, parts.search, parts.filter),
        heading(t),
        list(t, model, size, send),
        foot::foot(t, parts.destinations, account, size, send),
    ]
}

// Why: the top row clears the window's own buttons, then the brand mark,
// and the toggle that hides the sidebar at the trailing edge.
fn top<S: 'static>(
    t: &Tokens,
    status: &TitleBarStatus<'_>,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let s = &t.layout.space;
    let hit = size.hit_target(t);
    let label = if size.is_compact() {
        strings::CLOSE_SIDEBAR
    } else {
        strings::HIDE_SIDEBAR
    };
    // Why: one toggle-sidebar is in the tree at a time: here while the
    // sidebar shows, in the bar while it does not. The drawer's own close
    // has its own key, since the bar under the drawer keeps its toggle.
    let key = if size.is_compact() {
        "close-drawer"
    } else {
        "toggle-sidebar"
    };
    let toggle = IconButtonProps::new(key, &shell::SIDEBAR, label)
        .kind(IconButtonKind::Ghost)
        .view(t, move |state: &mut S| {
            send(state, FrameIntent::ToggleSidebar)
        })
        .min_w(hit)
        .min_h(hit)
        .expanded(true);
    row()
        .key("sidebar-top")
        .w_full()
        .min_h(t.layout.row_tall.max(hit))
        .pl(status.window_controls.max(leaf_inset(t)))
        .pr(s.xs)
        .gap(s.xs)
        .center_y()
        .child(brand_mark(t, "brand-mark", t.icons.lg))
        .child(col().grow(1.0))
        .child(toggle)
}

fn new_session<S: 'static>(t: &Tokens, size: SizeClass, send: Dispatch<S>) -> El {
    let s = &t.layout.space;
    let button = ButtonProps::new("new-session", strings::NEW_SESSION)
        .kind(ButtonKind::Primary)
        .view(t, move |state: &mut S| send(state, FrameIntent::NewSession))
        .w_full()
        .min_h(size.hit_target(t));
    row()
        .key("new-session-row")
        .w_full()
        .px(s.xs)
        .pb(s.xs)
        .child(button)
}

// Why: the field and its filter are the caller's (their state is the
// host's); the sidebar only places them.
fn search(t: &Tokens, field: Option<El>, filter: Option<El>) -> El {
    let s = &t.layout.space;
    let mut slot = row()
        .key("search")
        .role("search")
        .label(strings::SEARCH)
        .w_full()
        .px(s.xs)
        .gap(s.xs)
        .center_y();
    if let Some(field) = field {
        slot = slot.child(
            col()
                .key("search-field")
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .child(field),
        );
    }
    if let Some(filter) = filter {
        slot = slot.child(filter);
    }
    slot
}

fn heading(t: &Tokens) -> El {
    let k = &t.kit;
    let font = k.ty.small_medium;
    row()
        .key("sessions-heading")
        .w_full()
        .pt(t.layout.space.sm)
        .pl(leaf_inset(t))
        .child(
            text(strings::SESSIONS)
                .key("title")
                .role("heading")
                .level(2)
                .label(strings::SESSIONS)
                .font(font)
                .color(k.c.text_muted)
                .truncate(),
        )
}

fn list<S: 'static>(t: &Tokens, model: &SidebarModel, size: SizeClass, send: Dispatch<S>) -> El {
    let rows = match model {
        SidebarModel::Empty(why) => return empty::empty(t, *why, size, send),
        SidebarModel::Rows(rows) => rows,
    };
    // Why: each day is one section holding its label and its rows, so the
    // label sticks while its rows scroll under it and the next day's label
    // pushes it out.
    let mut sections: Vec<(DayBucket, Vec<El>)> = Vec::new();
    for entry in rows {
        match entry {
            SidebarRow::Header(day) => sections.push((*day, Vec::new())),
            SidebarRow::Session(session) => {
                let el = row::session(t, session, size, send);
                match sections.last_mut() {
                    Some((_, list)) => list.push(el),
                    None => sections.push((DayBucket::Today, vec![el])),
                }
            },
        }
    }
    ScrollArea::new("session-list")
        .label(strings::SESSION_LIST)
        .children(
            sections
                .into_iter()
                .map(|(day, rows)| section(t, day, rows)),
        )
        .build(t)
        .role("listbox")
        .focus_group()
        .pb(t.layout.space.sm)
}

fn section(t: &Tokens, day: DayBucket, rows: Vec<El>) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let label = strings::day(day);
    let header = row()
        .key(format!("day-{day:?}"))
        .role("heading")
        .level(3)
        .label(label)
        .w_full()
        .pl(leaf_inset(t))
        .pt(s.sm)
        .pb(s.xxs)
        .fill(k.c.layer_01)
        .sticky_top(s.none)
        .stuck_shadow(Shadow {
            y: hairline(t),
            color: k.c.border_muted,
            ..Shadow::default()
        })
        .child(
            text(label)
                .key("label")
                .font(k.ty.text_xsmall_medium)
                .color(k.c.text_muted)
                .truncate()
                .a11y_hidden(),
        );
    // Why: the label spans the panel so its fill covers rows scrolling under
    // it; the rows sit in from the panel's edges so their fills read as
    // pills on the panel.
    col()
        .key(format!("section-{day:?}"))
        .w_full()
        .child(header)
        .child(col().key("rows").w_full().px(s.xs).children(rows))
}
