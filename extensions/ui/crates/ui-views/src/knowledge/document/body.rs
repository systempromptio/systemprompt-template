//! The document body in its three modes, the save bar, the version
//! conflict and the discard confirm.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::code::CodeBlock;
use systemprompt_ui_components::dialog::{ActionKind, Dialog, DialogAction};
use systemprompt_ui_components::editor::editor_view_with;
use systemprompt_ui_components::empty_state::EmptyState;
use systemprompt_ui_components::locale::{Catalogue, ago};
use systemprompt_ui_components::markdown::Markdown;
use systemprompt_ui_components::notice::{Callout, CalloutTone, InlineNotice};
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use super::model::DocumentSave;
use super::words::{DocumentWords as W, say};
use super::{
    Cx, DocumentSend, KnowledgeDocumentHost, KnowledgeDocumentIntent as I, KnowledgeDocumentPage,
    KnowledgeDocumentParts,
};
use crate::governance::touch_height;
use crate::knowledge::modes::KnowledgeMode;

pub const KNOWLEDGE_BODY_KEY: &str = "knowledge-body";
pub const KNOWLEDGE_SOURCE_KEY: &str = "knowledge-source";
pub const KNOWLEDGE_EDITOR_KEY: &str = "knowledge-editor";
pub const KNOWLEDGE_SAVE_KEY: &str = "knowledge-save";
pub const KNOWLEDGE_CONFLICT_KEY: &str = "knowledge-conflict";
pub const KNOWLEDGE_DISCARD_KEY: &str = "knowledge-discard";

fn button((key, word, kind): (&str, W, ButtonKind), cx: Cx) -> ButtonProps {
    ButtonProps::new(format!("knowledge-{key}"), word.text(cx.1)).kind(kind)
}

fn press<S: 'static>(
    t: &Tokens,
    props: &ButtonProps,
    intent: I,
    cx: Cx,
    send: DocumentSend<S>,
) -> El {
    props
        .view(t, move |s: &mut S| send(s, intent.clone()))
        .min_h(touch_height(t, cx.0))
}

const fn status_word(save: &DocumentSave) -> W {
    match save {
        DocumentSave::Clean => W::Clean,
        DocumentSave::Dirty | DocumentSave::Conflict { .. } | DocumentSave::Offline => W::Dirty,
        DocumentSave::Saving => W::Saving,
        DocumentSave::Saved => W::Saved,
        DocumentSave::Failed { .. } => W::SaveFailed,
    }
}

fn save_bar<S: 'static>(
    t: &Tokens,
    page: &KnowledgeDocumentPage,
    cx: Cx,
    send: DocumentSend<S>,
) -> El {
    let (size, l) = cx;
    let status = status_word(&page.save).text(l);
    let idle = matches!(page.save, DocumentSave::Clean | DocumentSave::Saved);
    let saving = page.save == DocumentSave::Saving;
    let cancel = button(("cancel", W::Cancel, ButtonKind::Ghost), cx).disabled(saving);
    let save = button(("save-button", W::Save, ButtonKind::Primary), cx)
        .busy(saving)
        .disabled(idle);
    row()
        .key(KNOWLEDGE_SAVE_KEY)
        .role("toolbar")
        .label(status)
        .w_full()
        .gap(t.layout.space.sm)
        .center_y()
        .flex_wrap()
        .child(
            typography::meta(t, size, status)
                .key("knowledge-save-status")
                .role("status")
                .label(status)
                .grow(1.0),
        )
        .child(press(t, &cancel, I::Discard, cx, send))
        .child(press(t, &save, I::Save, cx, send))
}

fn conflict<S: 'static>(
    t: &Tokens,
    page: &KnowledgeDocumentPage,
    cx: Cx,
    send: DocumentSend<S>,
) -> Option<El> {
    let (size, l) = cx;
    let el = match &page.save {
        DocumentSave::Conflict { theirs } => {
            let who = theirs
                .by
                .clone()
                .unwrap_or_else(|| W::Someone.text(l).to_owned());
            let (number, when) = (theirs.number.to_string(), ago(l, theirs.ago));
            let cause = say(
                W::Conflict,
                l,
                &[("who", &who), ("number", &number), ("ago", &when)],
            );
            let mine = button(("keep-mine", W::KeepMine, ButtonKind::Primary), cx);
            let theirs = button(("take-theirs", W::TakeTheirs, ButtonKind::Secondary), cx);
            col()
                .key(KNOWLEDGE_CONFLICT_KEY)
                .w_full()
                .gap(t.layout.space.sm)
                .child(
                    Callout::new(
                        "knowledge-conflict-note",
                        CalloutTone::Warning,
                        W::ConflictTitle.text(l),
                        cause,
                    )
                    .next_step(W::ConflictNext.text(l))
                    .size_class(size)
                    .build(t),
                )
                .child(
                    row()
                        .gap(t.layout.space.sm)
                        .flex_wrap()
                        .child(press(t, &mine, I::KeepMine, cx, send))
                        .child(press(t, &theirs, I::TakeTheirs, cx, send)),
                )
        },
        DocumentSave::Failed { cause } => Callout::new(
            KNOWLEDGE_CONFLICT_KEY,
            CalloutTone::Danger,
            W::SaveFailed.text(l),
            cause.clone(),
        )
        .size_class(size)
        .build(t),
        DocumentSave::Offline => InlineNotice::new(KNOWLEDGE_CONFLICT_KEY, W::SaveOffline.text(l))
            .size_class(size)
            .build(t),
        _ => return None,
    };
    Some(el)
}

fn edit<S: 'static>(
    t: &'static Tokens,
    page: &KnowledgeDocumentPage,
    (parts, host): (KnowledgeDocumentParts<'_>, KnowledgeDocumentHost<S>),
) -> El {
    let cx = (parts.size, page.locale);
    let l = page.locale;
    col()
        .key(KNOWLEDGE_EDITOR_KEY)
        .role("region")
        .label(W::Editor.text(l))
        .w_full()
        .grow(1.0)
        .min_h(t.layout.space.none)
        .gap(t.layout.space.sm)
        .child(
            TextFieldProps::new("knowledge-title-field", W::Title.text(l)).view(
                t,
                parts.title,
                host.title,
            ),
        )
        .children(conflict(t, page, cx, host.send))
        .children(matches!(page.save, DocumentSave::Failed { .. }).then(|| {
            let again = button(("save-again", W::Save, ButtonKind::Secondary), cx);
            press(t, &again, I::Save, cx, host.send)
        }))
        .child(editor_view_with(t, parts.editor, host.editor))
        .child(save_bar(t, page, cx, host.send))
}

pub(super) fn body<S: 'static>(
    t: &'static Tokens,
    page: &KnowledgeDocumentPage,
    (parts, host): (KnowledgeDocumentParts<'_>, KnowledgeDocumentHost<S>),
    _layer: &mut Vec<El>,
) -> El {
    let l = page.locale;
    match page.modes.mode {
        KnowledgeMode::Edit => edit(t, page, (parts, host)),
        KnowledgeMode::Source => CodeBlock::new(KNOWLEDGE_SOURCE_KEY, page.body.clone())
            .locale(l)
            .language("markdown")
            .wrap(true)
            .size_class(parts.size)
            .view(t, |_: &mut S| {}),
        KnowledgeMode::Read if page.body.trim().is_empty() => {
            EmptyState::new("knowledge-body-empty", W::EmptyBody.text(l)).build(t)
        },
        KnowledgeMode::Read => Markdown::new(KNOWLEDGE_BODY_KEY, page.body.clone())
            .label(W::Body.text(l))
            .view(t, |_: &mut S, _: &str| {}),
    }
}

pub(super) fn discard_dialog<S: 'static>(
    t: &Tokens,
    page: &KnowledgeDocumentPage,
    send: DocumentSend<S>,
    layer: &mut Vec<El>,
) {
    let l = page.locale;
    Dialog::new(KNOWLEDGE_DISCARD_KEY, W::DiscardTitle.text(l))
        .open(page.confirm_discard)
        .description(W::DiscardText.text(l))
        .on_close(move |s: &mut S| send(s, I::KeepEditing))
        .action(
            DialogAction::new("knowledge-discard-keep", W::KeepEditing.text(l))
                .on_press(move |s: &mut S| send(s, I::KeepEditing)),
        )
        .action(
            DialogAction::new("knowledge-discard-confirm", W::Discard.text(l))
                .kind(ActionKind::Danger)
                .on_press(move |s: &mut S| send(s, I::ConfirmDiscard)),
        )
        .build(t, layer);
}
