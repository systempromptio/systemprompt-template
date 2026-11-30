//! The sidebar's foot: the destinations the caller admits, in its order,
//! each with a rolling count, and the account line with the instance and its
//! live sync state. The session list scrolls under it, fading at the
//! hairline. At Compact the destinations are one row of icons with their
//! counts, so on a phone's height the foot takes two lines and the list
//! keeps the rest.

use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Icon, col, icon, row, text};
use systemprompt_ui_components::theme::rune_kit::RollingText;
use systemprompt_ui_components::typography::TextRole;

use super::super::{Dispatch, FrameIntent, SizeClass, hit_target, row_height, strings};
use super::leaf_inset;

/// One place the sidebar's foot opens: Approvals, Inbox, Schedules, Drive,
/// Brain or Settings in the product's order. A destination the session is
/// not admitted to is left out by the caller. `count` rolls when it changes.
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
        .gap(s.xs)
        .border_sides(
            [t.layout.hairline, s.none, s.none, s.none],
            k.c.border_muted,
        )
        .child(list);
    if let Some(account) = account {
        foot = foot.child(account.pl(leaf_inset(t)).pr(s.xs));
    }
    foot
}

fn destination<S: 'static>(t: &Tokens, d: &Destination, size: SizeClass, send: Dispatch<S>) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let id = d.id.clone();
    let item = row()
        .key(format!("destination-{}", d.id))
        .role("link")
        .label(d.label.clone())
        .focus_selected(d.selected)
        .min_h(row_height(t, size))
        .gap(s.xs)
        .center_y()
        .radius(k.radius.md)
        .child(icon(d.icon, t.icons.md).color(k.c.icon_muted).a11y_hidden());
    // Why: at Compact the label is the link's name only, and the tile is a
    // square touch target holding the icon and its count.
    let mut item = if size.is_compact() {
        item.min_w(hit_target(t, size)).px(s.sm).center()
    } else {
        item.w_full().pl(leaf_inset(t) - s.xs).pr(s.xs).child(
            text(d.label.clone())
                .key("label")
                .font(TextRole::Body.style(t, size))
                .color(k.c.text_base)
                .grow(1.0)
                .truncate()
                .a11y_hidden(),
        )
    };
    if d.selected {
        item = item.fill(t.colors.interaction_selected);
    }
    if let Some(n) = d.count.filter(|n| *n > 0) {
        item = item.description(n.to_string()).child(
            RollingText::new("count", n.to_string())
                .font(TextRole::Meta.style(t, size))
                .color(k.c.text_muted)
                .spring(t.motion.control)
                .build(k)
                .a11y_hidden(),
        );
    }
    k.interactive(item.focusable(true))
        .focus_ring(s.xxs, s.none, k.c.border_focus)
        .on_press(move |state: &mut S| send(state, FrameIntent::OpenDestination(id.clone())))
}
