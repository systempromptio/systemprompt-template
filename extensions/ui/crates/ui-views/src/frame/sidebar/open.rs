//! The open sessions, in the order the host keeps them (the order Ctrl+Tab
//! and Ctrl+Shift+Tab walk), at the head of the sidebar: each the project's
//! letter, the title, a running dot, and a close shown on the session in
//! view and on hover or focus. Delete closes the focused one, and a
//! secondary press opens its session menu where the host wires one.

use crate::frame::strings::FrameWords;
use systemprompt_screens::store::SessionId;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::motion;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{Anim, El, Key, KeyEvent, col, el, row, text};
use systemprompt_ui_components::theme::rune_kit::glyphs as kit_glyphs;
use systemprompt_ui_components::typography::TextRole;

use super::super::badge::badge;
use super::super::session_menu::{OpenRow, SessionMenu, SessionMenuAccess, open_menu};
use super::super::titlebar::control_size;
use super::super::{Dispatch, FrameIntent, SizeClass, row_height, tip};
use super::leaf_inset;

/// One open session: its id, its title (`None` reads as untitled), the
/// project it belongs to (its first letter is the row's badge), whether a
/// run is going in it, and whether it is the session in view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenSession {
    pub id: SessionId,
    pub title: Option<String>,
    pub project: Option<String>,
    pub busy: bool,
    pub selected: bool,
}

/// The key of the open session's menu that is open, and the lens to it in
/// the host's state, as [`SessionMenu`] holds them for the other places.
#[derive(Debug)]
pub struct OpenMenu<S> {
    pub open: Option<String>,
    pub access: SessionMenuAccess<S>,
}

// Why: no section is drawn while nothing is open, so the list keeps its room.
pub(super) fn open_sessions<S: 'static>(
    t: &Tokens,
    list: &[OpenSession],
    menu: Option<&OpenMenu<S>>,
    (size, send, locale): (SizeClass, Dispatch<S>, Locale),
    mut layer: Option<&mut Vec<El>>,
) -> Option<El> {
    if list.is_empty() {
        return None;
    }
    let s = &t.layout.space;
    let others = list.len() > 1;
    let mut rows = Vec::with_capacity(list.len());
    for entry in list {
        let mut drawn = open_row(t, entry, size, send, locale);
        if let (Some(menu), Some(layer)) = (menu, layer.as_deref_mut()) {
            let menu = SessionMenu {
                open: menu.open.as_deref(),
                access: menu.access,
            };
            let row = OpenRow {
                id: &entry.id,
                drawn,
                others,
                locale,
            };
            drawn = open_menu(t, row, menu, send, layer);
        }
        rows.push(drawn);
    }
    Some(
        col()
            .key("open-sessions")
            .role("listbox")
            .label(FrameWords::OpenSessions.text(locale))
            .w_full()
            .px(s.xs)
            .pt(s.xs)
            .gap(s.xxs)
            .focus_group()
            .children(rows),
    )
}

fn open_row<S: 'static>(
    t: &Tokens,
    entry: &OpenSession,
    size: SizeClass,
    send: Dispatch<S>,
    locale: Locale,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let id = entry.id.as_ref().to_owned();
    let title = entry
        .title
        .as_deref()
        .unwrap_or_else(|| FrameWords::Untitled.text(locale));
    let mut root = row()
        .key(format!("open-{id}"))
        .role("option")
        .label(title)
        .focus_selected(entry.selected)
        .w_full()
        .min_h(row_height(t, size))
        .pl(leaf_inset(t) - s.xs)
        .pr(s.xxs)
        .gap(s.xs)
        .center_y()
        .radius(t.layout.control_radius)
        .hover_group()
        .child(badge(t, entry.project.as_deref(), size))
        .child(
            text(title.to_owned())
                .key("open-title")
                .font(TextRole::Body.style(t, size))
                .color(if entry.selected {
                    k.c.text_base
                } else {
                    k.c.text_muted
                })
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .truncate()
                .help_when_truncated(title)
                .a11y_hidden(),
        );
    if entry.busy {
        root = root.description(FrameWords::Running.text(locale)).child(
            el().key("running")
                .size(s.xs, s.xs)
                .radius(t.layout.radius_full)
                .fill(k.c.icon_muted)
                .a11y_hidden(),
        );
    }
    root = if entry.selected {
        root.fill(t.colors.interaction_selected)
    } else {
        root.hover_fill(k.c.hover)
    };
    root = root.child(close(t, &entry.id, entry.selected, send, locale));
    let pressed = entry.id.clone();
    let keyed = entry.id.clone();
    k.interactive(root.focusable(true))
        .focus_ring(s.xxs, -s.xxs, k.c.border_focus)
        .on_key(move |state: &mut S, ev: &KeyEvent, _| {
            if matches!(ev.key, Key::Delete | Key::Backspace) {
                send(state, FrameIntent::CloseSession(keyed.clone()));
                return true;
            }
            false
        })
        .on_press(move |state: &mut S| send(state, FrameIntent::SelectSession(pressed.clone())))
}

// Why: the close shows on the session in view and while the pointer or
// focus is on its row; it is not a tab stop of its own, since Delete on the
// row and the close chord do what it does.
fn close<S: 'static>(
    t: &Tokens,
    id: &SessionId,
    selected: bool,
    send: Dispatch<S>,
    locale: Locale,
) -> El {
    let target = id.clone();
    let button = IconButtonProps::new(
        format!("open-close-{}", id.as_ref()),
        &kit_glyphs::CLOSE,
        FrameWords::CloseSession.text(locale),
    )
    .kind(IconButtonKind::Ghost)
    .size(control_size(SizeClass::Regular))
    .view(t, move |state: &mut S| {
        send(state, FrameIntent::CloseSession(target.clone()));
    })
    .focusable(false)
    .hover_alone();
    // Why: a reveal by hover, focus or selection is not an entrance, so the
    // close lands at once with its row's state rather than fading in after
    // its siblings.
    let button = motion::still(if selected {
        button.opacity_motion(Anim::INSTANT)
    } else {
        button
            .group_opacity(0.0, 1.0)
            .group_motion(Anim::INSTANT, Anim::INSTANT)
            .opacity_motion(Anim::INSTANT)
    });
    tip(
        button,
        FrameWords::CloseSession.text(locale),
        &FrameIntent::CloseSession(id.clone()),
    )
}
