//! The line under the page: the retry while offline, the word count, the
//! Markdown toggle, and why the body is read only when it is. Where the
//! edits stand (saving, saved, unsaved, offline with how many wait, access
//! changed) is a value the workspace bar shows: [`EditorChrome::save_status`]
//! and [`save_chip`].

use systemprompt_drive::collab::session::CollabStatus;
use systemprompt_ui_components::chip::{Chip, ChipTone};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, el, row};
use systemprompt_ui_components::typography;

use super::buttons::{toggled, tool};
use super::collab::CollabStatusWords;
use super::model::{DocSave, EditAccess, EditorChrome, ReadReason};
use super::words::{ChromeWords as W, one};
use super::{EditorIntent, Send};

pub(super) const STATUS_KEY: &str = "editor-status";
pub const JOINING_KEY: &str = "editor-joining";

/// Where the edits stand, as words and a tone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveStatus {
    pub label: String,
    pub tone: ChipTone,
}

impl EditorChrome {
    #[must_use]
    pub fn save_status(&self) -> SaveStatus {
        let locale = self.locale;
        let (label, tone) = match self.save {
            DocSave::Saved => (W::Saved.text(locale).to_owned(), ChipTone::Success),
            DocSave::Saving => (W::Saving.text(locale).to_owned(), ChipTone::Info),
            DocSave::Unsaved => (W::Unsaved.text(locale).to_owned(), ChipTone::Neutral),
            DocSave::Offline { queued } => (
                one(W::Offline, locale, ("count", &queued.to_string())),
                ChipTone::Warning,
            ),
            DocSave::AccessChanged => (W::AccessChanged.text(locale).to_owned(), ChipTone::Danger),
        };
        SaveStatus { label, tone }
    }
}

pub const SAVE_KEY: &str = "editor-save";

#[must_use]
pub fn save_chip(t: &Tokens, c: &EditorChrome, size: SizeClass) -> El {
    let SaveStatus { label, tone } = c.save_status();
    Chip::new(SAVE_KEY, label)
        .tone(tone)
        .size_class(size)
        .build(t)
}

// Why: while the session is still joining, the workspace bar says so where
// the save state goes, in the same calm chip.
#[must_use]
pub fn joining_chip(t: &Tokens, locale: Locale, size: SizeClass) -> El {
    Chip::new(JOINING_KEY, CollabStatus::Connecting.say(locale))
        .tone(ChipTone::Neutral)
        .size_class(size)
        .build(t)
}

#[must_use]
pub fn read_reason_words(locale: Locale, why: ReadReason) -> String {
    reason(why).text(locale).to_owned()
}

pub(super) fn read_reason(c: &EditorChrome) -> Option<String> {
    match c.access {
        EditAccess::ReadOnly(why) => Some(read_reason_words(c.locale, why)),
        EditAccess::Edit => None,
    }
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
        .center_y();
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
