//! The Messages rail: the four conversation sections, each with its rows and
//! its empty line, then the people and agents directory with its search.

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::chip::{Chip, ChipTone};
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col, row};
use systemprompt_ui_components::typography;

use super::common::{action, load_state, pressable, section};
use super::strings::{BizWords as W, say, word};
use super::{
    ConversationClass, ConversationRow, DirectoryRow, MessagesHost, MessagesIntent, MessagesModel,
    PartyKind, ThreadAccess,
};
use crate::governance::two_line_height;

pub(super) fn agent_badge(t: &Tokens, key: String, l: Locale) -> El {
    Chip::new(key, word(l, W::AgentBadge))
        .tone(ChipTone::Info)
        .build(t)
}

fn conversation_row<S: 'static>(
    t: &Tokens,
    (c, l): (&ConversationRow, Locale),
    send: fn(&mut S, MessagesIntent),
    size: SizeClass,
) -> El {
    let key = format!("conversation-{}", c.id.0);
    let avatar_id = if c.avatar_id.is_empty() {
        c.id.0.as_str()
    } else {
        c.avatar_id.as_str()
    };
    let face = if c.kind == PartyKind::Group {
        Avatar::new(avatar_id, "#")
    } else {
        Avatar::new(avatar_id, c.title.clone())
    };
    let mut entry = ListRow::new(key.clone(), c.title.clone())
        .leading(face.build(t))
        .selected(c.selected);
    if c.kind == PartyKind::Group && !c.public {
        entry = entry.subtitle(word(l, W::Private));
    }
    if c.unread > 0 {
        let count = c.unread.to_string();
        entry = entry.trailing(
            Chip::new(format!("{key}-unread"), count)
                .tone(ChipTone::AccentSubtle)
                .build(t),
        );
    }
    pressable(entry, size, send, MessagesIntent::Open(c.id.clone()))
        .build(t)
        .min_h(two_line_height(t, size))
}

fn conversation_section<S: 'static>(
    t: &Tokens,
    (key, title, empty): (&str, W, W),
    (rows, l): (&[ConversationRow], Locale),
    send: fn(&mut S, MessagesIntent),
    size: SizeClass,
) -> El {
    let rows = rows
        .iter()
        .map(|c| conversation_row(t, (c, l), send, size))
        .collect();
    section(t, (key, word(l, title)), rows, (size, word(l, empty)))
}

fn can_add(model: &MessagesModel) -> bool {
    model.thread.as_ref().is_some_and(|thread| {
        thread.access == ThreadAccess::Member
            && matches!(
                thread.class,
                ConversationClass::Group | ConversationClass::AgentOnly
            )
    })
}

fn person_row<S: 'static>(
    t: &Tokens,
    (p, l): (&DirectoryRow, Locale),
    (send, add): (fn(&mut S, MessagesIntent), bool),
    size: SizeClass,
) -> El {
    let key = format!("person-{}", p.id.0);
    let mut trailing = Vec::new();
    if p.kind == PartyKind::Agent {
        trailing.push(agent_badge(t, format!("{key}-agent"), l));
    }
    if add {
        let add_key = format!("{key}-add");
        trailing.push(action(
            t,
            (add_key.as_str(), word(l, W::AddMember)),
            (ButtonKind::Ghost, false),
            send,
            MessagesIntent::AddMember(p.id.clone()),
            size,
        ));
    }
    let mut entry = ListRow::new(key.clone(), p.name.clone())
        .leading(Avatar::new(p.id.0.as_str(), p.name.clone()).build(t))
        .selected(p.selected);
    if !p.handle.is_empty() {
        entry = entry.subtitle(p.handle.clone());
    }
    if !trailing.is_empty() {
        entry = entry.trailing(
            row()
                .key(format!("{key}-trailing"))
                .gap(t.layout.space.xxs)
                .center_y()
                .children(trailing),
        );
    }
    pressable(entry, size, send, MessagesIntent::StartDm(p.id.clone()))
        .build(t)
        .min_h(two_line_height(t, size))
}

fn people<S: 'static>(
    t: &Tokens,
    model: &MessagesModel,
    (search, host): (&TextEdit, MessagesHost<S>),
    size: SizeClass,
) -> El {
    let l = model.locale;
    let add = can_add(model);
    let field = TextFieldProps::new("people-search", word(l, W::SearchPeople))
        .placeholder(word(l, W::SearchPeople))
        .labelless()
        .view(t, search, host.search);
    let send = host.send;
    let state = load_state(
        t,
        ("people-read", word(l, W::PeopleSection)),
        &model.people_load,
        (size, l),
        move |s: &mut S| send(s, MessagesIntent::Refresh),
    );
    let list = state.unwrap_or_else(|| {
        let rows = model
            .people
            .iter()
            .map(|p| person_row(t, (p, l), (send, add), size))
            .collect();
        section(
            t,
            ("people-list", word(l, W::PeopleSection)),
            rows,
            (size, word(l, W::NoPeople)),
        )
    });
    col()
        .key("people")
        .w_full()
        .gap(t.layout.space.xs)
        .child(field)
        .child(list)
}

#[expect(
    clippy::too_many_lines,
    reason = "one element tree or match, read top to bottom"
)]
pub(super) fn rail<S: 'static>(
    t: &Tokens,
    model: &MessagesModel,
    (search, host): (&TextEdit, MessagesHost<S>),
    size: SizeClass,
) -> El {
    let l = model.locale;
    let send = host.send;
    let s = &t.layout.space;
    let summary = if model.unread > 0 {
        let count = model.unread.to_string();
        say(l, W::Unread, &[("count", count.as_str())])
    } else {
        word(l, W::AllRead).to_owned()
    };
    let steps = row()
        .key("rail-steps")
        .w_full()
        .gap(s.xs)
        .center_y()
        .child(
            typography::meta(t, size, summary)
                .key("rail-unread")
                .truncate()
                .shrink()
                .min_w(s.none),
        )
        .child(row().grow(1.0))
        .child(action(
            t,
            ("rail-new-group", word(l, W::NewGroup)),
            (ButtonKind::Secondary, false),
            send,
            MessagesIntent::NewGroup,
            size,
        ))
        .child(action(
            t,
            ("rail-browse", word(l, W::BrowseGroups)),
            (ButtonKind::Ghost, false),
            send,
            MessagesIntent::Browse,
            size,
        ));
    let state = load_state(
        t,
        ("messages-read", word(l, W::Messages)),
        &model.load,
        (size, l),
        move |s: &mut S| send(s, MessagesIntent::Retry),
    );
    let sections = state.map_or_else(
        || {
            vec![
                conversation_section(
                    t,
                    ("messages-groups", W::GroupsSection, W::NoGroups),
                    (&model.groups, l),
                    send,
                    size,
                ),
                conversation_section(
                    t,
                    ("messages-direct", W::DirectSection, W::NoDirect),
                    (&model.direct, l),
                    send,
                    size,
                ),
                conversation_section(
                    t,
                    ("messages-agents", W::AgentsSection, W::NoAgents),
                    (&model.agents, l),
                    send,
                    size,
                ),
                conversation_section(
                    t,
                    (
                        "messages-agent-conversations",
                        W::AgentConversationsSection,
                        W::NoAgentConversations,
                    ),
                    (&model.agent_conversations, l),
                    send,
                    size,
                ),
            ]
        },
        |state| vec![state],
    );
    col()
        .key("rail")
        .w_full()
        .gap(s.md)
        .child(steps)
        .children(sections)
        .child(people(t, model, (search, host), size))
}
