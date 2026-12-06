//! The knowledge page on the kit's page scaffold: the way back to the Brain,
//! the read's state, and the tree beside the open document (stacked at
//! Compact, where the open document replaces the tree).

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::page::{Empty, Page};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};

use super::document::document;
use super::state::{KnowledgePage, KnowledgeRead};
use super::strings::KnowledgeWords as W;
use super::tree::{frame, tree};
use super::{KnowledgeDispatch, KnowledgeHost, KnowledgeIntent};
use crate::drive::states::{StateWords, button, denied, failed, placeholder_rows};

pub const KNOWLEDGE_KEY: &str = "knowledge";
pub const ENTRY_KEY: &str = "brain-knowledge";

const SKELETON_ROWS: usize = 5;
const TREE_SHARE: f32 = 0.32;

#[must_use]
pub fn node_key(id: &str) -> String {
    format!("knowledge-node-{id}")
}

pub(super) fn act<S: 'static>(
    t: &Tokens,
    (key, label, kind): (&str, &str, ButtonKind),
    size: SizeClass,
    (send, intent): (KnowledgeDispatch<S>, KnowledgeIntent),
) -> El {
    let props = ButtonProps::new(key.to_owned(), label.to_owned()).kind(kind);
    button(t, &props, size, move |s: &mut S| send(s, intent.clone()))
}

pub fn entry<S: 'static>(
    t: &Tokens,
    locale: Locale,
    size: SizeClass,
    press: impl Fn(&mut S) + 'static,
) -> El {
    let props = ButtonProps::new(ENTRY_KEY, W::Knowledge.text(locale)).kind(ButtonKind::Secondary);
    button(t, &props, size, press)
}

pub fn brain_entry<S: 'static>(
    t: &Tokens,
    (size, locale): (SizeClass, Locale),
    send: crate::brain::Dispatch<S>,
) -> El {
    entry(t, locale, size, move |s: &mut S| {
        send(s, crate::brain::BrainIntent::OpenKnowledge);
    })
}

pub fn knowledge_page<S: 'static>(
    t: &Tokens,
    page: &KnowledgePage,
    host: KnowledgeHost<S>,
    size: SizeClass,
) -> El {
    let locale = page.locale;
    let back = act(
        t,
        (
            "knowledge-to-brain",
            W::Back.text(locale),
            ButtonKind::Ghost,
        ),
        size,
        (host.send, KnowledgeIntent::Back),
    );
    let mut scaffold = Page::new(KNOWLEDGE_KEY, W::Knowledge.text(locale))
        .size_class(size)
        .locale(locale)
        .back(back);
    if !size.is_compact() {
        scaffold = scaffold.description(W::Description.text(locale));
    }
    scaffold.child(content(t, page, host, size)).build(t)
}

fn content<S: 'static>(
    t: &Tokens,
    page: &KnowledgePage,
    host: KnowledgeHost<S>,
    size: SizeClass,
) -> El {
    let locale = page.locale;
    let words = |key, title, cause, next| StateWords {
        key,
        title,
        cause,
        next,
    };
    match &page.read {
        KnowledgeRead::Loading => placeholder_rows(
            t,
            "knowledge-loading",
            W::Loading.text(locale),
            SKELETON_ROWS,
            |i| frame(t, format!("knowledge-loading-row-{i}"), 0, size),
        ),
        KnowledgeRead::Denied => denied(
            t,
            &words(
                "knowledge-denied",
                W::DeniedTitle.text(locale),
                W::Denied.text(locale),
                W::NextDenied.text(locale),
            ),
            size,
            None,
        ),
        KnowledgeRead::Failed { cause } => {
            let retry = act(
                t,
                (
                    "knowledge-retry",
                    W::Retry.text(locale),
                    ButtonKind::Secondary,
                ),
                size,
                (host.send, KnowledgeIntent::Retry),
            );
            failed(
                t,
                &words(
                    "knowledge-failed",
                    W::Unavailable.text(locale),
                    cause,
                    W::NextLoad.text(locale),
                ),
                size,
                retry,
            )
        },
        KnowledgeRead::Ready if page.nodes.is_empty() => Empty::new(
            "knowledge-empty",
            W::EmptyTitle.text(locale),
            W::EmptyLine.text(locale),
        )
        .build(t, size),
        KnowledgeRead::Ready => ready(t, page, host, size),
    }
}

fn ready<S: 'static>(
    t: &Tokens,
    page: &KnowledgePage,
    host: KnowledgeHost<S>,
    size: SizeClass,
) -> El {
    let s = &t.layout.space;
    if size.is_compact() {
        return page.open.as_ref().map_or_else(
            || tree(t, page, host, size),
            |open| document(t, open, page.locale, host, size),
        );
    }
    let shown = page.open.as_ref().map_or_else(
        || {
            col().key("knowledge-choose").w_full().child(
                Empty::new(
                    "knowledge-none",
                    W::Document.text(page.locale),
                    W::Choose.text(page.locale),
                )
                .build(t, size),
            )
        },
        |open| document(t, open, page.locale, host, size),
    );
    row()
        .key("knowledge-split")
        .w_full()
        .gap(s.lg)
        .child(col().w_frac(TREE_SHARE).child(tree(t, page, host, size)))
        .child(col().grow(1.0).min_w(s.none).child(shown))
}
