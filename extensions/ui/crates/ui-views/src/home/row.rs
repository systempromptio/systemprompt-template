//! One session on the Home page: the title in the regular body weight with
//! the row's flexible width and, while a run goes, the running dot. Home
//! lists one project's sessions, so the project's letter and name are not
//! repeated on every row; the hover fill and the selected fill are the nav
//! lists' own. A press opens the session in its tab; the session
//! menu opens from its trigger on hover or focus, or a secondary press.

use systemprompt_ui_components::chip::{Chip, ChipTone};
use systemprompt_ui_components::motion;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, el, row, text};
use systemprompt_ui_components::typography::TextRole;
use systemprompt_ui_screens::sidebar::{RowNotice, SessionEntry};

use super::Listing;
use crate::frame::strings::{self, FrameWords};
use crate::frame::{
    Dispatch, FrameIntent, MenuAt, MenuPlace, SessionMenu, SizeClass, menu_trigger, row_height,
    session_menu_at, toggle_menu,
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
        .child(
            motion::connected(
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
            )
            .grow(1.0),
        );
    root = marks(t, root, entry, (size, locale));
    if entry.busy {
        root = root.child(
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

// Why: what the model already holds about a session beyond its title, at
// the row's trailing edge as the sidebar's rows carry it: the mode it runs
// in and a failure in the danger tone, small chips that sit inside the row
// without raising it, and the same facts read with the title.
fn marks(t: &Tokens, root: El, entry: &SessionEntry, (size, locale): (SizeClass, Locale)) -> El {
    let mut said: Vec<String> = Vec::new();
    let mut root = root;
    if let Some(mode) = entry.mode {
        let words = strings::mode(mode.as_str());
        said.push(words.clone());
        root = root.child(chip(t, "mode", words, ChipTone::Neutral, size));
    }
    if entry.notice == Some(RowNotice::Failed) {
        let words = FrameWords::Failed.text(locale).to_owned();
        said.push(words.clone());
        root = root.child(chip(t, "row-failed", words, ChipTone::Danger, size));
    }
    if entry.busy {
        said.push(FrameWords::Running.text(locale).to_owned());
    }
    if said.is_empty() {
        root
    } else {
        root.description(said.join(", "))
    }
}

fn chip(t: &Tokens, key: &str, words: String, tone: ChipTone, size: SizeClass) -> El {
    Chip::new(key.to_owned(), words)
        .tone(tone)
        .size_class(size)
        .build(t)
        .a11y_hidden()
        .shrink()
        .min_w(t.layout.space.none)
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
