//! The Members destination: everyone the instance lists, a search, each
//! member with a Message action that opens (or starts) the direct message,
//! and a selection that starts a named group. It is one column at every
//! width, and the page says in place of its rows when it is loading, empty,
//! denied or offline.

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::checkbox::CheckboxProps;
use systemprompt_ui_components::chip::Chip;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col, row};
use systemprompt_ui_components::typography;

use super::common::{PageFrame, action, page};
use super::members_state::state;
use super::strings::{BizWords as W, say, word};
use super::{
    GroupDraft, GroupProblem, MemberKind, MemberRow, MembersHost, MembersIntent, MembersLoad,
    MembersModel,
};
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
    (m, l): (&MemberRow, Locale),
    (send, opening): (fn(&mut S, MembersIntent), Option<&RowRef>),
    size: SizeClass,
) -> El {
    let id = m.id.clone();
    let busy = opening.is_some();
    let label = if opening == Some(&m.id) {
        word(l, W::Opening)
    } else {
        word(l, W::MessageAction)
    };
    ButtonProps::new(format!("member-message-{}", m.id.0), label)
        .kind(ButtonKind::Secondary)
        .size(ButtonSize::Small)
        .disabled(busy)
        .view(t, move |s: &mut S| {
            send(s, MembersIntent::Message(id.clone()))
        })
        .min_h(touch_height(t, size))
        .label(say(l, W::MessageNamed, &[("name", m.name.as_str())]))
}

fn member_row<S: 'static>(
    t: &Tokens,
    (m, l): (&MemberRow, Locale),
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
    let kind = match m.kind {
        MemberKind::Person => W::MemberPerson,
        MemberKind::Anonymous => W::MemberGuest,
    };
    let label = Chip::new(format!("{key}-kind"), word(l, kind))
        .quiet(true)
        .build(t);
    let who = row()
        .key(format!("{key}-who"))
        .w_full()
        .gap(s.sm)
        .center_y()
        .child(Avatar::new(m.id.0.as_str(), m.name.clone()).build(t))
        .child(
            check
                .view(t, move |s: &mut S| {
                    send(s, MembersIntent::ToggleSelect(id.clone()))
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
        .child(label)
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
    (draft, l): (&GroupDraft, Locale),
    (name, host): (&TextEdit, MembersHost<S>),
    size: SizeClass,
) -> El {
    let send = host.send;
    let count = draft.chosen.to_string();
    let field = TextFieldProps::new("members-group-name", word(l, W::GroupName)).view(
        t,
        name,
        host.group_name,
    );
    let problem = draft.problem.map(|p| {
        let key = match p {
            GroupProblem::BadName => W::BadGroupName,
            GroupProblem::NeedsMore => W::GroupNeedsMore,
        };
        muted_line(t, "members-group-problem", word(l, key), size)
    });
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
                    (ButtonKind::Ghost, draft.busy),
                    send,
                    MembersIntent::ClearSelection,
                    size,
                ))
                .child(action(
                    t,
                    ("members-start-group", word(l, W::StartGroup)),
                    (ButtonKind::Primary, draft.busy),
                    send,
                    MembersIntent::CreateGroup,
                    size,
                )),
        )
}

fn search_row<S: 'static>(
    t: &Tokens,
    l: Locale,
    (search, host): (&TextEdit, MembersHost<S>),
    size: SizeClass,
) -> El {
    let send = host.send;
    let field = TextFieldProps::new("members-search", word(l, W::SearchMembers)).view_with(
        t,
        search,
        host.search,
        move |input| input.on_submit(move |s: &mut S, _| send(s, MembersIntent::Search)),
    );
    row()
        .key("members-search-row")
        .w_full()
        .gap(t.layout.space.xs)
        .center_y()
        .child(field.grow(1.0).shrink().min_w(t.layout.space.none))
        .child(action(
            t,
            ("members-search-go", word(l, W::Search)),
            (ButtonKind::Secondary, false),
            send,
            MembersIntent::Search,
            size,
        ))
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
    let rows = model
        .members
        .iter()
        .map(|m| member_row(t, (m, l), (host, model.opening.as_ref()), size));
    let listed = state(t, (model, l), send, size).unwrap_or_else(|| {
        let more = model.more.then(|| {
            action(
                t,
                ("members-more", word(l, W::LoadMore)),
                (ButtonKind::Ghost, false),
                send,
                MembersIntent::LoadMore,
                size,
            )
        });
        col()
            .key("members-list")
            .w_full()
            .gap(t.layout.space.xxs)
            .children(rows)
            .children(more)
    });
    let failed = model.failed.as_ref().map(|cause| {
        muted_line(
            t,
            "members-failed",
            &say(l, W::ActionFailed, &[("cause", cause.as_str())]),
            size,
        )
    });
    let group = (model.group.chosen > 0 && model.load == MembersLoad::Ready)
        .then(|| group_bar(t, (&model.group, l), (edits.group, host), size));
    let frame = PageFrame {
        key: "members-page",
        title: word(l, W::Members),
        place: model.place,
        size,
    };
    let trailing = vec![action(
        t,
        ("members-refresh", word(l, W::Refresh)),
        (ButtonKind::Ghost, false),
        send,
        MembersIntent::Refresh,
        size,
    )];
    page(
        t,
        &frame,
        trailing,
        vec![search_row(t, l, (edits.search, host), size)]
            .into_iter()
            .chain(group)
            .chain(failed)
            .chain([listed])
            .collect(),
    )
}
