//! The compact drawer's head: the brand mark and the product's name, the
//! app menu where the host wires one, and the drawer's close. On a desktop
//! window the sidebar has no head row: the brand, the app menu and the
//! sidebar's toggle are the header row's lead zone. Home under New session.

use crate::frame::strings::FrameWords;
use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::surface::brand_mark;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{Current, El, icon, row, text};
use systemprompt_ui_components::theme::rune_kit::shell;
use systemprompt_ui_components::typography::TextRole;

use super::super::app_menu::{AppMenu, app_menu};
use super::super::work::WorkIntent;
use super::super::{Dispatch, FrameIntent, SizeClass, hit_target, row_height, strings, tip};
use super::leaf_inset;

// Why: the drawer's head row: the brand mark at the leaf inset with the
// product name beside it, ending with the drawer's close, under its own key,
// since the bar under the drawer keeps its toggle. A docked sidebar sits
// under the header row, which carries all of it, so it has none.
pub(super) fn top<S: 'static>(
    t: &Tokens,
    size: SizeClass,
    menu: Option<(&AppMenu<S>, &mut Vec<El>)>,
    send: Dispatch<S>,
    locale: Locale,
) -> Option<El> {
    if !size.is_compact() {
        return None;
    }
    let k = &t.kit;
    let s = &t.layout.space;
    let hit = hit_target(t, size);
    let mut head = row()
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
        );
    if let Some((menu, layer)) = menu {
        head = head.child(app_menu(t, menu, (size, send, locale), layer));
    }
    let label = FrameWords::CloseSidebar.text(locale);
    let intent = FrameIntent::Work(WorkIntent::ToggleSidebar);
    let pressed = intent.clone();
    let close = IconButtonProps::new("close-drawer", &shell::SIDEBAR, label)
        .kind(IconButtonKind::Ghost)
        .view(t, move |state: &mut S| send(state, pressed.clone()))
        .min_w(hit)
        .min_h(hit)
        .expanded(true)
        .focus_ring(s.xxs, -s.xxs, k.c.border_focus);
    Some(head.child(tip(close, label, &intent)))
}

// Why: Home is a row like New session above it, its glyph on the session
// titles' edge, drawn selected while Home is the page.
pub(super) fn home<S: 'static>(
    t: &Tokens,
    here: bool,
    size: SizeClass,
    send: Dispatch<S>,
    locale: Locale,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let item = row()
        .key("home")
        .role("button")
        .label(FrameWords::Home.text(locale))
        .w_full()
        .min_h(row_height(t, size))
        .pl(leaf_inset(t) - s.xs)
        .pr(s.xs)
        .gap(s.xs)
        .center_y()
        .radius(t.layout.control_radius)
        .child(
            icon(&glyphs::GRID, t.icons.md)
                .color(k.c.icon_muted)
                .a11y_hidden(),
        )
        .child(
            text(FrameWords::Home.text(locale))
                .key("label")
                .font(TextRole::Body.style(t, size))
                .color(k.c.text_base)
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .truncate()
                .a11y_hidden(),
        );
    // Why: Home being the page is the current page, not an expanded
    // control; marked expanded it read as a disclosure and as the opener of
    // whatever popup lay over it.
    let item = if here {
        item.fill(t.colors.interaction_selected)
            .current(Current::Page)
    } else {
        item
    };
    let item = k
        .interactive(item.focusable(true))
        .focus_ring(s.xxs, -s.xxs, k.c.border_focus)
        .on_press(move |state: &mut S| send(state, FrameIntent::OpenHome));
    row().key("home-row").w_full().px(s.xs).child(tip(
        item,
        FrameWords::Home.text(locale),
        &FrameIntent::OpenHome,
    ))
}
