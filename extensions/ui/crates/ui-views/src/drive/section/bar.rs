//! What stands between the path and the rows: the order and New (or the
//! selection's count and actions), and what is in flight, can still be
//! undone, or did not go through.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::notice::{Callout, CalloutTone, InlineNotice};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, el, row};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography;
use systemprompt_ui_sections::chrome::PageChrome;
use systemprompt_ui_sections::drive::model::SortKey;
use systemprompt_ui_sections::drive::{DriveIntent, DrivePort, DriveState, Upload, UploadStage};

use super::kit::{act, held, press, props};
use super::words::DriveWords as W;
use super::{Cx, DRIVE_NOTICE_KEY};

fn sort_label(state: &DriveState) -> String {
    let key = match state.order.key {
        SortKey::Name => W::SortName,
        SortKey::Modified => W::SortModified,
        SortKey::Kind => W::SortKind,
    };
    W::SortBy.say(state.locale, &[("key", key.text(state.locale))])
}

pub(super) fn toolbar<P: DrivePort + 'static>(t: &Tokens, state: &DriveState, cx: Cx<P>) -> El {
    let l = state.locale;
    let (size, _) = cx;
    let bar = row()
        .key("drive-toolbar")
        .w_full()
        .gap(t.layout.space.xs)
        .center_y();
    let Some(picked) = &state.selected else {
        let arrow = if state.order.descending {
            &glyphs::CHEVRON_DOWN
        } else {
            &glyphs::CHEVRON_UP
        };
        let sort = sort_label(state);
        // Why: only the person's own folders take something new.
        let adds = state.takes_new();
        let new = props(
            ("drive-new", W::New.text(l), ButtonKind::Primary),
            Some(&glyphs::PLUS),
            size,
        )
        .disabled(!adds)
        .view(t, press(cx.1, DriveIntent::AskCreate));
        let bar = bar
            .child(act(
                t,
                ("drive-sort", &sort, ButtonKind::Ghost),
                Some(arrow),
                cx,
                DriveIntent::AskSort,
            ))
            .child(el().grow(1.0));
        // Why: a Compact bar shows New only where something can be added;
        // a wider one keeps its place and draws it unavailable.
        let in_page = state.chrome == PageChrome::InPage;
        return if in_page && (adds || !size.is_compact()) {
            bar.child(held(t, size, new))
        } else {
            bar
        };
    };
    selection_bar(t, state, picked.len(), bar, cx)
}

fn selection_bar<P: DrivePort + 'static>(
    t: &Tokens,
    state: &DriveState,
    picked: usize,
    bar: El,
    cx: Cx<P>,
) -> El {
    let l = state.locale;
    let (size, _) = cx;
    let count = W::SelectedCount.say(l, &[("count", &picked.to_string())]);
    let none = picked == 0;
    let on = |face, intent: DriveIntent| {
        held(
            t,
            size,
            props(face, None, size)
                .disabled(none)
                .view(t, press(cx.1, intent)),
        )
    };
    bar.child(
        typography::body_strong(t, size, count.clone())
            .key("drive-selected")
            .role("status")
            .label(count)
            .grow(1.0),
    )
    .child(on(
        (
            "drive-selected-move",
            W::Move.text(l),
            ButtonKind::Secondary,
        ),
        DriveIntent::AskMoveSelected,
    ))
    .child(on(
        (
            "drive-selected-trash",
            W::Trash.text(l),
            ButtonKind::Secondary,
        ),
        DriveIntent::AskTrashSelected,
    ))
    .child(act(
        t,
        ("drive-selected-done", W::Done.text(l), ButtonKind::Ghost),
        None,
        cx,
        DriveIntent::ClearSelection,
    ))
}

fn upload_line<P: DrivePort + 'static>(
    t: &Tokens,
    state: &DriveState,
    (at, upload): (usize, &Upload),
    cx: Cx<P>,
) -> Option<El> {
    let l = state.locale;
    let (size, send) = cx;
    let name = [("name", upload.name.as_str())];
    let key = if at == 0 {
        "drive-uploading".to_owned()
    } else {
        format!("drive-uploading-{at}")
    };
    let (words, action, intent) = match upload.stage {
        UploadStage::Sending => (
            W::Uploading,
            W::Cancel,
            DriveIntent::CancelUpload(upload.ticket),
        ),
        UploadStage::Failed(_) => (
            W::UploadFailed,
            W::Retry,
            DriveIntent::RetryUpload(upload.ticket),
        ),
        UploadStage::Done | UploadStage::Cancelled => return None,
    };
    Some(
        InlineNotice::new(key, words.say(l, &name))
            .size_class(size)
            .action(action.text(l), press(send, intent))
            .build(t),
    )
}

pub(super) fn banners<P: DrivePort + 'static>(
    t: &Tokens,
    state: &DriveState,
    cx: Cx<P>,
) -> Vec<El> {
    let l = state.locale;
    let (size, send) = cx;
    let mut out: Vec<El> = state
        .uploads
        .iter()
        .enumerate()
        .filter_map(|(at, upload)| upload_line(t, state, (at, upload), cx))
        .collect();
    if let Some(trashed) = &state.trashed {
        out.push(
            InlineNotice::new(
                "drive-trashed",
                W::Trashed.say(l, &[("name", &trashed.name)]),
            )
            .size_class(size)
            .action(W::Undo.text(l), press(send, DriveIntent::UndoTrash))
            .build(t),
        );
    }
    if let Some(notice) = state.notice {
        out.push(
            Callout::new(
                DRIVE_NOTICE_KEY,
                CalloutTone::Warning,
                notice.title.words().text(l),
                notice.problem.text(l),
            )
            .size_class(size)
            .action(W::Dismiss.text(l), press(send, DriveIntent::DismissNotice))
            .build(t),
        );
    }
    out
}
