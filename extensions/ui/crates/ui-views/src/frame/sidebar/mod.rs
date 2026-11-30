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
mod foot;
mod new;
mod row;

pub use foot::{Destination, admission_reason, availability_reason};

use systemprompt_screens::sidebar::{DayBucket, SidebarModel, SidebarRow};
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::surface::brand_mark;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, ScrollSpec, Shadow, col, row, text};
use systemprompt_ui_components::theme::rune_kit::{ScrollBar, ScrollBarStyle, shell};
use systemprompt_ui_components::typography::TextRole;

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
        return slot.w_full().children(content(t, model, parts, size, send));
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
            body.children(content(t, model, parts, size, send)),
        ))
}

fn content<S: 'static>(
    t: &Tokens,
    model: &SidebarModel,
    parts: SidebarParts<'_>,
    size: SizeClass,
    send: Dispatch<S>,
) -> Vec<El> {
    let account = parts
        .signed_in
        .then(|| account(t, size, &parts.status, send));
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
            None => list(t, model, size, send),
        });
    head.into_iter()
        .chain([
            new::new_session(t, size, send),
            search(t, parts.search, parts.filter),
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
                .font(TextRole::Body.style(t, size))
                .color(k.c.text_base)
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .truncate()
                .a11y_hidden(),
        )
        .child(toggle)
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
        .pt(s.xxs)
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

fn list<S: 'static>(t: &Tokens, model: &SidebarModel, size: SizeClass, send: Dispatch<S>) -> El {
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
                let el = row::session(t, session, size, send);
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
    col()
        .key("session-list")
        .label(strings::SESSION_LIST)
        .w_full()
        .grow(1.0)
        .shrink()
        .min_h(s.none)
        .scroll(ScrollSpec::default())
        .scroll_edge_fade(s.lg)
        .children(
            sections
                .into_iter()
                .map(|(day, rows)| section(t, size, day, rows)),
        )
        .scroll_bar_styled(style)
        .role("listbox")
        .focus_group()
        .pb(s.sm)
}

fn section(t: &Tokens, size: SizeClass, day: DayBucket, rows: Vec<El>) -> El {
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
            y: t.layout.hairline,
            color: k.c.border_muted,
            ..Shadow::default()
        })
        .child(
            text(label)
                .key("label")
                .font(TextRole::Caption.style(t, size))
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
