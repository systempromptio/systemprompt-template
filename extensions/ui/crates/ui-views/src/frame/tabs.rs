//! The tab strip, the one title-bar row of a desktop window with tabs: the
//! app menu, Home, one tab per open session (the project's letter, the
//! title, a running dot, and a close shown on the open tab and on hover),
//! New session, the empty space that moves the window, and at the trailing
//! edge the project switcher, the palette and the details toggle where
//! offered, then the inbox (with its unread dot, where the instance admits
//! it) beside the sync dot. Tabs share the row evenly and truncate; the open
//! one sits on the selection fill at the control radius. A secondary press on a
//! tab opens its session menu where the host wires one. Compact keeps the
//! title bar and the drawer.

use systemprompt_screens::store::SessionId;
use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, el, row};
use systemprompt_ui_components::theme::rune_kit::glyphs as kit_glyphs;

use systemprompt_ui_components::motion;
use systemprompt_ui_components::surface::{self, Material};

use super::app_menu::menus;
use super::commands::{INBOX_ID, destination_key};
use super::menubar::MenuBarModel;
use super::menubar_view::MenuBarAccess;
use super::session_menu::{SessionMenu, tab_menu};
use super::status::{retry, status_button};
use super::tab::{TAB_MIN_ROWS, tab};
use super::tab_tools::tab_tools;
use super::titlebar::{control_size, sized};
use super::{
    AppMenuExtras, Destination, Dispatch, FrameIntent, SizeClass, TitleBarStatus, strings, tip,
    title_bar_height,
};
use crate::composer::INPUT_KEY;


/// One open session's tab: its id, its title (`None` reads as untitled),
/// the project it belongs to (its first letter is the tab's badge) and
/// whether a run is going in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabEntry {
    pub id: SessionId,
    pub title: Option<String>,
    pub project: Option<String>,
    pub busy: bool,
}

/// How the strip reaches the app menu's open state in the host's state.
pub type MenuAccess<S> = fn(&mut S) -> &mut bool;

/// The menu bar as the strip carries it: its titles right after the app
/// menu where `titles` (a Wide window), otherwise its menus cascading
/// from the app menu. `open` is the open menu's key, reached through
/// `access`.
pub struct StripMenuBar<'a, S> {
    pub model: &'a MenuBarModel,
    pub open: Option<&'a str>,
    pub access: MenuBarAccess<S>,
    pub titles: bool,
}

/// What the strip shows: the open `tabs` in order, the `selected` one,
/// `home` while Home is the page, the app menu's openness and its lens,
/// the `destinations` the menu lists, and the bar's `status` (the sync dot,
/// the window's own buttons at the leading edge, the project switcher),
/// what the app menu adds, and the menu bar where the host draws one.
pub struct TabStrip<'a, S> {
    pub tabs: &'a [TabEntry],
    pub selected: Option<&'a SessionId>,
    pub home: bool,
    pub menu_open: bool,
    pub menu: MenuAccess<S>,
    pub destinations: &'a [Destination],
    pub status: TitleBarStatus<'a>,
    pub signed_in: bool,
    pub session_menu: Option<SessionMenu<'a, S>>,
    pub app_menu: AppMenuExtras,
    pub menu_bar: Option<StripMenuBar<'a, S>>,
}

// Why: the strip's overlays (the app menu's list) go to `layer`, which the
// host draws over the window.
pub fn tab_strip<S: 'static>(
    t: &Tokens,
    strip: &TabStrip<'_, S>,
    size: SizeClass,
    send: Dispatch<S>,
    layer: &mut Vec<El>,
) -> El {
    let s = &t.layout.space;
    let lead = if strip.status.window_controls > s.none {
        strip.status.window_controls
    } else {
        s.xs
    };
    // Why: Fluent's tab motion (section 4.1): the strip's layout moves on the
    // layout spring, so closing a tab slides the ones after it in, and each
    // tab fades in and out in its own slot while what it holds lands at once.
    let list = motion::moving(row())
        .motion(t.motion.layout)
        .key("tabs")
        .role("tablist")
        .label(strings::TABS)
        .shrink()
        .min_w(s.none)
        .gap(s.xxs)
        .center_y()
        .focus_group()
        .children(tab_slots(t, strip, size, send, layer));
    let mut bar = row()
        .key("titlebar")
        .role("banner")
        .label(strings::TITLE_BAR)
        .w_full()
        .h(title_bar_height(t))
        .pr(s.xs)
        .gap(s.xxs)
        .center_y()
        .window_drag()
        .child(
            el().key("window-controls")
                .role("group")
                .label(strings::WINDOW_CONTROLS)
                .w(lead)
                .a11y_hidden(),
        )
        .children(menus(t, strip, size, send, layer))
        .child(home(t, strip.home, size, send))
        .child(list)
        .child(new_session(t, size, send))
        .child(el().key("spacer").grow(1.0))
        .children(tab_tools(t, &strip.status, size, send));
    if strip.signed_in
        && let Some(inbox) = strip
            .destinations
            .iter()
            .find(|d| d.id == INBOX_ID && d.unavailable.is_none())
    {
        bar = bar.child(inbox_button(t, inbox, size, send));
    }
    if let Some(sync) = strip.status.sync
        && strip.signed_in
    {
        bar = bar
            .child(status_button(
                t,
                sync,
                strip.status.status_open,
                false,
                size,
                send,
            ))
            .children(retry(t, sync, strip.status.key_review, size, send));
    }
    // Why: the strip is the title bar and sits on the window's material
    // (Mica Alt), as Terminal's and Settings' do (N5).
    surface::material(t, bar, Material::Chrome)
}

// Why: each tab in its slot; where the host wires the session menu the tab
// is its anchor, opened by a secondary press.
fn tab_slots<S: 'static>(
    t: &Tokens,
    strip: &TabStrip<'_, S>,
    size: SizeClass,
    send: Dispatch<S>,
    layer: &mut Vec<El>,
) -> Vec<El> {
    let min = t.layout.row * TAB_MIN_ROWS;
    let others = strip.tabs.len() > 1;
    // Why: while Home or a destination's page shows, no session tab is the
    // page, so none is drawn as selected.
    let elsewhere = strip.home || strip.destinations.iter().any(|d| d.selected);
    let mut slots = Vec::with_capacity(strip.tabs.len());
    for entry in strip.tabs {
        let selected = strip.selected == Some(&entry.id) && !elsewhere;
        let mut drawn = tab(t, entry, selected, size, send);
        if let Some(menu) = strip.session_menu {
            drawn = tab_menu(t, &entry.id, drawn, others, menu, send, layer)
                .shrink()
                .min_w(min);
        }
        let slot = row()
            .key(format!("tab-slot-{}", entry.id.as_ref()))
            .shrink()
            .min_w(min)
            .child(motion::still(drawn));
        slots.push(motion::overlay(t, slot));
    }
    slots
}

fn home<S: 'static>(t: &Tokens, open: bool, size: SizeClass, send: Dispatch<S>) -> El {
    let button = IconButtonProps::new("home", &glyphs::GRID, strings::HOME)
        .kind(IconButtonKind::Ghost)
        .size(control_size(size))
        .expanded(open)
        .view(t, move |state: &mut S| send(state, FrameIntent::OpenHome));
    tip(
        sized(button, t, size),
        strings::HOME,
        &FrameIntent::OpenHome,
    )
}

// Why: the inbox at the strip's trailing end (NF-27): its unread count in
// its name and the accent dot while something is unread, as the sidebar's
// foot shows them; pressed, it opens the inbox's page.
fn inbox_button<S: 'static>(
    t: &Tokens,
    inbox: &Destination,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let s = &t.layout.space;
    let unread = inbox.count.filter(|n| *n > 0);
    let name = unread.map_or_else(|| inbox.label.clone(), |n| strings::count(&inbox.label, n));
    let id = inbox.id.clone();
    let button = IconButtonProps::new("inbox-button", &glyphs::INBOX, name.clone())
        .kind(IconButtonKind::Ghost)
        .size(control_size(size))
        .expanded(inbox.selected)
        .view(t, move |state: &mut S| {
            send(state, FrameIntent::OpenDestination(id.clone()))
        });
    let mut slot = row().key("inbox-slot").center_y().child(crate::look::tip(
        sized(button, t, size),
        &name,
        destination_key(INBOX_ID),
    ));
    if unread.is_some() {
        slot = slot.child(
            el().key("unread")
                .size(s.xs, s.xs)
                .radius(t.layout.radius_full)
                .fill(t.kit.c.icon_accent)
                .a11y_hidden(),
        );
    }
    slot
}

fn new_session<S: 'static>(t: &Tokens, size: SizeClass, send: Dispatch<S>) -> El {
    let button = IconButtonProps::new("new-session", &kit_glyphs::PLUS, strings::NEW_SESSION)
        .kind(IconButtonKind::Ghost)
        .size(control_size(size))
        .view(t, move |state: &mut S| send(state, FrameIntent::NewSession))
        .on_press_tx(move |state: &mut S, tx| {
            send(state, FrameIntent::NewSession);
            // Why: a new session is for typing in; its composer takes focus.
            let ring = tx.focus_visible();
            tx.focus_when_shown(INPUT_KEY, ring);
        });
    tip(
        sized(button, t, size),
        strings::NEW_SESSION,
        &FrameIntent::NewSession,
    )
}
