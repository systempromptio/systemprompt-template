//! The open node: its name, the languages it holds, a line when the
//! person's language is missing and English stands in, the body, and the
//! folder's access under it.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col};
use systemprompt_ui_components::typography;

use super::access::access;
use super::body::body;
use super::page::act;
use super::state::KnowledgeOpen;
use super::strings::{KnowledgeWords as W, language, languages};
use super::{KnowledgeHost, KnowledgeIntent};

const HEADING_KEY: &str = "knowledge-heading";

pub(super) fn document<S: 'static>(
    t: &Tokens,
    open: &KnowledgeOpen,
    locale: Locale,
    host: KnowledgeHost<S>,
    size: SizeClass,
) -> El {
    let s = &t.layout.space;
    let mut part = col()
        .key("knowledge-document")
        .role("group")
        .label(open.name.clone())
        .w_full()
        .gap(s.sm);
    if size.is_compact() {
        part = part.child(act(
            t,
            (
                "knowledge-all",
                W::AllFolders.text(locale),
                ButtonKind::Ghost,
            ),
            size,
            (host.send, KnowledgeIntent::CloseNode),
        ));
    }
    part = part.child(
        typography::section_title(t, size, open.name.clone())
            .key(HEADING_KEY)
            .role("heading")
            .level(2)
            .wrap(),
    );
    if !open.languages.is_empty() {
        part = part.child(
            typography::meta(
                t,
                size,
                W::Languages.say(
                    locale,
                    &[("list", languages(locale, &open.languages).as_str())],
                ),
            )
            .key("knowledge-languages")
            .wrap(),
        );
    }
    if open.document.is_some() && !open.translated {
        part = part.child(
            typography::meta(
                t,
                size,
                W::NotTranslated.say(
                    locale,
                    &[
                        ("wanted", language(locale, locale)),
                        ("shown", language(locale, open.shown)),
                    ],
                ),
            )
            .key("knowledge-not-translated")
            .wrap(),
        );
    }
    part.child(body::<S>(t, open, locale, size))
        .child(access(t, open, locale, host, size))
}
