//! The Changes section of the details panel: the files the open session
//! changed, each with its added and removed line counts, each opening its
//! diff as a page. Before the host has read them the section is left out;
//! a session that changed nothing is one muted line.

use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row, text};
use systemprompt_ui_components::typography::TextRole;

use super::details::{DetailFacts, details_panel, heading};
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
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let path = file.path.clone();
    let item = row()
        .key(format!("change-{}", file.path))
        .role("listitem")
        .label(words::changed_file(&file.path, file.added, file.removed))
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
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let list = col()
        .key("changes")
        .role("list")
        .label(words::CHANGED_FILES)
        .w_full();
    if files.is_empty() {
        return list.child(
            text(words::NO_CHANGES)
                .key("no-changes")
                .font(TextRole::Body.style(t, size))
                .color(t.kit.c.text_muted)
                .truncate(),
        );
    }
    list.children(files.iter().map(|file| changed_row(t, file, size, send)))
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
    let Some(files) = changes else {
        return panel;
    };
    panel
        .child(heading(t, "changes-title", words::CHANGES, size))
        .child(changes_list(t, files, size, send))
}
