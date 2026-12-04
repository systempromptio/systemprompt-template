//! What the browser tells after a change: a document moved to the trash with
//! the one press that brings it back, or why a change did not hold, in words
//! and with the instance's own cause. It stays until it is dismissed, undone
//! or replaced by the next.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, row};

use super::model::BrowserPage;
use super::model_edits::{BrowserNotice, NoticeVerb};
use super::strings::BrowserWords as W;
use super::{BrowserIntent, Send};
use crate::drive::states::button;

const fn failed_word(verb: NoticeVerb) -> W {
    match verb {
        NoticeVerb::Rename => W::NoticeRename,
        NoticeVerb::Move => W::NoticeMove,
        NoticeVerb::Trash => W::NoticeTrash,
        NoticeVerb::Restore => W::NoticeRestore,
        NoticeVerb::Copy => W::NoticeCopy,
        NoticeVerb::NewFolder => W::NoticeNewFolder,
        NoticeVerb::TrashFolder => W::NoticeTrashFolder,
    }
}

pub(super) fn notice<S: 'static>(
    t: &Tokens,
    page: &BrowserPage,
    size: SizeClass,
    send: Send<S>,
) -> Option<El> {
    let locale = page.locale;
    let mut undo = None;
    let told = match page.notice.as_ref()? {
        BrowserNotice::Trashed {
            items,
            name,
            skipped,
        } => {
            let said = if *skipped > 0 {
                W::NoticeTrashedSkipped.say(
                    locale,
                    &[
                        ("count", &items.len().to_string()),
                        ("skipped", &skipped.to_string()),
                    ],
                )
            } else if items.len() == 1 {
                W::NoticeTrashed.say(locale, &[("name", name)])
            } else {
                W::NoticeTrashedMany.say(locale, &[("count", &items.len().to_string())])
            };
            undo = Some(button(
                t,
                &ButtonProps::new("browser-notice-undo", W::Undo.text(locale)),
                size,
                move |s: &mut S| send(s, BrowserIntent::UndoTrash),
            ));
            InlineNotice::new("browser-notice", said)
        },
        BrowserNotice::Failed { verb, cause } => InlineNotice::new(
            "browser-notice",
            failed_word(*verb).say(locale, &[("cause", cause)]),
        ),
        BrowserNotice::Told { title, cause } => InlineNotice::new(
            "browser-notice",
            W::NoticeTold.say(locale, &[("title", title), ("cause", cause)]),
        ),
        BrowserNotice::Unsaved { cause } => {
            undo = Some(button(
                t,
                &ButtonProps::new("browser-notice-retry", W::Retry.text(locale)),
                size,
                move |s: &mut S| send(s, BrowserIntent::RetryLeave),
            ));
            InlineNotice::new(
                "browser-notice",
                W::NoticeUnsaved.say(locale, &[("cause", cause)]),
            )
        },
    };
    let dismiss = button(
        t,
        &ButtonProps::new("browser-notice-dismiss", W::Dismiss.text(locale))
            .kind(ButtonKind::Ghost),
        size,
        move |s: &mut S| send(s, BrowserIntent::DismissNotice),
    );
    Some(
        row()
            .key("browser-notices")
            .w_full()
            .gap(t.layout.space.xs)
            .center_y()
            .child(told.size_class(size).build(t).grow(1.0))
            .children(undo)
            .child(dismiss),
    )
}
