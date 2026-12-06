//! The folder's access as Drive share levels: the person's own level and the
//! people the host has read, with the way to change them in the Drive's share
//! panel only for someone who may share the folder; anyone else reads the
//! levels and a line saying who can change them.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col};
use systemprompt_ui_components::typography;

use super::page::act;
use super::state::{AccessLine, KnowledgeOpen};
use super::strings::KnowledgeWords as W;
use super::{KnowledgeHost, KnowledgeIntent};

fn person(line: &AccessLine, locale: Locale) -> String {
    let key = if line.through { W::Through } else { W::Person };
    key.say(
        locale,
        &[
            ("name", line.name.as_str()),
            ("level", line.level.word(locale)),
        ],
    )
}

pub(super) fn access<S: 'static>(
    t: &Tokens,
    open: &KnowledgeOpen,
    locale: Locale,
    host: KnowledgeHost<S>,
    size: SizeClass,
) -> El {
    let s = &t.layout.space;
    let mine = open.access.mine.map_or_else(
        || W::NoLevel.text(locale).to_owned(),
        |level| W::YourAccess.say(locale, &[("level", level.word(locale))]),
    );
    let mut part = col()
        .key("knowledge-access")
        .role("group")
        .label(W::Access.text(locale))
        .w_full()
        .gap(s.xxs)
        .pt(s.md)
        .child(
            typography::item_title(t, size, W::Access.text(locale))
                .role("heading")
                .level(3),
        )
        .child(
            typography::body(t, size, mine)
                .key("knowledge-access-mine")
                .wrap(),
        )
        .children(open.access.people.iter().enumerate().map(|(i, line)| {
            typography::meta(t, size, person(line, locale))
                .key(format!("knowledge-access-{i}"))
                .wrap()
        }));
    let document = open.document.clone().filter(|_| open.access.can_change());
    part = match document {
        Some(document) => part.child(act(
            t,
            (
                "knowledge-manage-access",
                W::ManageAccess.text(locale),
                ButtonKind::Secondary,
            ),
            size,
            (host.send, KnowledgeIntent::ManageAccess(document)),
        )),
        None => part.child(
            typography::meta(t, size, W::ReadOnly.text(locale))
                .key("knowledge-access-read-only")
                .wrap(),
        ),
    };
    part
}
