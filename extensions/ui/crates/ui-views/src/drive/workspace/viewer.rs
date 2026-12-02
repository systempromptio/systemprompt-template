//! The document drawn as its format reads: Markdown and text by paragraph
//! with the comment marks beside them, an image, a PDF a page at a time
//! from the page image the host rasterises, sheets and slides read only for
//! now, and a file of any other kind offered for download.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::markdown::Markdown;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::skeleton::Skeleton;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, ScrollSpec, col, row};
use systemprompt_ui_components::typography;

use super::bar::action;
use super::formats::{pdf_bar, picture, read_only};
use super::index::index;
use super::model::{DocBody, WorkspaceDocument};
use super::words::{WorkspaceWords as W, count};
use super::{Send, WorkspaceIntent};
use crate::drive::PREVIEW_MEASURE;
use crate::transcript::RowRef;

const VIEWER_KEY: &str = "workspace-viewer";

// Why: the skeleton's lines stand for the first paragraph a document most
// often opens on.
pub(super) const BODY_LINES: usize = 4;

pub(super) type Ctx<S> = (SizeClass, Locale, Send<S>);

pub(super) fn main<S: 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    size: SizeClass,
    send: Send<S>,
) -> El {
    let s = &t.layout.space;
    let mut main = row().key("workspace-main").w_full().grow(1.0).min_h(s.none);
    if doc.panes.outline && !doc.outline.is_empty() {
        main = main.child(index(t, doc, size, send));
    }
    let page = col()
        .key(VIEWER_KEY)
        .role("document")
        .label(doc.name.clone())
        .grow(1.0)
        .h_full()
        .min_h(s.none)
        .scroll(ScrollSpec::default())
        .scroll_edge_fade(s.lg)
        .px(s.md)
        .pb(s.md)
        .child(
            col()
                .key("workspace-measure")
                .w_full()
                .max_w(PREVIEW_MEASURE)
                .gap(s.md)
                .child(body(t, doc, doc.panes.marks, (size, doc.locale, send))),
        );
    main.child(page)
}

// Why: Present shows the document alone with only the way out; the marks
// and the drawer stay behind.
pub(super) fn presenting<S: 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    size: SizeClass,
    send: Send<S>,
) -> El {
    let s = &t.layout.space;
    col()
        .key("workspace-presenting")
        .w_full()
        .h_full()
        .min_h(s.none)
        .child(row().w_full().px(s.md).py(s.sm).justify_end().child(action(
            t,
            (
                "workspace-exit-present",
                W::ExitPresent.text(doc.locale),
                ButtonKind::Secondary,
            ),
            (false, size),
            (send, WorkspaceIntent::ExitPresent),
        )))
        .child(
            col()
                .key(VIEWER_KEY)
                .role("document")
                .label(doc.name.clone())
                .w_full()
                .grow(1.0)
                .min_h(s.none)
                .scroll(ScrollSpec::default())
                .px(s.lg)
                .child(body(t, doc, false, (size, doc.locale, send))),
        )
}

fn body<S: 'static>(t: &Tokens, doc: &WorkspaceDocument, marks: bool, cx: Ctx<S>) -> El {
    let (size, locale, _) = cx;
    let slot = col().key("workspace-body").w_full().gap(t.layout.space.sm);
    match &doc.body {
        DocBody::Loading => slot
            .role("status")
            .label(W::Loading.text(locale))
            .busy(true)
            .child(
                Skeleton::new("workspace-lines", W::Loading.text(locale))
                    .lines(BODY_LINES)
                    .build(t)
                    .a11y_hidden(),
            ),
        DocBody::Markdown(paras) | DocBody::Text(paras) if paras.is_empty() => {
            slot.child(note(t, "workspace-empty", W::Empty.text(locale), size))
        },
        DocBody::Markdown(paras) => slot.children(paras.iter().enumerate().map(|(i, p)| {
            let words = Markdown::new(format!("para-text-{i}"), p.clone())
                .label(W::Workspace.text(locale))
                .selectable(true)
                .view(t, |_: &mut S, _| {});
            paragraph(t, doc, (i, words), marks, cx)
        })),
        DocBody::Text(paras) => slot.children(paras.iter().enumerate().map(|(i, p)| {
            let words = typography::mono(t, size, p.clone())
                .key(format!("para-text-{i}"))
                .wrap();
            paragraph(t, doc, (i, words), marks, cx)
        })),
        DocBody::Image(pixels) => slot.child(picture(
            t,
            "workspace-image",
            &doc.name,
            pixels.as_ref(),
            W::ImageLoading.text(locale),
        )),
        DocBody::Pdf {
            page,
            count: pages,
            image,
        } => {
            let at = page.to_string();
            let of = pages.to_string();
            let label = W::PdfPage.say(locale, &[("page", &at), ("count", &of)]);
            slot.child(pdf_bar(t, (*page, *pages, &label), cx))
                .child(picture(
                    t,
                    "pdf-page",
                    &label,
                    image.as_ref(),
                    W::PdfPageLoading.text(locale),
                ))
        },
        _ => read_only(t, doc, slot, cx),
    }
}

pub(super) fn note(t: &Tokens, key: &str, words: &str, size: SizeClass) -> El {
    typography::meta(t, size, words).key(key.to_owned()).wrap()
}

pub(super) fn download<S: 'static>(t: &Tokens, (size, locale, send): Ctx<S>) -> El {
    action(
        t,
        (
            "workspace-download",
            W::Download.text(locale),
            ButtonKind::Secondary,
        ),
        (false, size),
        (send, WorkspaceIntent::Download),
    )
}

// Why: a paragraph with open threads on it carries its mark, which opens
// them; with the marks shown a reader who may comment gets Comment beside
// every paragraph, which asks the host to open the popup there.
fn paragraph<S: 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    (i, words): (usize, El),
    marks: bool,
    (size, locale, send): Ctx<S>,
) -> El {
    let s = &t.layout.space;
    let para = row()
        .key(format!("para-{i}"))
        .w_full()
        .gap(s.sm)
        .child(col().grow(1.0).shrink().min_w(s.none).child(words));
    if !marks {
        return para;
    }
    let here: Vec<&RowRef> = doc
        .threads
        .list()
        .iter()
        .filter(|th| th.marks(i))
        .map(|th| &th.id)
        .collect();
    let mut aside = col().key(format!("para-marks-{i}")).gap(s.xxs);
    if let Some(first) = here.first() {
        aside = aside.child(action(
            t,
            (
                &format!("mark-{i}"),
                &count(W::MarksHere, locale, here.len()),
                ButtonKind::Secondary,
            ),
            (false, size),
            (send, WorkspaceIntent::OpenThread((*first).clone())),
        ));
    }
    if doc.can_comment {
        aside = aside.child(action(
            t,
            (
                &format!("comment-on-{i}"),
                W::NewComment.text(locale),
                ButtonKind::Ghost,
            ),
            (false, size),
            (send, WorkspaceIntent::CommentOn(RowRef(i.to_string()))),
        ));
    }
    para.child(aside)
}
