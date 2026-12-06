//! The project list drawn: its heading, then the read's state or the
//! projects in the kit's drag list (the drop indicator, the move menu and
//! Alt with an arrow come with it), then the sessions in no project.

use systemprompt_ui_components::drag_list::{DragItem, DragList, DragState};
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::{glyphs, typography};

use super::strings::ProjectWords as W;
use super::{ProjectLoad, ProjectOrder, ProjectOrderIntent, SidebarProject};

pub const PROJECT_LIST_KEY: &str = "sidebar-projects";

/// The host's lens onto the list's drag, its reorder and its handler.
#[derive(Debug)]
pub struct ProjectHost<S> {
    pub drag: fn(&mut S) -> &mut DragState,
    pub moved: fn(&mut S, usize, usize),
    pub send: fn(&mut S, ProjectOrderIntent),
    pub pressed: fn(&mut S, usize),
}

impl<S> Clone for ProjectHost<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for ProjectHost<S> {}

#[must_use]
pub fn project_list<S: 'static>(
    t: &Tokens,
    state: &ProjectOrder,
    size: SizeClass,
    host: ProjectHost<S>,
    layer: &mut Vec<El>,
) -> El {
    let l = state.locale;
    let heading = typography::caption(t, size, W::Heading.text(l))
        .key("sidebar-projects-heading")
        .role("heading")
        .level(3)
        .label(W::Heading.text(l))
        .grow(1.0)
        .shrink()
        .min_w(t.layout.space.none);
    let send = host.send;
    let add = IconButtonProps::new("projects-add", &glyphs::FOLDER_PLUS, W::Add.text(l))
        .kind(IconButtonKind::Ghost)
        .view(t, move |s: &mut S| send(s, ProjectOrderIntent::Add));
    let hit = crate::look::hit(t, size);
    let add = if size.is_compact() {
        add.min_w(hit).min_h(hit)
    } else {
        add
    };
    let inset = super::super::leaf_inset(t) - t.layout.space.xs;
    let heading = row()
        .key("projects-heading-row")
        .w_full()
        .pl(inset)
        .center_y()
        .gap(t.layout.space.xs)
        .child(heading)
        .child(add);
    let body = match &state.load {
        ProjectLoad::Loading => quiet(t, "projects-loading", W::Loading.text(l), size).busy(true),
        ProjectLoad::Refused => quiet(t, "projects-refused", W::Refused.text(l), size),
        ProjectLoad::Failed(cause) => {
            let words = W::Failed.say(l, &[("cause", cause.as_str())]);
            failed(t, (&words, "projects-failed"), (size, l), host.send)
        },
        ProjectLoad::Offline if state.projects.is_empty() => failed(
            t,
            (W::Offline.text(l), "projects-offline"),
            (size, l),
            host.send,
        ),
        ProjectLoad::Ready if state.projects.is_empty() && state.other.is_none() => {
            quiet(t, "projects-empty", W::Empty.text(l), size)
        },
        ProjectLoad::Ready | ProjectLoad::Offline => listed(t, state, size, host, layer),
    };
    col()
        .key(PROJECT_LIST_KEY)
        .role("group")
        .label(W::Heading.text(l))
        .w_full()
        .gap(t.layout.space.xxs)
        .child(heading)
        .child(body)
}

fn listed<S: 'static>(
    t: &Tokens,
    state: &ProjectOrder,
    size: SizeClass,
    host: ProjectHost<S>,
    layer: &mut Vec<El>,
) -> El {
    let l = state.locale;
    let mut list = DragList::new("project-order", W::Heading.text(l), host.drag, host.moved)
        .locale(l)
        .size_class(size)
        .reduced_motion(state.reduced_motion)
        .pressed(host.pressed);
    for project in &state.projects {
        let label = row_label(l, &project.name, project.sessions);
        list = list.item(DragItem {
            id: project.id.as_ref().to_owned(),
            label,
            body: project_row(t, state, project, size),
        });
    }
    let mut out = col().key("project-rows").w_full();
    if !state.projects.is_empty() {
        out = out.child(list.build(t, &state.drag, layer));
    }
    if let Some(count) = state.other {
        out = out.child(other_row(t, l, count, (size, host.send)));
    }
    out = out.child(add_row(t, l, (size, host.send)));
    if state.load == ProjectLoad::Offline {
        out = out.child(quiet(t, "projects-offline", W::Offline.text(l), size));
    }
    out
}

fn row_label(l: Locale, name: &str, count: usize) -> String {
    let count = count.to_string();
    W::Row.say(l, &[("name", name), ("count", count.as_str())])
}

fn line(
    t: &Tokens,
    (key, name, count): (String, &str, usize),
    size: SizeClass,
    chosen: bool,
) -> El {
    let name = if chosen {
        typography::body_strong(t, size, name.to_owned())
    } else {
        typography::body(t, size, name.to_owned())
    };
    let s = &t.layout.space;
    let root = row()
        .key(key)
        .w_full()
        .min_h(size.rows(t).row)
        .pl(super::super::leaf_inset(t) - s.xs)
        .pr(s.xs)
        .gap(s.xs)
        .center_y()
        .radius(t.layout.control_radius)
        .focus_selected(chosen);
    // Why: the chosen project carries the sidebar's one selection ground.
    let root = if chosen {
        root.fill(t.colors.interaction_selected)
    } else {
        root
    };
    root.child(
        name.truncate()
            .grow(1.0)
            .shrink()
            .min_w(t.layout.space.none)
            .a11y_hidden(),
    )
    .child(typography::caption(t, size, count.to_string()).a11y_hidden())
}

fn project_row(t: &Tokens, state: &ProjectOrder, project: &SidebarProject, size: SizeClass) -> El {
    let chosen = state.selected.as_ref() == Some(&project.id);
    let key = format!("project-{}", project.id);
    line(t, (key, &project.name, project.sessions), size, chosen)
}

fn other_row<S: 'static>(
    t: &Tokens,
    l: Locale,
    count: usize,
    (size, send): (SizeClass, fn(&mut S, ProjectOrderIntent)),
) -> El {
    let name = W::Other.text(l);
    line(t, ("project-other".to_owned(), name, count), size, false)
        .role("button")
        .label(row_label(l, name, count))
        .focusable(true)
        .on_press(move |s: &mut S| send(s, ProjectOrderIntent::OpenOther))
}

pub const PROJECT_ADD_ROW_KEY: &str = "project-add-row";

fn add_row<S: 'static>(
    t: &Tokens,
    l: Locale,
    (size, send): (SizeClass, fn(&mut S, ProjectOrderIntent)),
) -> El {
    let s = &t.layout.space;
    let name = W::Add.text(l);
    row()
        .key(PROJECT_ADD_ROW_KEY)
        .w_full()
        .min_h(size.rows(t).row)
        .pl(super::super::leaf_inset(t) - s.xs)
        .center_y()
        .radius(t.layout.control_radius)
        .role("button")
        .label(name.to_owned())
        .focusable(true)
        .on_press(move |st: &mut S| send(st, ProjectOrderIntent::Add))
        .child(
            typography::body(t, size, name.to_owned())
                .color(t.kit.c.text_faint)
                .truncate()
                .a11y_hidden(),
        )
}

fn failed<S: 'static>(
    t: &Tokens,
    (words, key): (&str, &str),
    (size, l): (SizeClass, Locale),
    send: fn(&mut S, ProjectOrderIntent),
) -> El {
    let retry = IconButtonProps::new("projects-retry", &glyphs::REFRESH, W::Retry.text(l))
        .kind(IconButtonKind::Ghost)
        .view(t, move |s: &mut S| send(s, ProjectOrderIntent::Retry));
    let hit = crate::look::hit(t, size);
    let retry = if size.is_compact() {
        retry.min_w(hit).min_h(hit)
    } else {
        retry
    };
    row()
        .key(format!("{key}-row"))
        .w_full()
        .gap(t.layout.space.xs)
        .center_y()
        .child(
            quiet(t, key, words, size)
                .grow(1.0)
                .shrink()
                .min_w(t.layout.space.none),
        )
        .child(retry)
}

// Why: an empty or waiting project list is a quiet caption at the titles'
// edge, as the session list's are.
fn quiet(t: &Tokens, key: &str, words: &str, size: SizeClass) -> El {
    let s = &t.layout.space;
    typography::caption(t, size, words.to_owned())
        .key(key.to_owned())
        .role("status")
        .label(words.to_owned())
        .wrap()
        .w_full()
        .py(s.xs)
        .pl(super::super::leaf_inset(t) - s.xs)
}
