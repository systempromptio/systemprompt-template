//! The Changes section of the details panel: the files the open session
//! changed, each with its added and removed line counts, each opening its
//! diff as a page, in a section card under its title like the Todos. Before
//! the host has read them the section is left out; a session that changed
//! nothing is one muted line inside the card.

use crate::frame::edit_strings::EditWords;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::page::divided;
use systemprompt_ui_components::theme::rune::{El, col, row, text};
use systemprompt_ui_components::typography::TextRole;

use super::details::{DetailFacts, details_panel, empty_line, heading, section};
use super::{Dispatch, FrameIntent, SizeClass, edit_strings as words, row_height};

/// One file the open session changed, as the host read it from the engine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangedFile {
    pub path: String,
    pub added: usize,
    pub removed: usize,
}

fn changed_row<S: 'static>(
    t: &Tokens,
    file: &ChangedFile,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let path = file.path.clone();
    let item = row()
        .key(format!("change-{}", file.path))
        .role("listitem")
        .label(words::changed_file(
            locale,
            &file.path,
            file.added,
            file.removed,
        ))
        .w_full()
        .min_h(row_height(t, size))
        .px(s.xs)
        .gap(s.sm)
        .center_y()
        .radius(k.radius.md)
        .child(
            text(file.path.clone())
                .key("change-path")
                .font(TextRole::Body.style(t, size))
                .color(k.c.text_base)
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .truncate()
                .a11y_hidden(),
        )
        .child(
            text(words::stat(file.added, file.removed))
                .key("change-stat")
                .font(TextRole::Mono.style(t, size))
                .color(k.c.text_muted)
                .a11y_hidden(),
        );
    k.interactive(item.focusable(true).hover_fill(k.c.hover))
        .focus_ring(s.xxs, -s.xxs, k.c.border_focus)
        .on_press(move |state: &mut S| send(state, FrameIntent::OpenChange(path.clone())))
}

fn changes_list<S: 'static>(
    t: &Tokens,
    files: &[ChangedFile],
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let list = col()
        .key("changes")
        .role("list")
        .label(EditWords::ChangedFiles.text(locale))
        .w_full();
    if files.is_empty() {
        let none = empty_line(t, "no-changes", EditWords::NoChanges.text(locale), size);
        return section(t, "changes", list.child(none));
    }
    let rows = files
        .iter()
        .map(|file| changed_row(t, file, (size, locale), send))
        .collect();
    section(t, "changes", list.children(divided(t, "changes", rows)))
}

// Why: the details panel with the open session's changed files under its
// facts; `None` while they have not been read, which leaves the section out.
#[must_use]
pub fn details_panel_with<S: 'static>(
    t: &Tokens,
    facts: &DetailFacts,
    changes: Option<&[ChangedFile]>,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let panel = details_panel(t, facts, size);
    let locale = facts.locale;
    let Some(files) = changes else {
        return panel;
    };
    panel
        .child(heading(
            t,
            "changes-title",
            EditWords::Changes.text(locale),
            size,
        ))
        .child(changes_list(t, files, (size, locale), send))
}
