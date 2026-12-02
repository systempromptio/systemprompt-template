//! The sidebar, the one navigation surface on every size: New session and
//! Home (compact rows), the open sessions, the search field with its filter,
//! the project's sessions grouped by day under sticky labels, and at its
//! foot the labelled destinations and the account row. It sits on the
//! window's material and fills the width it is given: at Regular and Wide
//! the frame's leading column under the header row, which carries the brand,
//! the app menu, the sync state and its toggle, so it has no head row of its
//! own; at Compact the drawer, headed by the brand and the drawer's close.

mod empty;
mod extras;
mod foot;
mod head;
mod new;
mod open;
mod row;
mod search;
mod section;

pub use extras::{ListExtras, MoreRows};
pub use foot::{Destination, admission_reason, availability_reason};
pub use open::{OpenMenu, OpenSession};

pub(crate) use empty::{empty as empty_line, failed as failed_line};
pub(crate) use foot::destination as destination_row;

use systemprompt_screens::sidebar::{DayBucket, SidebarModel, SidebarRow};
use systemprompt_ui_components::surface::{self, Material};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, ScrollSpec, col};
use systemprompt_ui_components::theme::rune_kit::{ScrollBar, ScrollBarStyle};

use super::account_menu::{AccountMenu, account_with_menu};
use super::status::account;
use super::{Dispatch, SizeClass, TitleBarStatus, strings};

/// What the sidebar shows beside the session list:
///
/// the destinations at its foot, the caller's search field and its filter, the
/// account row's instance and sync state, and `failed`: the cause when the
/// session list did not load, which replaces the list with one muted line and a
/// Retry.
#[expect(
    missing_debug_implementations,
    reason = "Rune elements and callbacks have no Debug"
)]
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

// Why: the theme's sidebar width: the docked column's default and the
// compact drawer's width before the window is measured.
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

#[expect(clippy::too_many_arguments, reason = "view parameters, to bundle")]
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
#[expect(clippy::too_many_arguments, reason = "view parameters, to bundle")]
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

#[expect(clippy::too_many_arguments, reason = "view parameters, to bundle")]
fn drawn<S: 'static>(
    t: &Tokens,
    model: &SidebarModel,
    parts: SidebarParts<'_>,
    more: &ListExtras<S>,
    size: SizeClass,
    send: Dispatch<S>,
    layer: Option<&mut Vec<El>>,
) -> El {
    // Why: the width is the column's or the drawer's; the column's divider
    // draws the rule at its trailing edge, and a closed column draws nothing.
    // The sidebar is chrome: it sits on the window's material, not on an
    // opaque panel fill of its own.
    let column = col()
        .key("sidebar")
        .role("navigation")
        .label(strings::SIDEBAR)
        .expanded(parts.open)
        .w_full()
        .h_full()
        .clip_soft(t.layout.space.none);
    surface::material(t, column, Material::Chrome)
        .children(content(t, model, parts, more, size, send, layer))
}

#[expect(clippy::too_many_arguments, reason = "view parameters, to bundle")]
fn content<S: 'static>(
    t: &Tokens,
    model: &SidebarModel,
    parts: SidebarParts<'_>,
    more: &ListExtras<S>,
    size: SizeClass,
    send: Dispatch<S>,
    mut layer: Option<&mut Vec<El>>,
) -> Vec<El> {
    let top = head::top(
        t,
        size,
        more.app_menu.as_ref().zip(layer.as_deref_mut()),
        send,
    );
    let open = open::open_sessions(
        t,
        &more.open,
        more.open_menu.as_ref(),
        size,
        send,
        layer.as_deref_mut(),
    );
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
    let slot = col()
        .key("session-slot")
        .w_full()
        .grow(1.0)
        .shrink()
        .min_h(t.layout.space.none)
        .child(parts.failed.map_or_else(
            || list(t, model, more, size, send),
            |cause| empty::failed(t, cause, size, send),
        ));
    top.into_iter()
        .chain([
            new::new_session(t, size, send),
            head::home(t, more.home, size, send),
        ])
        .chain(open)
        .chain([
            search::search(t, parts.search, parts.filter),
            // Why: the list's slot takes the free height whatever it holds, so
            // the destinations and the account row stay at the foot and nothing
            // moves when sessions arrive.
            slot,
            foot::foot(t, parts.destinations, account, size, send),
        ])
        .collect()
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
    let outdated = more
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
        .children(outdated)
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
