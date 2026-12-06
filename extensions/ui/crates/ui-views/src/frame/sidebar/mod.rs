//! The sidebar, the one navigation surface on every size: New session and
//! Home (compact rows), the open sessions, the search field with its filter,
//! the project's sessions grouped by day under sticky labels, and at its
//! foot the labelled destinations and the account row. It sits on the
//! window's material and fills the width it is given: at Regular and Wide
//! the frame's leading column under the header row, which carries the brand,
//! the app menu, the sync state and its toggle, so it has no head row of its
//! own; at Compact the drawer, headed by the brand and the drawer's close.

pub mod channel;
mod empty;
mod extras;
mod foot;
mod foot_status;
mod head;
mod nav;
mod new;
mod open;
pub mod projects;
mod row;
mod search;
mod section;

pub use extras::{ListExtras, MoreRows};
pub use foot::{
    Destination, MoreDestinations, admission_reason, admission_reason_in, availability_reason,
    availability_reason_in,
};
pub use foot_status::{AccountTrouble, CHANNEL_TAG_KEY, FOOT_STATUS_KEY, FootStatus, pressable};
pub use open::{OpenMenu, OpenSession};

pub(crate) use empty::{empty as empty_line, failed as failed_line};
pub(crate) use foot::destination as destination_row;

use crate::frame::strings::FrameWords;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::surface::{self, Material};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, ScrollSpec, col};
use systemprompt_ui_components::theme::rune_kit::{ScrollBar, ScrollBarStyle};
use systemprompt_ui_screens::sidebar::{DayBucket, SidebarModel, SidebarRow};

use super::account_menu::{AccountMenu, account_with_menu};
use super::status::account;
use super::{Dispatch, SizeClass, TitleBarStatus, row_height};

// Why: the fewest whole session rows the list keeps however short the window.
const MIN_ROWS: f32 = 3.0;

// Why: the list's least height: a day label, three whole rows, and the edge
// fade under them, so a row the edge cuts is always the one inside the fade
// and never the only row that shows.
pub(super) fn list_floor(t: &Tokens, size: SizeClass) -> f32 {
    let row = row_height(t, size);
    section::label_height(t, size) + row.mul_add(MIN_ROWS, row)
}

systemprompt_ui_components::opaque_debug!(SidebarParts<'_>);

/// What the sidebar shows beside the session list:
///
/// the destinations at its foot, the caller's search field and its filter, the
/// account row's instance and sync state, and `failed`: the cause when the
/// session list did not load, which replaces the list with one muted line and a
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
    sidebar_with(t, (model, parts), &ListExtras::default(), size, send)
}

pub fn sidebar_with<S: 'static>(
    t: &Tokens,
    shown: (&SidebarModel, SidebarParts<'_>),
    more: &ListExtras<S>,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    drawn(t, shown, more, (size, send), (None, None))
}

// Why: the sidebar with the overlay layer its account menu opens into;
// the menu is drawn only here, where the popup has a layer to go to.
pub fn sidebar_layered<S: 'static>(
    t: &Tokens,
    shown: (&SidebarModel, SidebarParts<'_>),
    more: &ListExtras<S>,
    (size, send): (SizeClass, Dispatch<S>),
    layer: &mut Vec<El>,
) -> El {
    drawn(t, shown, more, (size, send), (Some(layer), None))
}

// Why: as [`sidebar_layered`], with the foot's status line (the release
// track's tag and the status pill) under the account row.
pub fn sidebar_layered_status<S: 'static>(
    t: &Tokens,
    shown: (&SidebarModel, SidebarParts<'_>),
    more: &ListExtras<S>,
    (size, send): (SizeClass, Dispatch<S>),
    (layer, status): (&mut Vec<El>, &FootStatus<S>),
) -> El {
    let line = foot_status::foot_status(t, status, size, shown.1.status.locale);
    drawn(t, shown, more, (size, send), (Some(layer), line))
}

fn drawn<S: 'static>(
    t: &Tokens,
    shown: (&SidebarModel, SidebarParts<'_>),
    more: &ListExtras<S>,
    at: (SizeClass, Dispatch<S>),
    layer: (Option<&mut Vec<El>>, Option<El>),
) -> El {
    let open = shown.1.open;
    let locale = shown.1.status.locale;
    // Why: the width is the column's or the drawer's; the column's divider
    // draws the rule at its trailing edge, and a closed column draws nothing.
    // The sidebar is chrome: it sits on the window's material, not on an
    // opaque panel fill of its own.
    let column = col()
        .key("sidebar")
        .role("navigation")
        .label(FrameWords::Sidebar.text(locale))
        .expanded(open)
        .w_full()
        .h_full()
        .clip_soft(t.layout.space.none);
    surface::material(t, column, Material::Chrome).children(content(t, shown, more, at, layer))
}

fn content<S: 'static>(
    t: &Tokens,
    (model, parts): (&SidebarModel, SidebarParts<'_>),
    more: &ListExtras<S>,
    (size, send): (SizeClass, Dispatch<S>),
    (mut layer, line): (Option<&mut Vec<El>>, Option<El>),
) -> Vec<El> {
    let locale = parts.status.locale;
    let top = head::top(
        t,
        size,
        more.app_menu.as_ref().zip(layer.as_deref_mut()),
        send,
        locale,
    );
    let open = open::open_sessions(
        t,
        &more.open,
        more.open_menu.as_ref(),
        (size, send, locale),
        layer.as_deref_mut(),
    );
    let more_row = more
        .more_destinations
        .as_ref()
        .zip(layer.as_deref_mut())
        .and_then(|(m, layer)| foot::more(t, m, (size, send), locale, layer));
    let account = parts.signed_in.then(|| match (&more.account_menu, layer) {
        (Some(menu), Some(layer)) => {
            let menu = AccountMenu {
                open: menu.open,
                access: menu.access,
            };
            account_with_menu(t, &parts.status, menu, (size, send), layer)
        },
        _ => account(t, size, &parts.status, send),
    });
    let slot = col()
        .key("session-slot")
        .w_full()
        .grow(1.0)
        .shrink()
        .min_h(list_floor(t, size))
        .clip_soft(t.layout.space.none)
        .child(parts.failed.map_or_else(
            || list(t, model, more, (size, send), locale),
            |cause| empty::failed(t, cause, size, send, locale),
        ));
    // Why: the open sessions and the list's slot are one middle region. The
    // slot takes the free height whatever it holds, so the destinations and
    // the account row stay at the foot and nothing moves when sessions
    // arrive; when the window is too short for the slot's floor, the middle
    // scrolls as one while the top block and the foot stay pinned.
    let middle = col()
        .key("sidebar-middle")
        .w_full()
        .grow(1.0)
        .shrink()
        .min_h(t.layout.space.none)
        .scroll(ScrollSpec::default())
        .children(open)
        .child(slot)
        .scroll_bar_styled(bar_style(t));
    top.into_iter()
        .chain([
            new::new_session(t, size, send, locale),
            head::home(t, more.home, size, send, locale),
            search::search(t, parts.search, parts.filter, locale),
            middle,
            foot::foot(
                t,
                parts.destinations,
                (account, line, more_row),
                (size, send),
                locale,
            ),
        ])
        .collect()
}

// Why: the bar lies over the region's own end edge, inside the sidebar,
// rather than in a gutter beside it, which the sidebar's edge would clip.
fn bar_style(t: &Tokens) -> ScrollBarStyle {
    ScrollBarStyle::native(t.colors.scrollbar_thumb, t.colors.scrollbar_thumb_hover).inside()
}

fn list<S: 'static>(
    t: &Tokens,
    model: &SidebarModel,
    more: &ListExtras<S>,
    (size, send): (SizeClass, Dispatch<S>),
    locale: Locale,
) -> El {
    let rows = match model {
        SidebarModel::Empty(why) => return empty::empty(t, *why, size, locale),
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
                let el = row::session(t, session, pending, (size, send), locale);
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
    // The fade is one row high, with no padding under the last row, so a
    // row the edge cuts lies wholly inside the fade and never reads as a
    // hard slice through its glyphs.
    let s = &t.layout.space;
    let outdated = more
        .stale
        .as_ref()
        .map(|(at, cause)| extras::stale(t, *at, cause, size));
    let last = more
        .more
        .map(|state| extras::more(t, state, more.load_more, size, locale));
    col()
        .key("session-list")
        .label(FrameWords::SessionList.text(locale))
        .w_full()
        .grow(1.0)
        .shrink()
        .min_h(s.none)
        .scroll(ScrollSpec::default())
        .scroll_edge_fade(super::status_pill::foot_fade(t))
        .children(outdated)
        .children(
            sections
                .into_iter()
                .map(|(day, rows)| section::section(t, size, day, rows, locale)),
        )
        .children(last)
        .scroll_bar_styled(bar_style(t))
        .role("listbox")
        .focus_group()
}
