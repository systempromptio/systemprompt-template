//! The read or edit switch, [`doc_mode_switch`]: the editor's toolbar ends
//! with it, or its own row holds it (`editor::doc_mode_bar`). A document
//! with no editor here shows it disabled with why, editing not offered on
//! this device at all.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::layout::edge;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::surface::{Elevation, fill};
use systemprompt_ui_components::tabs::segmented::SegmentedProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, row};
use systemprompt_ui_components::typography;

use super::DocModeIntent;
use super::words::WorkspaceWords as W;
use crate::drive::states::button;

pub(super) const MODE_KEY: &str = "workspace-mode-group";

const READ: usize = 0;
const EDIT: usize = 1;

fn options(locale: Locale) -> Vec<String> {
    vec![
        W::ModeRead.text(locale).to_owned(),
        W::ModeEdit.text(locale).to_owned(),
    ]
}

// Why: on a pointer the strip is one bar-height line (N9), so the reason
// keeps to one line there and wraps only at the touch size.
fn reason(t: &Tokens, size: SizeClass, words: &str) -> El {
    let line = typography::meta(t, size, words)
        .key("workspace-mode-reason")
        .grow(1.0)
        .shrink()
        .min_w(t.layout.space.none);
    if size.is_compact() {
        line.wrap()
    } else {
        line.truncate()
    }
}

/// The mode switch as a segmented control, Read then Edit, the mode in
/// force selected. The editor's toolbar takes it as its trailing slot.
pub fn doc_mode_switch<S: 'static>(
    t: &Tokens,
    locale: Locale,
    (can_edit, editing): (bool, bool),
    send: super::ModeSend<S>,
) -> El {
    let mut control = SegmentedProps::new(MODE_KEY, W::Mode.text(locale), options(locale))
        .selected(Some(if editing { EDIT } else { READ }));
    if !can_edit {
        control = control.disabled_option(EDIT);
    }
    control.view(t, move |s: &mut S, index: usize| {
        let intent = if index == EDIT {
            DocModeIntent::Edit
        } else {
            DocModeIntent::Read
        };
        send(s, intent);
    })
}

// Why: the segmented control draws at a desktop control's height, under
// the touch minimum, so at Compact Read and Edit are touch-sized buttons in
// one group under the same key.
fn switch_at<S: 'static>(
    t: &Tokens,
    (locale, size): (Locale, SizeClass),
    (can_edit, editing): (bool, bool),
    send: super::ModeSend<S>,
) -> El {
    if !size.is_compact() {
        return doc_mode_switch(t, locale, (can_edit, editing), send);
    }
    let picked = if editing { EDIT } else { READ };
    let buttons = options(locale)
        .into_iter()
        .enumerate()
        .map(|(index, label)| {
            let kind = if index == picked {
                ButtonKind::Primary
            } else {
                ButtonKind::Ghost
            };
            let props = ButtonProps::new(format!("{MODE_KEY}-{index}"), label)
                .kind(kind)
                .disabled(index == EDIT && !can_edit);
            let intent = if index == EDIT {
                DocModeIntent::Edit
            } else {
                DocModeIntent::Read
            };
            button(t, &props, size, move |s: &mut S| send(s, intent))
        });
    row()
        .key(MODE_KEY)
        .role("group")
        .label(W::Mode.text(locale))
        .gap(t.layout.space.xs)
        .children(buttons)
}

fn strip(t: &Tokens, size: SizeClass, children: Vec<El>) -> El {
    let s = &t.layout.space;
    row()
        .key("workspace-mode-row")
        .role("toolbar")
        .w_full()
        .min_h(size.bar_height(t))
        .px(s.md)
        .py(if size.is_compact() { s.xs } else { s.none })
        .gap(s.sm)
        .center_y()
        .fill(fill(t, Elevation::Flat))
        .border_sides([s.none, s.none, edge(t), s.none], t.kit.c.border_base)
        .children(children)
}

// Why: no switch offered here: Read is the mode and Edit is shown held
// back with its reason, so the reader knows where editing is.
pub(super) fn held<S: 'static>(t: &Tokens, locale: Locale, size: SizeClass) -> El {
    let off: super::ModeSend<S> = |_, _| {};
    strip(
        t,
        size,
        vec![
            reason(t, size, W::EditLater.text(locale)),
            switch_at(t, (locale, size), (false, false), off),
        ],
    )
}
