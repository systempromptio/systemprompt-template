//! The grants list: each subject with its badge (inherited or explicit),
//! where the grant comes from, and its level, which a menu changes or
//! revokes for a manager; a reader sees the level as a chip. A change being
//! saved shows on its row, and a person's row offers why they have access.

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::chip::Chip;
use systemprompt_ui_components::empty_state::EmptyState;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::menu::{Menu, MenuItem};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use super::model::{
    AccessGrantLine, GrantLevel, GrantSource, GrantSubjectKind, KnowledgeAccessView,
    KnowledgeGrantTarget,
};
use super::words::AccessWords as W;
use super::{AccessDispatch, KnowledgeAccessIntent};

pub(super) fn grants<S: 'static>(
    t: &Tokens,
    view: &KnowledgeAccessView,
    size: SizeClass,
    send: AccessDispatch<S>,
    layer: &mut Vec<El>,
) -> El {
    let l = view.locale;
    let mut list = col()
        .key("knowledge-access-grants")
        .role("list")
        .label(W::Grants.text(l))
        .w_full()
        .gap(t.layout.space.xs);
    if view.grants.is_empty() {
        return list.child(EmptyState::new("knowledge-access-empty", W::Empty.text(l)).build(t));
    }
    for grant in &view.grants {
        list = list.child(line(t, view, grant, (size, send), layer));
    }
    list
}

fn line<S: 'static>(
    t: &Tokens,
    view: &KnowledgeAccessView,
    grant: &AccessGrantLine,
    (size, send): (SizeClass, AccessDispatch<S>),
    layer: &mut Vec<El>,
) -> El {
    let l = view.locale;
    let s = &t.layout.space;
    let id = grant.subject.row().0;
    let key = format!("knowledge-access-grant-{id}");
    let badge = match grant.source {
        GrantSource::Own => W::Explicit,
        GrantSource::Inherited { .. } => W::Inherited,
    };
    let from = row()
        .gap(s.xs)
        .center_y()
        .child(Chip::new(format!("knowledge-access-badge-{id}"), badge.text(l)).build(t))
        .child(
            typography::caption(t, size, view.source_words(&grant.source))
                .key(format!("knowledge-access-from-{id}"))
                .truncate(),
        );
    let mut copy = col()
        .grow(1.0)
        .shrink()
        .min_w(s.none)
        .child(typography::body(t, size, grant.subject.name.clone()).truncate())
        .child(from);
    if grant.subject.kind != GrantSubjectKind::User {
        copy = copy.child(typography::caption(t, size, grant.subject.kind.word(l)));
    }
    let pending = view.is_pending(&grant.subject.row());
    if pending {
        copy = copy.child(
            typography::caption(t, size, W::Pending.text(l))
                .key(format!("knowledge-access-pending-{id}")),
        );
    }
    let mut end = row()
        .gap(s.xs)
        .center_y()
        .child(level(t, view, grant, (pending, send), layer));
    if grant.subject.kind == GrantSubjectKind::User {
        end = end.child(why(t, view, grant, send));
    }
    let head = row()
        .w_full()
        .gap(s.sm)
        .center_y()
        .child(Avatar::new(key.clone(), grant.subject.name.clone()).build(t))
        .child(copy);
    let label = grant.subject.name.clone();
    if size.is_compact() {
        return col()
            .key(key)
            .role("listitem")
            .label(label)
            .w_full()
            .gap(s.xs)
            .busy(pending)
            .child(head)
            .child(end);
    }
    row()
        .key(key)
        .role("listitem")
        .label(label)
        .w_full()
        .gap(s.sm)
        .center_y()
        .busy(pending)
        .child(head.grow(1.0).shrink().min_w(s.none))
        .child(end)
}

fn why<S: 'static>(
    t: &Tokens,
    view: &KnowledgeAccessView,
    grant: &AccessGrantLine,
    send: AccessDispatch<S>,
) -> El {
    let l = view.locale;
    let row_ref = grant.subject.row();
    let label = W::ExplainOf.say(l, &[("name", grant.subject.name.as_str())]);
    ButtonProps::new(
        format!("knowledge-access-explain-{}", row_ref.0),
        W::Explain.text(l),
    )
    .kind(ButtonKind::Ghost)
    .size(ButtonSize::Small)
    .view(t, move |s: &mut S| {
        send(s, KnowledgeAccessIntent::Explain(row_ref.clone()));
    })
    .label(label)
}

fn level<S: 'static>(
    t: &Tokens,
    view: &KnowledgeAccessView,
    grant: &AccessGrantLine,
    (pending, send): (bool, AccessDispatch<S>),
    layer: &mut Vec<El>,
) -> El {
    let l = view.locale;
    let row_ref = grant.subject.row();
    let id = row_ref.0.clone();
    let word = grant.level.word(l);
    let label = W::LevelOf.say(l, &[("group", grant.subject.name.as_str())]);
    if !view.can_manage() {
        return Chip::new(format!("knowledge-access-level-{id}"), word).build(t);
    }
    let toggle = row_ref.clone();
    let trigger = ButtonProps::new(format!("knowledge-access-level-{id}"), word)
        .kind(ButtonKind::Ghost)
        .size(ButtonSize::Small)
        .busy(pending)
        .disabled(pending)
        .view(t, move |s: &mut S| {
            send(s, KnowledgeAccessIntent::OpenLevels(toggle.clone()));
        })
        .label(label.clone());
    let closing = row_ref.clone();
    let mut menu = Menu::new(format!("knowledge-access-levels-{id}"), label, trigger)
        .open(view.levels_open.as_ref() == Some(&row_ref))
        .on_close(move |s: &mut S| send(s, KnowledgeAccessIntent::OpenLevels(closing.clone())));
    let on_document = matches!(view.target, KnowledgeGrantTarget::Document { .. });
    for choice in GrantLevel::ALL {
        if choice == GrantLevel::NoAccess && !on_document {
            continue;
        }
        let row = row_ref.clone();
        menu = menu.item(
            MenuItem::new(
                format!("knowledge-access-level-{id}-{}", choice.key()),
                choice.word(l),
            )
            .checked(choice == grant.level)
            .on_select(move |s: &mut S| {
                send(
                    s,
                    KnowledgeAccessIntent::SetLevel {
                        row: row.clone(),
                        level: choice,
                    },
                );
            }),
        );
    }
    if grant.source == GrantSource::Own {
        let revoke = row_ref;
        menu = menu
            .separator(format!("knowledge-access-levels-{id}-rule"))
            .item(
                MenuItem::new(format!("knowledge-access-revoke-{id}"), W::Revoke.text(l))
                    .danger(true)
                    .on_select(move |s: &mut S| {
                        send(s, KnowledgeAccessIntent::Revoke(revoke.clone()));
                    }),
            );
    }
    menu.build(t, layer)
}
