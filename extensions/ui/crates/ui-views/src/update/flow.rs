//! The update flow dialog: the version and the one running, what is new in
//! every read state, where the update stands, and the presses that stage
//! allows. A required update shows its countdown, offers Restart now alone
//! (or Try again after a failure) and cannot be dismissed.

use systemprompt_ui_components::dialog::{ActionKind, Dialog, DialogAction};
use systemprompt_ui_components::indicators::{ProgressBar, Spinner};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col};
use systemprompt_ui_components::typography;

use super::words::UpdateFlowWords as W;
use super::{UpdateFlowIntent as I, UpdateFlowModel, UpdateFlowStage, UpdateNotes};
use crate::remote::clock;

pub const UPDATE_FLOW_KEY: &str = "update-flow";

type Send<S> = fn(&mut S, I);

fn notes(t: &Tokens, model: &UpdateFlowModel, size: SizeClass) -> El {
    let l = model.locale;
    let line = |key: &str, words: String| typography::meta(t, size, words).key(key).wrap();
    let body = match &model.notes {
        UpdateNotes::Loading => Spinner::default()
            .label(W::NotesLoading.text(l))
            .build(t)
            .key("update-notes-loading"),
        UpdateNotes::Ready(lines) => col()
            .key("update-notes-lines")
            .w_full()
            .gap(t.layout.space.xs)
            .children(lines.iter().enumerate().map(|(i, said)| {
                typography::body(t, size, said.clone())
                    .key(format!("update-note-{i}"))
                    .wrap()
            })),
        UpdateNotes::Empty => line("update-notes-empty", W::NotesEmpty.text(l).to_owned()),
        UpdateNotes::Offline => line("update-notes-offline", W::NotesOffline.text(l).to_owned()),
        UpdateNotes::Refused => line("update-notes-refused", W::NotesRefused.text(l).to_owned()),
        UpdateNotes::Failed { reason } => line(
            "update-notes-failed",
            W::NotesFailed.say(l, &[("reason", reason.as_str())]),
        ),
    };
    col()
        .key("update-notes")
        .role("group")
        .label(W::WhatsNew.text(l))
        .w_full()
        .gap(t.layout.space.xs)
        .child(typography::section_title(t, size, W::WhatsNew.text(l)).key("update-notes-title"))
        .child(body)
}

fn stage(t: &Tokens, model: &UpdateFlowModel, size: SizeClass) -> Option<El> {
    let l = model.locale;
    let said = |key: &str, words: String| {
        typography::body(t, size, words)
            .key(key)
            .wrap()
            .live_region(LiveRegion::Polite)
    };
    Some(match &model.stage {
        UpdateFlowStage::Ready => return None,
        UpdateFlowStage::Downloading { percent } => {
            let words = percent.map_or_else(
                || W::DownloadingSoon.text(l).to_owned(),
                |p| W::Downloading.say(l, &[("percent", &p.to_string())]),
            );
            let bar = ProgressBar::new("update-flow-progress")
                .label(words)
                .caption();
            match percent {
                Some(p) => bar.fraction(f32::from(*p) / 100.0),
                None => bar,
            }
            .build(t)
        },
        UpdateFlowStage::Tonight => said(
            "update-flow-will-tonight",
            W::WillTonight.text(l).to_owned(),
        ),
        UpdateFlowStage::OnQuit => {
            said("update-flow-will-on-quit", W::WillOnQuit.text(l).to_owned())
        },
        UpdateFlowStage::Installing => {
            said("update-flow-installing", W::Installing.text(l).to_owned())
        },
        UpdateFlowStage::Failed { reason } => InlineNotice::new(
            "update-flow-failed",
            W::Failed.say(l, &[("reason", reason.as_str())]),
        )
        .size_class(size)
        .build(t)
        .live_region(LiveRegion::Assertive),
    })
}

fn press<S: 'static>(
    key: &str,
    label: &str,
    kind: ActionKind,
    (send, intent): (Send<S>, I),
) -> DialogAction {
    DialogAction::new(key.to_owned(), label.to_owned())
        .kind(kind)
        .on_press(move |s: &mut S| send(s, intent))
}

fn actions<S: 'static>(model: &UpdateFlowModel, send: Send<S>) -> Vec<DialogAction> {
    let l = model.locale;
    let later = || {
        press(
            "update-flow-later",
            W::Later.text(l),
            ActionKind::Secondary,
            (send, I::Later),
        )
    };
    let restart = || {
        press(
            "update-flow-restart",
            W::RestartNow.text(l),
            ActionKind::Primary,
            (send, I::RestartNow),
        )
    };
    let retry = press(
        "update-flow-retry",
        W::Retry.text(l),
        ActionKind::Primary,
        (send, I::Retry),
    );
    let required = model.is_required();
    match (&model.stage, required) {
        (UpdateFlowStage::Failed { .. }, true) => vec![retry],
        (UpdateFlowStage::Failed { .. }, false) => vec![later(), retry],
        (UpdateFlowStage::Installing, _) => vec![restart().busy(true)],
        (UpdateFlowStage::Downloading { .. }, true) => vec![restart().disabled(true)],
        (UpdateFlowStage::Downloading { .. }, false) => vec![later()],
        (_, true) => vec![restart()],
        (UpdateFlowStage::Ready, false) => vec![
            later(),
            press(
                "update-flow-on-quit",
                W::OnQuit.text(l),
                ActionKind::Secondary,
                (send, I::OnQuit),
            ),
            press(
                "update-flow-tonight",
                W::Tonight.text(l),
                ActionKind::Secondary,
                (send, I::Tonight),
            ),
            restart(),
        ],
        (_, false) => vec![
            press(
                "update-flow-close",
                W::Close.text(l),
                ActionKind::Secondary,
                (send, I::Later),
            ),
            restart(),
        ],
    }
}

fn body(t: &Tokens, model: &UpdateFlowModel, size: SizeClass) -> El {
    let l = model.locale;
    let mut part = col()
        .key("update-flow-body")
        .w_full()
        .gap(t.layout.space.md)
        .child(
            typography::meta(
                t,
                size,
                W::FlowFrom.say(l, &[("current", model.current.as_str())]),
            )
            .key("update-flow-from"),
        );
    if let Some(seconds) = model.required {
        part = part.child(
            InlineNotice::new(
                "update-flow-countdown",
                W::Countdown.say(l, &[("time", &clock(seconds))]),
            )
            .size_class(size)
            .build(t)
            .live_region(LiveRegion::Polite),
        );
    }
    part.child(notes(t, model, size))
        .children(stage(t, model, size))
}

pub fn update_flow<S: 'static>(
    t: &Tokens,
    model: &UpdateFlowModel,
    send: Send<S>,
    size: SizeClass,
    layer: &mut Vec<El>,
) {
    let l = model.locale;
    let version = [("version", model.version.as_str())];
    let title = if model.is_required() {
        W::FlowRequiredTitle.say(l, &version)
    } else {
        W::FlowTitle.say(l, &version)
    };
    let mut dialog = Dialog::new(UPDATE_FLOW_KEY, title)
        .open(model.open)
        .child(body(t, model, size));
    if model.is_required() || model.stage == UpdateFlowStage::Installing {
        dialog = dialog.close_disabled(true).click_outside(false);
    } else {
        dialog = dialog
            .close_label(W::Later.text(l))
            .on_close(move |s: &mut S| send(s, I::Later));
    }
    for action in actions(model, send) {
        dialog = dialog.action(action);
    }
    dialog.build(t, layer);
}
