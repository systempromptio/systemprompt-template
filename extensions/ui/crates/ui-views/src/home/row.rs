//! One session on the Home page: the title in the regular body weight with
//! the row's flexible width and, while a run goes, the running dot. Home
//! lists one project's sessions, so the project's letter and name are not
//! repeated on every row; the hover fill and the selected fill are the nav
//! lists' own. A press opens the session in its tab; the session
//! menu opens from its trigger on hover or focus, or a secondary press.

use systemprompt_screens::sidebar::SessionEntry;
use systemprompt_ui_components::motion;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, el, row, text};
use systemprompt_ui_components::typography::TextRole;

use super::Listing;
use crate::frame::strings::FrameWords;
use crate::frame::{
    Dispatch, FrameIntent, MenuAt, MenuPlace, SessionMenu, SizeClass, menu_trigger,
    row_height, session_menu_at, toggle_menu,
};
use systemprompt_ui_components::locale::{Catalogue, Locale};

pub(super) fn session<S: 'static>(
    t: &Tokens,
    entry: &SessionEntry,
    at: Listing<'_, S>,
    (size, send): (SizeClass, Dispatch<S>),
    layer: &mut Vec<El>,
) -> El {
    let locale = at.locale;
    let k = &t.kit;
    let s = &t.layout.space;
    let title = entry
        .title
        .as_deref()
        .unwrap_or_else(|| FrameWords::Untitled.text(locale));
    let mut root = row()
        .key(format!("session-{}", entry.id.as_ref()))
        .role("option")
        .label(title)
        .focus_selected(entry.selected)
        .w_full()
        .min_h(row_height(t, size))
        .px(s.xs)
        .gap(s.sm)
        .center_y()
        .radius(t.layout.control_radius)
        .hover_fill(k.c.hover)
        .child(motion::connected(
            t,
            text(title.to_owned())
                .key("title")
                .font(TextRole::Body.style(t, size))
                .color(k.c.text_base)
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .truncate()
                .help_when_truncated(title)
                .a11y_hidden(),
            "row",
            entry.id.as_ref(),
        ));
    if entry.busy {
        root = root.description(FrameWords::Running.text(locale)).child(
            el().key("running")
                .size(s.xs, s.xs)
                .radius(t.layout.radius_full)
                .fill(k.c.icon_muted)
                .a11y_hidden(),
        );
    }
    if entry.selected {
        root = root.fill(t.colors.interaction_selected);
    }
    if let Some(menu) = at.menu {
        root = with_menu(t, root, (entry, menu, locale), (size, send), layer);
    }
    let id = entry.id.clone();
    k.interactive(root.focusable(true))
        .focus_ring(s.xxs, -s.xxs, k.c.border_focus)
        .on_press(move |state: &mut S| send(state, FrameIntent::SelectSession(id.clone())))
}

// Why: the row's session menu: its trigger on hover or focus, and a
// secondary press over the row opening it.
fn with_menu<S: 'static>(
    t: &Tokens,
    root: El,
    (entry, menu, locale): (&SessionEntry, SessionMenu<'_, S>, Locale),
    (size, send): (SizeClass, Dispatch<S>),
    layer: &mut Vec<El>,
) -> El {
    let key = MenuPlace::Row.key(&entry.id);
    let trigger = menu_trigger(t, &key, menu, size, (true, locale));
    let access = menu.access;
    let at = MenuAt {
        place: MenuPlace::Row,
        id: &entry.id,
        trigger,
        lead: Vec::new(),
        locale,
    };
    root.hover_group()
        .child(session_menu_at(t, at, menu, send, layer))
        .on_secondary_press(move |state: &mut S, _, _| toggle_menu(access(state), &key))
}
