//! The sync folder under the sync line: where the Drive is kept on this
//! device, or a line asking for one, with the choice and the stop beside
//! it. The sync runs only in a folder the person chose; choosing opens the
//! system's folder dialog through the host.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use super::model::SyncFolder;
use super::row::target;
use super::strings::DriveWords as W;
use super::{Dispatch, DriveIntent, strings};
use crate::look;
use crate::transcript::explain;

pub const FOLDER_KEY: &str = "drive-sync-folder";

fn folder_button<S: 'static>(
    t: &Tokens,
    (key, label, kind): (&str, &str, ButtonKind),
    busy: bool,
    size: SizeClass,
    (send, intent): (Dispatch<S>, DriveIntent),
) -> El {
    ButtonProps::new(key.to_owned(), label.to_owned())
        .kind(kind)
        .size(ButtonSize::Small)
        .busy(busy)
        .disabled(busy)
        .view(t, move |state: &mut S| send(state, intent.clone()))
        .min_h(look::control_height(t, size).max(target(t, size)))
}

pub(super) fn folder_line<S: 'static>(
    t: &Tokens,
    folder: &SyncFolder,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let s = &t.layout.space;
    let (words, choose) = folder.path.as_deref().map_or_else(
        || {
            (
                W::NoFolder.text(locale).to_owned(),
                W::ChooseFolder.text(locale),
            )
        },
        |path| {
            (
                strings::syncs_to(locale, path),
                W::ChangeFolder.text(locale),
            )
        },
    );
    let words = typography::meta(t, size, &words)
        .key("sync-folder-path")
        .grow(1.0)
        .shrink()
        .min_w(s.none);
    // Why: a path keeps both ends when cut; the sentence asking for a
    // folder wraps rather than stopping mid-word at pane width.
    let words = if folder.path.is_some() {
        words.truncate_middle()
    } else {
        words.wrap()
    };
    let mut line = row()
        .key("sync-folder-line")
        .w_full()
        .gap(s.xs)
        .center_y()
        .child(words)
        .child(folder_button(
            t,
            ("sync-folder-choose", choose, ButtonKind::Secondary),
            folder.choosing,
            size,
            (send, DriveIntent::ChooseSyncFolder),
        ));
    if folder.path.is_some() {
        line = line.child(folder_button(
            t,
            (
                "sync-folder-stop",
                W::StopSync.text(locale),
                ButtonKind::Ghost,
            ),
            folder.choosing,
            size,
            (send, DriveIntent::StopSync),
        ));
    }
    let mut root = col()
        .key(FOLDER_KEY)
        .role("group")
        .label(W::SyncFolder.text(locale))
        .w_full()
        .gap(s.xxs)
        .child(line);
    if let Some(cause) = &folder.problem {
        root = root.child(
            InlineNotice::new(
                "sync-folder-failed",
                explain(cause, W::NextFolder.text(locale)),
            )
            .size_class(size)
            .build(t),
        );
    }
    root
}
