//! The line under the body: where the edits stand (saving, saved, unsaved,
//! offline with how many wait, access changed), the word count, the
//! Markdown toggle, and why the body is read only when it is.

use systemprompt_ui_components::chip::{Chip, ChipTone};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, el, row};
use systemprompt_ui_components::typography;

use super::model::{DocSave, EditAccess, EditorChrome, ReadReason};
use super::toolbar::{toggled, tool};
use super::words::{ChromeWords as W, one};
use super::{EditorIntent, Send};

pub(super) const STATUS_KEY: &str = "editor-status";

fn saving(c: &EditorChrome, size: SizeClass) -> Chip {
    let locale = c.locale;
    let (label, tone) = match c.save {
        DocSave::Saved => (W::Saved.text(locale).to_owned(), ChipTone::Success),
        DocSave::Saving => (W::Saving.text(locale).to_owned(), ChipTone::Info),
        DocSave::Unsaved => (W::Unsaved.text(locale).to_owned(), ChipTone::Neutral),
        DocSave::Offline { queued } => (
            one(W::Offline, locale, ("count", &queued.to_string())),
            ChipTone::Warning,
        ),
        DocSave::AccessChanged => (W::AccessChanged.text(locale).to_owned(), ChipTone::Danger),
    };
    Chip::new("editor-save", label).tone(tone).size_class(size)
}

const fn reason(why: ReadReason) -> W {
    match why {
        ReadReason::ViewOnly => W::ReasonView,
        ReadReason::CommentOnly => W::ReasonComment,
        ReadReason::Revoked => W::ReasonRevoked,
        ReadReason::Format => W::ReasonFormat,
    }
}

pub(super) fn status<S: 'static>(
    t: &Tokens,
    c: &EditorChrome,
    size: SizeClass,
    send: Send<S>,
) -> El {
    let locale = c.locale;
    let words = one(W::Words, locale, ("count", &c.words.to_string()));
    let mut line = row()
        .key("editor-status-line")
        .role("status")
        .label(W::Status.text(locale))
        .w_full()
        .gap(t.layout.space.sm)
        .center_y()
        .child(saving(c, size).build(t));
    if matches!(c.save, DocSave::Offline { .. }) {
        line = line.child(tool(
            t,
            ("editor-retry", W::Retry.text(locale), toggled(false)),
            (false, size),
            (send, EditorIntent::Retry),
        ));
    }
    let source = if c.source.is_some() {
        W::ShowRich
    } else {
        W::ShowSource
    };
    line = line
        .child(el().grow(1.0))
        .child(typography::meta(t, size, words).key("editor-words"))
        .child(tool(
            t,
            (
                "editor-source",
                source.text(locale),
                toggled(c.source.is_some()),
            ),
            (false, size),
            (send, EditorIntent::ToggleSource),
        ));
    let mut out = col()
        .key(STATUS_KEY)
        .w_full()
        .px(t.layout.space.md)
        .py(t.layout.space.xs)
        .gap(t.layout.space.xs);
    if let EditAccess::ReadOnly(why) = c.access {
        out = out.child(
            Callout::new(
                "editor-read-only",
                CalloutTone::Info,
                W::ReadOnly.text(locale),
                reason(why).text(locale),
            )
            .size_class(size)
            .build(t),
        );
    }
    out.child(line)
}
