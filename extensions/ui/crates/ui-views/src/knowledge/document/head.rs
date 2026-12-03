//! The page's head: the breadcrumbs, the title, the mode and language
//! switches, the revision and the language fallback notice.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::locale::{Catalogue, ago};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use super::words::{DocumentWords as W, say};
use super::{
    Cx, DocumentSend, KNOWLEDGE_CRUMBS_KEY, KNOWLEDGE_REVISION_KEY, KNOWLEDGE_TITLE_KEY,
    KnowledgeDocumentHost, KnowledgeDocumentIntent, KnowledgeDocumentPage,
};
use crate::governance::touch_height;
use crate::knowledge::language::{knowledge_language, knowledge_language_fallback};
use crate::knowledge::modes::knowledge_modes;

fn crumbs<S: 'static>(
    t: &Tokens,
    page: &KnowledgeDocumentPage,
    cx: Cx,
    send: DocumentSend<S>,
) -> El {
    let (size, l) = cx;
    let mut out = row()
        .key(KNOWLEDGE_CRUMBS_KEY)
        .role("navigation")
        .label(W::Crumbs.text(l))
        .w_full()
        .gap(t.layout.space.xxs)
        .flex_wrap()
        .center_y()
        .child(typography::meta(t, size, page.space.clone()));
    for c in &page.trail {
        let id = c.id.clone();
        out = out.child(typography::meta(t, size, "/")).child(
            ButtonProps::new(format!("knowledge-crumb-{}", c.id.0), c.title.clone())
                .kind(ButtonKind::Ghost)
                .view(t, move |s: &mut S| {
                    send(s, KnowledgeDocumentIntent::OpenCrumb(id.clone()));
                })
                .min_h(touch_height(t, size)),
        );
    }
    out
}

fn revision(t: &Tokens, page: &KnowledgeDocumentPage, cx: Cx) -> Option<El> {
    let (size, l) = cx;
    let r = page.revision.as_ref()?;
    let (number, when) = (r.number.to_string(), ago(l, r.ago));
    let line = r.by.as_ref().map_or_else(
        || say(W::RevisionAnon, l, &[("number", &number), ("ago", &when)]),
        |who| {
            say(
                W::Revision,
                l,
                &[("number", &number), ("who", who), ("ago", &when)],
            )
        },
    );
    Some(
        typography::meta(t, size, line.clone())
            .key(KNOWLEDGE_REVISION_KEY)
            .role("text")
            .label(line)
            .wrap(),
    )
}

pub(super) fn head<S: 'static>(
    t: &Tokens,
    page: &KnowledgeDocumentPage,
    host: KnowledgeDocumentHost<S>,
    cx: Cx,
    layer: &mut Vec<El>,
) -> El {
    let (size, l) = cx;
    let mut title = row().w_full().gap(t.layout.space.sm).center_y().child(
        typography::page_title(t, size, page.title.clone())
            .key(KNOWLEDGE_TITLE_KEY)
            .role("heading")
            .grow(1.0)
            .shrink()
            .wrap(),
    );
    if size.is_compact() {
        let word = if page.properties_open {
            W::HideProperties
        } else {
            W::ShowProperties
        };
        let send = host.send;
        title = title.child(
            ButtonProps::new("knowledge-properties-toggle", word.text(l))
                .kind(ButtonKind::Ghost)
                .view(t, move |s: &mut S| {
                    send(s, KnowledgeDocumentIntent::ToggleProperties);
                })
                .min_h(touch_height(t, size)),
        );
    }
    let tools = row()
        .key("knowledge-document-tools")
        .role("toolbar")
        .label(W::Page.text(l))
        .w_full()
        .gap(t.layout.space.sm)
        .flex_wrap()
        .child(knowledge_modes(t, &page.modes, size, host.modes))
        .child(knowledge_language(
            t,
            &page.languages,
            (size, host.language),
            layer,
        ));
    col()
        .w_full()
        .gap(t.layout.space.sm)
        .child(crumbs(t, page, cx, host.send))
        .child(title)
        .child(tools)
        .children(revision(t, page, cx))
        .children(knowledge_language_fallback(
            t,
            &page.languages,
            size,
            host.language,
        ))
}
