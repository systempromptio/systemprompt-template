//! The sidebar, the one navigation surface on every size: New session (a
//! compact row), the search field with its filter, the project's sessions
//! grouped by day under sticky labels, and at its foot the labelled
//! destinations and the account row. It sits on the panel surface with a
//! hairline at its trailing edge, under the title bar's brand slot, which
//! carries the brand mark and the toggle. At Regular and Wide it opens and
//! closes by its width on the disclosure token, its contents held at their
//! open width and clipped; closed, they leave the tree. At Compact it is the
//! drawer's content, headed by the brand and the drawer's close, and the
//! frame places it.

mod empty;
mod extras;
mod foot;
mod new;
mod row;
mod search;
mod section;

pub use extras::{ListExtras, MoreRows};
pub use foot::{Destination, admission_reason, availability_reason};

pub(crate) use empty::{empty as empty_line, failed as failed_line};
pub(crate) use foot::destination as destination_row;

use systemprompt_screens::sidebar::{DayBucket, SidebarModel, SidebarRow};
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::surface::brand_mark;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, ScrollSpec, col, row, text};
use systemprompt_ui_components::theme::rune_kit::{ScrollBar, ScrollBarStyle, shell};
use systemprompt_ui_components::typography::TextRole;

use super::account_menu::{AccountMenu, account_with_menu};
use super::status::account;
use super::{Dispatch, FrameIntent, SizeClass, TitleBarStatus, hit_target, strings, tip};

/// What the sidebar shows beside the session list: the destinations at its
/// foot, the caller's search field and its filter, the account row's
/// instance and sync state, and `failed`: the cause when the session
/// list did not load, which replaces the list with one muted line and a
/// Retry.
pub struct SidebarParts<'a> {
    pub destinations: &'a [Destination],
    pub search: Option<El>,
    pub filter: Option<El>,
    pub status: TitleBarStatus<'a>,
    pub signed_in: bool,
    pub open: bool,
    pub failed: Option<&'a str>,
}

pub(super) use row::leaf_inset;

pub(super) const fn open_width(t: &Tokens) -> f32 {
    t.layout.sidebar_width
}

pub fn sidebar<S: 'static>(
    t: &Tokens,
    model: &SidebarModel,
    parts: SidebarParts<'_>,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    sidebar_with(t, model, parts, &ListExtras::default(), size, send)
}

pub fn sidebar_with<S: 'static>(
    t: &Tokens,
    model: &SidebarModel,
    parts: SidebarParts<'_>,
    more: &ListExtras<S>,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    drawn(t, model, parts, more, size, send, None)
}

// Why: the sidebar with the overlay layer its account menu opens into;
// the menu is drawn only here, where the popup has a layer to go to.
pub fn sidebar_layered<S: 'static>(
    t: &Tokens,
    model: &SidebarModel,
    parts: SidebarParts<'_>,
    more: &ListExtras<S>,
    size: SizeClass,
    send: Dispatch<S>,
    layer: &mut Vec<El>,
) -> El {
    drawn(t, model, parts, more, size, send, Some(layer))
}

fn drawn<S: 'static>(
    t: &Tokens,
    model: &SidebarModel,
    parts: SidebarParts<'_>,
    more: &ListExtras<S>,
    size: SizeClass,
    send: Dispatch<S>,
    layer: Option<&mut Vec<El>>,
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
        .motion(t.motion.panel)
        .clip_soft(none);
    if size.is_compact() {
        return slot
            .w_full()
            .children(content(t, model, parts, more, size, send, layer));
    }
    // Why: the hairline at the trailing edge separates the panel from the
    // main surface where the panel and the ground are close in tone.
    let slot = slot.border_sides([none, t.layout.hairline, none, none], t.kit.c.border_muted);
    if !open {
        return slot.w(none).a11y_hidden();
    }
    // Why: pinned to the leading edge at the open width, the contents are
    // cut by the closing slot rather than squeezed by it.
    let body =
        col()
            .key("sidebar-body")
            .w(width)
            .h_full()
            .pin(Some(none), Some(none), None, Some(none));
    slot.w(width)
        .child(systemprompt_ui_components::motion::still(
            body.children(content(t, model, parts, more, size, send, layer)),
        ))
}

fn content<S: 'static>(
    t: &Tokens,
    model: &SidebarModel,
    parts: SidebarParts<'_>,
    more: &ListExtras<S>,
    size: SizeClass,
    send: Dispatch<S>,
    layer: Option<&mut Vec<El>>,
) -> Vec<El> {
    let account = parts.signed_in.then(|| match (&more.account_menu, layer) {
        (Some(menu), Some(layer)) => {
            let menu = AccountMenu {
                open: menu.open,
                access: menu.access,
            };
            account_with_menu(t, size, &parts.status, menu, send, layer)
        },
        _ => account(t, size, &parts.status, send),
    });
    // Why: on a desktop window the brand and the toggle are the title bar's
    // (one row across the window); the compact drawer has no bar over it,
    // so it heads itself with the brand and its close.
    let head = size.is_compact().then(|| top(t, size, send));
    let slot = col()
        .key("session-slot")
        .w_full()
        .grow(1.0)
        .shrink()
        .min_h(t.layout.space.none)
        .child(match parts.failed {
            Some(cause) => empty::failed(t, cause, size, send),
            None => list(t, model, more, size, send),
        });
    head.into_iter()
        .chain([
            new::new_session(t, size, send),
            search::search(t, parts.search, parts.filter),
            // Why: the list's slot takes the free height whatever it holds,
            // so the destinations and the account row stay at the foot and
            // nothing moves when sessions arrive.
            slot,
            foot::foot(t, parts.destinations, account, size, send),
        ])
        .collect()
}

// Why: the compact drawer's head row: the brand mark at the leaf inset
// with the product name beside it, and the drawer's close at the trailing
// edge. It has its own key, since the bar under the drawer keeps its toggle.
fn top<S: 'static>(t: &Tokens, size: SizeClass, send: Dispatch<S>) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let hit = hit_target(t, size);
    let key = "close-drawer";
    let label = strings::CLOSE_SIDEBAR;
    let toggle = IconButtonProps::new(key, &shell::SIDEBAR, label)
        .kind(IconButtonKind::Ghost)
        .view(t, move |state: &mut S| {
            send(state, FrameIntent::ToggleSidebar)
        })
        .min_w(hit)
        .min_h(hit)
        .expanded(true)
        .focus_ring(s.xxs, -s.xxs, k.c.border_focus);
    let toggle = tip(toggle, label, &FrameIntent::ToggleSidebar);
    row()
        .key("sidebar-top")
        .w_full()
        .min_h(hit)
        .pl(leaf_inset(t))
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
        .child(toggle)
}

fn list<S: 'static>(
    t: &Tokens,
    model: &SidebarModel,
    more: &ListExtras<S>,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let rows = match model {
        SidebarModel::Empty(why) => return empty::empty(t, *why, size),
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
                let pending = more.pending_for(&session.id);
                let el = row::session(t, session, pending, size, send);
                match sections.last_mut() {
                    Some((_, list)) => list.push(el),
                    None => sections.push((DayBucket::Today, vec![el])),
                }
            },
        }
    }
    // Why: the kit's scroll area with the edge fade set on the viewport
    // itself, before the scroll bar wraps it, so rows fade into the foot's
    // hairline rather than being cut there. ScrollArea has no fade option yet.
    let s = &t.layout.space;
    let style = ScrollBarStyle::native(t.colors.scrollbar_thumb, t.colors.scrollbar_thumb_hover);
    let stale = more
        .stale
        .as_ref()
        .map(|(at, cause)| extras::stale(t, *at, cause, size));
    let last = more
        .more
        .map(|state| extras::more(t, state, more.load_more, size));
    col()
        .key("session-list")
        .label(strings::SESSION_LIST)
        .w_full()
        .grow(1.0)
        .shrink()
        .min_h(s.none)
        .scroll(ScrollSpec::default())
        .scroll_edge_fade(s.lg)
        .children(stale)
        .children(
            sections
                .into_iter()
                .map(|(day, rows)| section::section(t, size, day, rows)),
        )
        .children(last)
        .scroll_bar_styled(style)
        .role("listbox")
        .focus_group()
        .pb(s.sm)
}
