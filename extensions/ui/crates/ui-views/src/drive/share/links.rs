//! Public links: the expiry picked in the kit's date-time input and Create,
//! the new link shown once with Copy, and each active link with its opens
//! and a Revoke that asks again. Shut, with the reason, unless live.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::chip::Chip;
use systemprompt_ui_components::date_time::DateTimeInput;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use super::model::{PublicLinkLine, Revoking, ShareOffer, SharePanel};
use super::people::NO_KEYS;
use super::rules::LinkRule;
use super::strings::ShareWords as W;
use super::{ShareFields, ShareHost, ShareIntent};
use crate::transcript::RowRef;

pub(super) fn button<S: 'static>(
    t: &Tokens,
    (key, label, kind): (String, &str, ButtonKind),
    disabled: bool,
    (send, intent): (fn(&mut S, ShareIntent), ShareIntent),
) -> El {
    ButtonProps::new(key, label.to_owned())
        .kind(kind)
        .size(ButtonSize::Small)
        .disabled(disabled)
        .view(t, move |s: &mut S| send(s, intent.clone()))
}

pub(super) fn links<S: 'static>(
    t: &Tokens,
    panel: &SharePanel,
    fields: ShareFields<'_>,
    (size, host): (SizeClass, ShareHost<S>),
) -> El {
    let l = panel.locale;
    let s = &t.layout.space;
    let live = panel.live();
    let send = host.send;
    let mut section = col()
        .key("share-links")
        .role("group")
        .label(W::LinksTitle.text(l))
        .w_full()
        .gap(s.xs)
        .child(typography::item_title(t, size, W::LinksTitle.text(l)))
        .child(typography::caption(t, size, W::LinksHint.text(l)).wrap())
        .child(
            typography::caption(t, size, W::LinksRules.text(l))
                .key("share-link-rules")
                .wrap(),
        );
    if let Some(url) = &panel.new_link {
        section = section.child(made(t, l, url, size, send));
    }
    let expiry = DateTimeInput::new(
        "share-link-expiry",
        W::LinksExpiry.text(l),
        host.expiry,
        host.zone,
        host.choose_zone,
    )
    .zones(fields.zones)
    .locale(l)
    .size_class(size)
    .disabled(!live)
    .build(t, fields.expiry);
    let mut create = ButtonProps::new("share-link-create", W::LinksCreate.text(l))
        .kind(ButtonKind::Secondary)
        .size(ButtonSize::Small)
        .disabled(!live || panel.link_rule.is_some());
    if panel.offer == ShareOffer::Refused {
        create = create.tooltip(panel.reason(), NO_KEYS);
    }
    section = section
        .child(expiry)
        .child(create.view(t, move |s: &mut S| send(s, ShareIntent::CreateLink)));
    if let Some(rule) = panel.link_rule {
        let word = match rule {
            LinkRule::Days => W::RuleDays,
            LinkRule::Password => W::RulePassword,
        };
        section = section.child(
            InlineNotice::new("share-link-rule", word.text(l))
                .size_class(size)
                .build(t),
        );
    }
    if let Some(reason) = &panel.link_refused {
        section = section.child(
            InlineNotice::new(
                "share-link-refused",
                W::LinksRefused.say(l, &[("reason", reason.as_str())]),
            )
            .size_class(size)
            .build(t),
        );
    }
    if !live {
        return section;
    }
    if panel.links.is_empty() {
        return section
            .child(typography::caption(t, size, W::LinksNone.text(l)).key("share-links-none"));
    }
    let list = panel.links.iter().fold(
        col().key("share-link-list").role("list").w_full().gap(s.xs),
        |list, link| list.child(line(t, panel, link, size, send)),
    );
    section.child(list)
}

fn made<S: 'static>(
    t: &Tokens,
    l: Locale,
    url: &str,
    size: SizeClass,
    send: fn(&mut S, ShareIntent),
) -> El {
    let s = &t.layout.space;
    col()
        .key("share-link-made")
        .role("group")
        .label(W::LinksNew.text(l))
        .w_full()
        .gap(s.xxs)
        .child(
            typography::mono(t, size, url)
                .key("share-link-url")
                .truncate_middle(),
        )
        .child(typography::caption(t, size, W::LinksOnce.text(l)).wrap())
        .child(
            row()
                .gap(s.xs)
                .child(button(
                    t,
                    (
                        "share-link-copy".to_owned(),
                        W::LinksCopy.text(l),
                        ButtonKind::Primary,
                    ),
                    false,
                    (send, ShareIntent::CopyNewLink),
                ))
                .child(button(
                    t,
                    (
                        "share-link-hide".to_owned(),
                        W::LinksHide.text(l),
                        ButtonKind::Ghost,
                    ),
                    false,
                    (send, ShareIntent::HideNewLink),
                )),
        )
}

fn line<S: 'static>(
    t: &Tokens,
    panel: &SharePanel,
    link: &PublicLinkLine,
    size: SizeClass,
    send: fn(&mut S, ShareIntent),
) -> El {
    let l = panel.locale;
    let s = &t.layout.space;
    let id = link.id.as_str();
    let title = W::LinksExpires.say(l, &[("date", link.expires.as_str())]);
    let opens = link.opened.as_ref().map_or_else(
        || W::LinksNever.text(l).to_owned(),
        |o| {
            let count = o.count.to_string();
            W::LinksOpens.say(l, &[("count", count.as_str()), ("when", o.last.as_str())])
        },
    );
    let mut entry = row()
        .key(format!("share-link-{id}"))
        .role("listitem")
        .label(title.clone())
        .w_full()
        .gap(s.xs)
        .center_y()
        .child(
            col()
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .child(typography::body(t, size, title))
                .child(typography::caption(t, size, opens)),
        );
    if link.password {
        entry = entry
            .child(Chip::new(format!("share-link-lock-{id}"), W::LinksProtected.text(l)).build(t));
    }
    let row_ref = RowRef(id.to_owned());
    let asking = panel.revoking == Some(Revoking::Link(link.id.clone()));
    if asking {
        return entry
            .child(button(
                t,
                (
                    format!("share-link-keep-{id}"),
                    W::Cancel.text(l),
                    ButtonKind::Ghost,
                ),
                panel.busy,
                (send, ShareIntent::CancelRevoke),
            ))
            .child(button(
                t,
                (
                    format!("share-link-confirm-{id}"),
                    W::LinksConfirm.text(l),
                    ButtonKind::Danger,
                ),
                panel.busy,
                (send, ShareIntent::RevokeLink(row_ref)),
            ));
    }
    entry.child(button(
        t,
        (
            format!("share-link-revoke-{id}"),
            W::LinksRevoke.text(l),
            ButtonKind::Ghost,
        ),
        panel.busy,
        (send, ShareIntent::AskRevokeLink(row_ref)),
    ))
}
