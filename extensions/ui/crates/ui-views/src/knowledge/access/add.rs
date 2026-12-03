//! The add row: which kind of subject to share with (a person, a role or a
//! group, from the kit's menu), the kit's mention field listing the host's
//! matches for that kind, and the button that hands the named subjects to
//! the host, which grants them read.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::mention_field::{AGENT_ID, MentionField};
use systemprompt_ui_components::menu::{Menu, MenuItem};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};

use super::model::{GrantSubjectKind, KnowledgeAccessView};
use super::words::AccessWords as W;
use super::{KnowledgeAccessFields, KnowledgeAccessHost, KnowledgeAccessIntent};

pub(super) fn add<S: 'static>(
    t: &Tokens,
    view: &KnowledgeAccessView,
    fields: KnowledgeAccessFields<'_>,
    host: KnowledgeAccessHost<S>,
    layer: &mut Vec<El>,
) -> El {
    let l = view.locale;
    let size = fields.size;
    let send = host.send;
    let prompt = view.kind.add_word(l);
    let named = fields.add.edit.pills().any(|(_, id)| id != AGENT_ID);
    let field = MentionField::new("knowledge-access-add", W::AddField.text(l))
        .placeholder(prompt)
        .people(fields.found.to_vec())
        .agent(false)
        .locale(l)
        .size_class(size)
        .disabled(view.adding)
        .view(t, fields.add, host.add);
    let button = ButtonProps::new("knowledge-access-add-send", W::Add.text(l))
        .kind(ButtonKind::Primary)
        .size(ButtonSize::Small)
        .disabled(view.adding || !named)
        .busy(view.adding)
        .view(t, move |s: &mut S| send(s, KnowledgeAccessIntent::Add))
        .label(prompt.to_owned());
    let kinds = kinds(t, view, send, layer);
    let s = &t.layout.space;
    let field = col().grow(1.0).shrink().min_w(s.none).child(field);
    let root = if size.is_compact() {
        col()
            .w_full()
            .gap(s.xs)
            .child(kinds)
            .child(field)
            .child(button)
    } else {
        row()
            .w_full()
            .gap(s.xs)
            .items_start()
            .child(kinds)
            .child(field)
            .child(button)
    };
    root.key("knowledge-access-add-row")
        .role("group")
        .label(prompt.to_owned())
}

fn kinds<S: 'static>(
    t: &Tokens,
    view: &KnowledgeAccessView,
    send: super::AccessDispatch<S>,
    layer: &mut Vec<El>,
) -> El {
    let l = view.locale;
    let label = W::AddKind.say(l, &[("kind", view.kind.word(l))]);
    let trigger = ButtonProps::new("knowledge-access-kind", view.kind.word(l))
        .kind(ButtonKind::Secondary)
        .size(ButtonSize::Small)
        .view(t, move |s: &mut S| {
            send(s, KnowledgeAccessIntent::OpenKinds);
        })
        .label(label.clone());
    let mut menu = Menu::new("knowledge-access-kinds", label, trigger)
        .open(view.kinds_open)
        .on_close(move |s: &mut S| send(s, KnowledgeAccessIntent::OpenKinds));
    for kind in GrantSubjectKind::ALL {
        menu = menu.item(
            MenuItem::new(
                format!("knowledge-access-kind-{}", kind.key()),
                kind.add_word(l),
            )
            .checked(kind == view.kind)
            .on_select(move |s: &mut S| send(s, KnowledgeAccessIntent::ChooseKind(kind))),
        );
    }
    menu.build(t, layer)
}
