//! A knowledge document's modes, as `DynWork`'s Brain offers them.
//!
//! View draws the rendered body, Edit mounts the block editor and Markdown
//! shows the source. Edit is offered by the reader's access: when it is
//! not, the switch keeps it disabled and says why underneath.

mod bindings;
mod words;

pub use bindings::knowledge_modes_bindings;

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::tabs::segmented::SegmentedProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use crate::governance::touch_height;
use words::ModesWords as W;

pub const KNOWLEDGE_MODES_KEY: &str = "knowledge-modes";
pub const KNOWLEDGE_MODES_REASON_KEY: &str = "knowledge-modes-reason";

/// How the open document is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum KnowledgeMode {
    #[default]
    Read,
    Edit,
    Source,
}

/// Why Edit is not offered to this reader.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditBlocked {
    // Why: the reader holds read, not write, on the document.
    NoRights,
    // Why: the space mirrors a Git repository; edits happen there.
    Mirrored,
    Trashed,
    Offline,
}

/// The mode switch's state: the mode shown and what keeps Edit away.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct KnowledgeModes {
    pub locale: Locale,
    pub mode: KnowledgeMode,
    pub blocked: Option<EditBlocked>,
}

/// What a press or a key on the mode switch asks the host to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeModesIntent {
    Read,
    Edit,
    Source,
}

/// How the mode switch hands an intent to the host's state.
pub type ModesSend<S> = fn(&mut S, KnowledgeModesIntent);

impl KnowledgeModes {
    #[must_use]
    pub const fn can_edit(&self) -> bool {
        self.blocked.is_none()
    }

    #[must_use]
    pub fn reason(&self) -> Option<&'static str> {
        let word = match self.blocked? {
            EditBlocked::NoRights => W::NoRights,
            EditBlocked::Mirrored => W::Locked,
            EditBlocked::Trashed => W::Trashed,
            EditBlocked::Offline => W::Offline,
        };
        Some(word.text(self.locale))
    }
}

const fn index(mode: KnowledgeMode) -> usize {
    match mode {
        KnowledgeMode::Read => 0,
        KnowledgeMode::Edit => 1,
        KnowledgeMode::Source => 2,
    }
}

const fn intent(index: usize) -> KnowledgeModesIntent {
    match index {
        1 => KnowledgeModesIntent::Edit,
        2 => KnowledgeModesIntent::Source,
        _ => KnowledgeModesIntent::Read,
    }
}

// Why: at Compact each mode is its own touch-sized button, as the
// segmented control's segments are shorter than a touch target.
fn compact<S: 'static>(t: &Tokens, model: &KnowledgeModes, send: ModesSend<S>) -> El {
    let l = model.locale;
    let mut out = row()
        .key(KNOWLEDGE_MODES_KEY)
        .role("group")
        .label(W::Mode.text(l))
        .w_full()
        .gap(t.layout.space.xs);
    for (i, word) in [W::Read, W::Edit, W::Source].into_iter().enumerate() {
        let kind = if i == index(model.mode) {
            ButtonKind::Primary
        } else {
            ButtonKind::Secondary
        };
        let wanted = intent(i);
        out = out.child(
            ButtonProps::new(format!("{KNOWLEDGE_MODES_KEY}-{i}"), word.text(l))
                .kind(kind)
                .disabled(wanted == KnowledgeModesIntent::Edit && !model.can_edit())
                .view(t, move |s: &mut S| send(s, wanted))
                .min_h(touch_height(t, SizeClass::Compact))
                .grow(1.0),
        );
    }
    out
}

fn segmented<S: 'static>(t: &Tokens, model: &KnowledgeModes, send: ModesSend<S>) -> El {
    let l = model.locale;
    let options = [W::Read, W::Edit, W::Source]
        .iter()
        .map(|w| w.text(l).to_owned())
        .collect();
    let mut switch = SegmentedProps::new(KNOWLEDGE_MODES_KEY, W::Mode.text(l), options)
        .selected(Some(index(model.mode)));
    if !model.can_edit() {
        switch = switch.disabled_option(1);
    }
    let blocked = model.blocked;
    switch.view(t, move |s: &mut S, i| {
        let wanted = intent(i);
        if wanted != KnowledgeModesIntent::Edit || blocked.is_none() {
            send(s, wanted);
        }
    })
}

pub fn knowledge_modes<S: 'static>(
    t: &Tokens,
    model: &KnowledgeModes,
    size: SizeClass,
    send: ModesSend<S>,
) -> El {
    let control = if size.is_compact() {
        compact(t, model, send)
    } else {
        segmented(t, model, send)
    };
    let mut out = col().gap(t.layout.space.xxs).child(control);
    if let Some(reason) = model.reason() {
        out = out.child(
            typography::meta(t, size, reason)
                .key(KNOWLEDGE_MODES_REASON_KEY)
                .role("text")
                .label(reason)
                .wrap(),
        );
    }
    out
}
