//! The open document's body: its Markdown, or where reading it stands (the
//! read in flight, failed, refused, or a folder with no document yet).

use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::markdown::Markdown;
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::page::{Empty, loading};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::skeleton::RowKind;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col};
use systemprompt_ui_components::typography;

use super::state::{KnowledgeBody, KnowledgeOpen};
use super::strings::KnowledgeWords as W;
use crate::transcript::explain;

const BODY_LINES: usize = 6;

pub(super) fn body<S: 'static>(
    t: &Tokens,
    open: &KnowledgeOpen,
    locale: Locale,
    size: SizeClass,
) -> El {
    let slot = col().key("knowledge-body").w_full().gap(t.layout.space.sm);
    if open.document.is_none() {
        return slot.child(
            Empty::new(
                "knowledge-folder-empty",
                open.name.clone(),
                W::EmptyFolder.text(locale),
            )
            .build(t, size),
        );
    }
    match &open.body {
        KnowledgeBody::Loading => slot
            .role("status")
            .label(W::DocLoading.text(locale))
            .busy(true)
            .child(loading(
                t,
                "knowledge-body-lines",
                (RowKind::Title, BODY_LINES),
                locale,
            )),
        KnowledgeBody::Markdown { source, truncated } => {
            let mut slot = slot.child(
                Markdown::new("knowledge-markdown", source.clone())
                    .label(W::Document.text(locale))
                    .selectable(true)
                    .view(t, |_: &mut S, _| {}),
            );
            if *truncated {
                slot = slot.child(
                    typography::meta(t, size, W::Truncated.text(locale))
                        .key("knowledge-truncated")
                        .wrap(),
                );
            }
            slot
        },
        KnowledgeBody::Failed { cause } => slot.child(
            InlineNotice::new(
                "knowledge-body-failed",
                explain(cause, W::NextLoad.text(locale)),
            )
            .size_class(size)
            .build(t),
        ),
        KnowledgeBody::Denied => slot.child(
            InlineNotice::new(
                "knowledge-body-denied",
                explain(W::DocumentDenied.text(locale), W::NextDenied.text(locale)),
            )
            .size_class(size)
            .build(t),
        ),
    }
}
