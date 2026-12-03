//! The read or edit switch. While reading it ends the row under the bar;
//! while editing the editor's own toolbar ends with it, through
//! [`doc_mode_switch`]. Edit is held back, its reason beside it, where the
//! reader may not edit, and shown disabled with why where editing is not
//! offered on this device at all.

use systemprompt_ui_components::layout::edge;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::surface::{Elevation, fill};
use systemprompt_ui_components::tabs::segmented::SegmentedProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, el, row};
use systemprompt_ui_components::typography;

use super::DocModeIntent;
use super::bar::Switch;
use super::words::WorkspaceWords as W;

pub(super) const MODE_KEY: &str = "workspace-mode-group";

const READ: usize = 0;
const EDIT: usize = 1;

fn options(locale: Locale) -> Vec<String> {
    vec![
        W::ModeRead.text(locale).to_owned(),
        W::ModeEdit.text(locale).to_owned(),
    ]
}

fn reason(t: &Tokens, size: SizeClass, words: &str) -> El {
    typography::meta(t, size, words)
        .key("workspace-mode-reason")
        .grow(1.0)
        .shrink()
        .min_w(t.layout.space.none)
        .wrap()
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

fn strip(t: &Tokens, children: Vec<El>) -> El {
    let s = &t.layout.space;
    row()
        .key("workspace-mode-row")
        .role("toolbar")
        .w_full()
        .px(s.md)
        .py(s.xs)
        .gap(s.sm)
        .center_y()
        .fill(fill(t, Elevation::Flat))
        .border_sides([s.none, s.none, edge(t), s.none], t.kit.c.border_base)
        .children(children)
}

pub(super) fn live<S: 'static>(t: &Tokens, locale: Locale, size: SizeClass, sw: &Switch<S>) -> El {
    let lead = if sw.can_edit {
        el().grow(1.0)
    } else {
        reason(t, size, W::EditLevel.text(locale))
    };
    let switch = doc_mode_switch(t, locale, (sw.can_edit, sw.editing), sw.send);
    strip(t, vec![lead, switch])
}

// Why: no switch offered here: Read is the mode and Edit is shown held
// back with its reason, so the reader knows where editing is.
pub(super) fn held<S: 'static>(t: &Tokens, locale: Locale, size: SizeClass) -> El {
    let off: super::ModeSend<S> = |_, _| {};
    strip(
        t,
        vec![
            reason(t, size, W::EditLater.text(locale)),
            doc_mode_switch(t, locale, (false, false), off),
        ],
    )
}
