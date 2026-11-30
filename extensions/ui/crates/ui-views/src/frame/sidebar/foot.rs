//! The sidebar's foot: the destinations the caller admits, in its order,
//! each an icon and its name in the muted ink (a dot marks one with
//! something waiting), and under them the account row of icon buttons. At
//! Compact the destinations are one row of icons, so on a phone's height
//! the foot takes two lines and the list keeps the rest.

use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Icon, col, el, icon, row, text};
use systemprompt_ui_components::typography::TextRole;

use super::super::{Dispatch, FrameIntent, SizeClass, hit_target, row_height, strings};
use super::leaf_inset;

/// One place the sidebar's foot opens: Approvals, Inbox, Schedules, Drive,
/// Brain or Settings in the product's order. The caller lists only the
/// destinations the instance admits and the build has a screen for.
/// `count` is what waits there (pending approvals, unread messages): a
/// dot in the row and a figure in its name and tooltip, never in chrome.
#[derive(Debug, Clone)]
pub struct Destination {
    pub id: String,
    pub label: String,
    pub icon: &'static Icon,
    pub count: Option<u64>,
    pub selected: bool,
}

pub(super) fn foot<S: 'static>(
    t: &Tokens,
    destinations: &[Destination],
    account: Option<El>,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let list = if size.is_compact() {
        row().justify_between()
    } else {
        col()
    };
    let list = list
        .key("destinations")
        .role("list")
        .label(strings::DESTINATIONS)
        .w_full()
        .px(s.xs)
        .focus_group()
        .children(destinations.iter().map(|d| destination(t, d, size, send)));
    let mut foot = col()
        .key("sidebar-foot")
        .w_full()
        .pt(s.xs)
        .pb(s.xs)
        .gap(s.xxs)
        .border_sides(
            [t.layout.hairline, s.none, s.none, s.none],
            k.c.border_muted,
        )
        .child(list);
    if let Some(account) = account {
        foot = foot.child(account.px(s.xs));
    }
    foot
}

fn destination<S: 'static>(t: &Tokens, d: &Destination, size: SizeClass, send: Dispatch<S>) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let id = d.id.clone();
    let waiting = d.count.filter(|n| *n > 0);
    let name = waiting.map_or_else(|| d.label.clone(), |n| strings::count(&d.label, n));
    let ink = if d.selected {
        k.c.text_base
    } else {
        k.c.text_muted
    };
    let item = row()
        .key(format!("destination-{}", d.id))
        .role("link")
        .label(name.clone())
        .focus_selected(d.selected)
        .min_h(row_height(t, size))
        .gap(s.xs)
        .center_y()
        .radius(k.radius.md)
        .hover_fill(k.c.hover)
        .child(icon(d.icon, t.icons.md).color(k.c.icon_muted).a11y_hidden());
    // Why: at Compact the tile is a square touch target holding the icon,
    // and the name is the link's and the tooltip's.
    let mut item = if size.is_compact() {
        item.min_w(hit_target(t, size)).px(s.sm).center().help(name)
    } else {
        item.w_full().pl(leaf_inset(t) - s.xs).pr(s.xs).child(
            text(d.label.clone())
                .key("label")
                .font(TextRole::Body.style(t, size))
                .color(ink)
                .grow(1.0)
                .truncate()
                .a11y_hidden(),
        )
    };
    if d.selected {
        item = item.fill(t.colors.interaction_selected);
    }
    if waiting.is_some() {
        item = item.child(
            el().key("waiting")
                .size(s.xs, s.xs)
                .radius(t.layout.radius_full)
                .fill(k.c.icon_accent)
                .a11y_hidden(),
        );
    }
    k.interactive(item.focusable(true))
        .focus_ring(s.xxs, s.none, k.c.border_focus)
        .on_press(move |state: &mut S| send(state, FrameIntent::OpenDestination(id.clone())))
}
