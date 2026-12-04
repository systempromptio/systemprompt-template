//! The invite field and the people with access: the owner first, then each
//! grant with its level, which a menu changes, moves to ownership or takes
//! away while the panel is live; a folder's grant is shown, never changed.

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::chip::Chip;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::mention_field::{AGENT_ID, MentionField};
use systemprompt_ui_components::menu::{Menu, MenuItem};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use super::model::{Grantee, ShareLevel, ShareOffer, SharePanel};
use super::strings::ShareWords as W;
use super::{ShareFields, ShareHost, ShareIntent};
use crate::transcript::RowRef;

pub(super) const NO_KEYS: [&str; 0] = [];

pub(super) fn invite<S: 'static>(
    t: &Tokens,
    panel: &SharePanel,
    fields: ShareFields<'_>,
    (size, host): (SizeClass, ShareHost<S>),
) -> El {
    let l = panel.locale;
    let named = fields.invite.edit.pills().any(|(_, id)| id != AGENT_ID);
    let refused = panel.offer == ShareOffer::Refused;
    let placeholder = if refused {
        panel.reason()
    } else {
        W::Invite.text(l).to_owned()
    };
    let field = MentionField::new("share-invite", W::Invite.text(l))
        .placeholder(placeholder)
        .people(fields.found.to_vec())
        .agent(false)
        .locale(l)
        .size_class(size)
        .disabled(!panel.live())
        .view(t, fields.invite, host.invite);
    let send = host.send;
    let mut button = ButtonProps::new("share-invite-send", W::InviteSend.text(l));
    if refused {
        button = button.tooltip(panel.reason(), NO_KEYS);
    }
    let button = button
        .kind(ButtonKind::Primary)
        .size(ButtonSize::Small)
        .disabled(!panel.live() || !named)
        .busy(panel.busy)
        .view(t, move |s: &mut S| send(s, ShareIntent::Invite));
    row()
        .key("share-invite-row")
        .w_full()
        .gap(t.layout.space.xs)
        .items_start()
        .child(
            col()
                .grow(1.0)
                .shrink()
                .min_w(t.layout.space.none)
                .child(field),
        )
        .child(button)
}

pub(super) fn people<S: 'static>(
    t: &Tokens,
    panel: &SharePanel,
    (size, host): (SizeClass, ShareHost<S>),
    layer: &mut Vec<El>,
) -> El {
    let l = panel.locale;
    let s = &t.layout.space;
    let owner = panel.owner_name();
    let mut list = col()
        .key("share-people")
        .role("list")
        .label(W::People.text(l))
        .w_full()
        .gap(s.xs)
        .child(line(
            t,
            size,
            ("share-person-owner", &owner, None),
            Chip::new("share-owner-level", W::Owner.text(l)).build(t),
        ));
    for person in &panel.people {
        let end = level(t, panel, person, host, layer);
        let note = person
            .folder
            .as_ref()
            .map(|f| W::FromFolder.say(l, &[("folder", f.as_str())]))
            .or_else(|| person.email.clone());
        let key = format!("share-person-{}", person.user.as_str());
        list = list.child(line(t, size, (&key, &person.name, note), end));
    }
    list
}

fn line(
    t: &Tokens,
    size: SizeClass,
    (key, name, note): (&str, &str, Option<String>),
    end: El,
) -> El {
    let s = &t.layout.space;
    let mut copy = col()
        .grow(1.0)
        .shrink()
        .min_w(s.none)
        .child(typography::body(t, size, name).truncate());
    if let Some(note) = note {
        copy = copy.child(typography::caption(t, size, note).truncate());
    }
    row()
        .key(key.to_owned())
        .role("listitem")
        .label(name.to_owned())
        .w_full()
        .gap(s.sm)
        .center_y()
        .child(Avatar::new(key.to_owned(), name.to_owned()).build(t))
        .child(copy)
        .child(end)
}

fn level<S: 'static>(
    t: &Tokens,
    panel: &SharePanel,
    person: &Grantee,
    host: ShareHost<S>,
    layer: &mut Vec<El>,
) -> El {
    let l: Locale = panel.locale;
    let id = person.user.as_str().to_owned();
    let word = person.level.word(l);
    if person.folder.is_some() || !panel.live() {
        return Chip::new(format!("share-level-{id}"), word).build(t);
    }
    let send = host.send;
    let row_ref = RowRef(id.clone());
    let label = W::LevelOf.say(l, &[("name", person.name.as_str())]);
    let toggle = row_ref.clone();
    let trigger = ButtonProps::new(format!("share-level-{id}"), word)
        .kind(ButtonKind::Ghost)
        .size(ButtonSize::Small)
        .view(t, move |s: &mut S| {
            send(s, ShareIntent::OpenRoles(toggle.clone()));
        })
        .label(label.clone());
    let open = panel.roles.as_ref() == Some(&person.user);
    let closing = row_ref.clone();
    let mut menu = Menu::new(format!("share-roles-{id}"), label, trigger)
        .open(open)
        .on_close(move |s: &mut S| send(s, ShareIntent::OpenRoles(closing.clone())));
    for choice in ShareLevel::GRANTED {
        let row = row_ref.clone();
        menu = menu.item(
            MenuItem::new(format!("share-role-{id}-{}", choice.key()), choice.word(l))
                .checked(choice == person.level)
                .on_select(move |s: &mut S| {
                    send(
                        s,
                        ShareIntent::SetRole {
                            row: row.clone(),
                            level: choice,
                        },
                    );
                }),
        );
    }
    let (owner_row, remove_row) = (row_ref.clone(), row_ref);
    menu = menu
        .separator(format!("share-roles-{id}-rule"))
        .item(
            MenuItem::new(format!("share-role-{id}-owner"), W::MakeOwner.text(l))
                .on_select(move |s: &mut S| send(s, ShareIntent::AskTransfer(owner_row.clone()))),
        )
        .item(
            MenuItem::new(format!("share-role-{id}-remove"), W::Remove.text(l))
                .danger(true)
                .on_select(move |s: &mut S| send(s, ShareIntent::Remove(remove_row.clone()))),
        );
    menu.build(t, layer)
}
