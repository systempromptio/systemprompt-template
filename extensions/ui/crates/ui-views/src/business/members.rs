//! The Members destination: everyone the instance lists, people and agents
//! in two labelled groups, a search, each with a Message action that opens
//! (or starts) the direct conversation, and a selection that starts a named
//! group. It is one column at every width, and the page says in place of
//! its rows when it is loading, empty, denied or offline.

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::checkbox::CheckboxProps;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col, row};
use systemprompt_ui_components::typography;

use super::common::{Flow, PageFrame, action, page_with, section};
use super::members_state::state;
use super::messages_rail::agent_badge;
use super::strings::{BizWords as W, say, word};
use super::{DirectoryRow, MembersHost, MembersIntent, MembersLoad, MembersModel, PartyKind};
use crate::governance::{muted_line, touch_height, two_line_height};
use crate::transcript::RowRef;

/// The two fields the page edits through the host's lenses.
#[derive(Debug, Clone, Copy)]
pub struct MembersEdits<'a> {
    pub search: &'a TextEdit,
    pub group: &'a TextEdit,
}

fn message_button<S: 'static>(
    t: &Tokens,
    (m, l): (&DirectoryRow, Locale),
    (send, opening): (fn(&mut S, MembersIntent), Option<&RowRef>),
    size: SizeClass,
) -> El {
    let id = m.id.clone();
    let label = if opening == Some(&m.id) {
        word(l, W::Opening)
    } else {
        word(l, W::MessageAction)
    };
    ButtonProps::new(format!("member-message-{}", m.id.0), label)
        .kind(ButtonKind::Secondary)
        .size(ButtonSize::Small)
        .disabled(opening.is_some())
        .view(t, move |s: &mut S| {
            send(s, MembersIntent::Message(id.clone()));
        })
        .min_h(touch_height(t, size))
        .label(say(l, W::MessageNamed, &[("name", m.name.as_str())]))
}

fn member_row<S: 'static>(
    t: &Tokens,
    (m, l): (&DirectoryRow, Locale),
    (host, opening): (MembersHost<S>, Option<&RowRef>),
    size: SizeClass,
) -> El {
    let key = format!("member-{}", m.id.0);
    let s = &t.layout.space;
    let send = host.send;
    let id = m.id.clone();
    let mut check = CheckboxProps::new(format!("{key}-select"), m.name.clone(), m.selected);
    if !m.handle.is_empty() {
        check = check.description(m.handle.clone());
    }
    let who = row()
        .key(format!("{key}-who"))
        .w_full()
        .gap(s.sm)
        .center_y()
        .child(Avatar::new(m.id.0.as_str(), m.name.clone()).build(t))
        .child(
            check
                .view(t, move |s: &mut S| {
                    send(s, MembersIntent::ToggleSelect(id.clone()));
                })
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .min_h(touch_height(t, size)),
        );
    let acts = row()
        .key(format!("{key}-acts"))
        .gap(s.xs)
        .center_y()
        .children((m.kind == PartyKind::Agent).then(|| agent_badge(t, format!("{key}-agent"), l)))
        .child(message_button(t, (m, l), (send, opening), size));
    let body = if size.is_compact() {
        col().gap(s.xs).child(who).child(acts)
    } else {
        row().gap(s.sm).center_y().child(who.grow(1.0)).child(acts)
    };
    body.key(key)
        .w_full()
        .min_h(two_line_height(t, size))
        .py(s.xxs)
}

fn group_bar<S: 'static>(
    t: &Tokens,
    (model, l): (&MembersModel, Locale),
    (name, host): (&TextEdit, MembersHost<S>),
    size: SizeClass,
) -> El {
    let send = host.send;
    let count = model.group.chosen.to_string();
    let field = TextFieldProps::new("members-group-name", word(l, W::GroupName)).view(
        t,
        name,
        host.group_name,
    );
    let problem = model
        .group
        .bad_name
        .then(|| muted_line(t, "members-group-problem", word(l, W::BadGroupName), size));
    col()
        .key("members-group")
        .role("form")
        .label(word(l, W::StartGroup))
        .w_full()
        .gap(t.layout.space.xs)
        .child(typography::meta(
            t,
            size,
            say(l, W::SelectedCount, &[("count", count.as_str())]),
        ))
        .child(field)
        .children(problem)
        .child(
            row()
                .key("members-group-steps")
                .gap(t.layout.space.xs)
                .child(action(
                    t,
                    ("members-clear", word(l, W::ClearSelection)),
                    (ButtonKind::Ghost, false),
                    (send, MembersIntent::ClearSelection),
                    size,
                ))
                .child(action(
                    t,
                    ("members-start-group", word(l, W::StartGroup)),
                    (ButtonKind::Primary, false),
                    (send, MembersIntent::CreateGroup),
                    size,
                )),
        )
}

fn listing<S: 'static>(
    t: &Tokens,
    model: &MembersModel,
    host: MembersHost<S>,
    size: SizeClass,
) -> El {
    let l = model.locale;
    let none = |missing: W| {
        if model.searching {
            W::NoMembers
        } else {
            missing
        }
    };
    let groups = [
        (
            ("members-people", W::PeopleSection, none(W::MembersNoPeople)),
            &model.people,
        ),
        (
            ("members-agents", W::AgentsSection, none(W::MembersNoAgents)),
            &model.agents,
        ),
    ];
    let sections = groups.into_iter().map(|((key, title, empty), rows)| {
        let rows = rows
            .iter()
            .map(|m| member_row(t, (m, l), (host, model.opening.as_ref()), size))
            .collect();
        section(t, (key, word(l, title)), rows, (size, word(l, empty)))
    });
    col()
        .key("members-list")
        .w_full()
        .gap(t.layout.space.md)
        .children(sections)
}

pub fn members_page<S: 'static>(
    t: &Tokens,
    model: &MembersModel,
    edits: MembersEdits<'_>,
    host: MembersHost<S>,
    size: SizeClass,
) -> El {
    let l = model.locale;
    let send = host.send;
    let search = TextFieldProps::new("members-search", word(l, W::SearchMembers)).view(
        t,
        edits.search,
        host.search,
    );
    let listed =
        state(t, (&model.load, l), send, size).unwrap_or_else(|| listing(t, model, host, size));
    let group = (model.group.chosen > 0 && model.load == MembersLoad::Ready)
        .then(|| group_bar(t, (model, l), (edits.group, host), size));
    let frame = PageFrame {
        key: "members-page",
        title: word(l, W::Members),
        place: model.place,
        size,
        flow: Flow::Scroll,
    };
    let trailing = vec![action(
        t,
        ("members-refresh", word(l, W::Refresh)),
        (ButtonKind::Ghost, false),
        (send, MembersIntent::Refresh),
        size,
    )];
    page_with(
        t,
        &frame,
        Some(word(l, W::MembersDescription)),
        trailing,
        std::iter::once(search)
            .chain(group)
            .chain([listed])
            .collect(),
    )
}
