//! One session on the Home page: the project's letter, the title in the
//! strong body weight, the project's name muted after it and, while a run
//! goes, the running dot. A press opens the session in its tab; the session
//! menu opens from its trigger on hover or focus, or a secondary press.

use systemprompt_screens::sidebar::SessionEntry;
use systemprompt_ui_components::motion;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, el, row, text};
use systemprompt_ui_components::typography::TextRole;

use crate::frame::strings::{RUNNING, UNTITLED};
use crate::frame::{
    Dispatch, FrameIntent, MenuPlace, SessionMenu, SizeClass, badge, menu_trigger, row_height,
    session_menu_at, toggle_menu,
};

#[expect(
    clippy::too_many_arguments,
    clippy::too_many_lines,
    reason = "view parameters, to bundle; one element tree or match, read top to bottom"
)]
pub(super) fn session<S: 'static>(
    t: &Tokens,
    entry: &SessionEntry,
    project: Option<&str>,
    size: SizeClass,
    send: Dispatch<S>,
    menu: Option<SessionMenu<'_, S>>,
    layer: &mut Vec<El>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let title = entry.title.as_deref().unwrap_or(UNTITLED);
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
        .child(badge(t, project, size))
        .child(motion::connected(
            t,
            text(title.to_owned())
                .key("title")
                .font(TextRole::BodyStrong.style(t, size))
                .color(k.c.text_base)
                .shrink()
                .min_w(s.none)
                .truncate()
                .help_when_truncated(title)
                .a11y_hidden(),
            "row",
            entry.id.as_ref(),
        ));
    if let Some(name) = project {
        root = root.child(
            text(name.to_owned())
                .key("project")
                .font(TextRole::Body.style(t, size))
                .color(k.c.text_muted)
                .shrink()
                .min_w(s.none)
                .truncate()
                .a11y_hidden(),
        );
    }
    root = root.child(el().grow(1.0));
    if entry.busy {
        root = root.description(RUNNING).child(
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
    if let Some(menu) = menu {
        let key = MenuPlace::Row.key(&entry.id);
        let trigger = menu_trigger(t, &key, menu, size, true);
        let access = menu.access;
        root = root
            .hover_group()
            .child(session_menu_at(
                t,
                (MenuPlace::Row, &entry.id),
                trigger,
                Vec::new(),
                menu,
                send,
                layer,
            ))
            .on_secondary_press(move |state: &mut S, _, _| toggle_menu(access(state), &key));
    }
    let id = entry.id.clone();
    k.interactive(root.focusable(true))
        .focus_ring(s.xxs, -s.xxs, k.c.border_focus)
        .on_press(move |state: &mut S| send(state, FrameIntent::SelectSession(id.clone())))
}
