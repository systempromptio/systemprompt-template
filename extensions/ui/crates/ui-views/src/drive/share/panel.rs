//! The share panel put together, and the Share button whose popover holds
//! it: the invite, the people, the reason the panel is live or shut, what
//! the instance refused, the public links and invitations, and the foot.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::popover::{Placement, Popover};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, el, row};
use systemprompt_ui_components::typography;

use super::invites::invites;
use super::links::{button, links};
use super::model::{ShareOffer, SharePanel};
use super::people::{invite, people};
use super::strings::ShareWords as W;
use super::transfer::transfer_dialog;
use super::{ShareFields, ShareHost, ShareIntent};

pub const SHARE_KEY: &str = "share-panel";

// Why: the popover's widest measure in body-text ems, a person's line and
// their level beside it.
const MEASURE: f32 = 28.0;

pub fn share_panel<S: 'static>(
    t: &Tokens,
    panel: &SharePanel,
    fields: ShareFields<'_>,
    (size, host): (SizeClass, ShareHost<S>),
    layer: &mut Vec<El>,
) -> El {
    let l = panel.locale;
    let s = &t.layout.space;
    let mut body = col()
        .key(SHARE_KEY)
        .role("group")
        .label(W::ShareTitle.say(l, &[("name", panel.name.as_str())]))
        .w_full()
        .max_w(t.kit.ty.ui.size * MEASURE)
        .gap(s.sm)
        .child(invite(t, panel, fields, (size, host)))
        .child(typography::item_title(t, size, W::People.text(l)));
    body = if panel.loading {
        body.child(typography::caption(t, size, W::Loading.text(l)).key("share-loading"))
    } else {
        body.child(people(t, panel, (size, host), layer))
    };
    body = match &panel.refusal {
        Some(refused) => body.child(
            InlineNotice::new("share-refused", refused.clone())
                .size_class(size)
                .build(t),
        ),
        None => body.child(
            typography::caption(t, size, panel.reason())
                .key("share-reason")
                .wrap(),
        ),
    };
    if panel.links_offered {
        body = body.child(links(t, panel, fields, (size, host)));
    }
    if panel.live() || !panel.invites.is_empty() {
        body = body.child(invites(t, panel, size, host.send));
    }
    transfer_dialog(t, panel, (size, host.send), layer);
    body.child(foot(t, panel, host))
}

fn foot<S: 'static>(t: &Tokens, panel: &SharePanel, host: ShareHost<S>) -> El {
    let l = panel.locale;
    let send = host.send;
    let mut foot = row()
        .key("share-foot")
        .w_full()
        .gap(t.layout.space.xs)
        .child(button(
            t,
            (
                "share-copy".to_owned(),
                W::CopyLink.text(l),
                ButtonKind::Ghost,
            ),
            false,
            (send, ShareIntent::CopyDocumentLink),
        ));
    if panel.offer == ShareOffer::SignIn {
        foot = foot.child(button(
            t,
            (
                "share-sign-in".to_owned(),
                W::SignIn.text(l),
                ButtonKind::Secondary,
            ),
            false,
            (send, ShareIntent::SignIn),
        ));
    }
    if matches!(panel.offer, ShareOffer::Governance | ShareOffer::SignIn) {
        foot = foot.child(button(
            t,
            (
                "share-governance".to_owned(),
                W::Governance.text(l),
                ButtonKind::Ghost,
            ),
            false,
            (send, ShareIntent::OpenGovernance),
        ));
    }
    foot
}

pub fn share_popover<S: 'static>(
    t: &Tokens,
    panel: &SharePanel,
    fields: ShareFields<'_>,
    (size, host): (SizeClass, ShareHost<S>),
    layer: &mut Vec<El>,
) -> El {
    let l = panel.locale;
    let send = host.send;
    let intent = if panel.open {
        ShareIntent::Close
    } else {
        ShareIntent::Open
    };
    let trigger = ButtonProps::new("share-open", W::Share.text(l))
        .kind(ButtonKind::Ghost)
        .size(ButtonSize::Small)
        .view(t, move |s: &mut S| send(s, intent.clone()));
    popover(t, panel, fields, (size, host), (trigger, layer))
}

// Why: the popover where the workspace bar's Share is the one visible
// trigger: this mounts it on an anchor with no size of its own, which the
// host places at the bar's trailing edge, so Share is never drawn twice.
pub fn share_popover_anchored<S: 'static>(
    t: &Tokens,
    panel: &SharePanel,
    fields: ShareFields<'_>,
    (size, host): (SizeClass, ShareHost<S>),
    layer: &mut Vec<El>,
) -> El {
    let s = &t.layout.space;
    let anchor = el().key("share-open").size(s.none, s.none).a11y_hidden();
    popover(t, panel, fields, (size, host), (anchor, layer))
}

fn popover<S: 'static>(
    t: &Tokens,
    panel: &SharePanel,
    fields: ShareFields<'_>,
    (size, host): (SizeClass, ShareHost<S>),
    (trigger, layer): (El, &mut Vec<El>),
) -> El {
    let l = panel.locale;
    let send = host.send;
    let mut popover = Popover::new("share-popover", trigger)
        .title(panel.name.clone())
        .label(W::ShareTitle.say(l, &[("name", panel.name.as_str())]))
        .open(panel.open)
        .placement(Placement::BottomEnd)
        .on_close(move |s: &mut S| send(s, ShareIntent::Close));
    // Why: the role menus and the transfer dialog stack over the popover,
    // so they join the layer after it.
    let mut above = Vec::new();
    if panel.open {
        popover = popover.child(share_panel(t, panel, fields, (size, host), &mut above));
    }
    let trigger = popover.build(t, layer);
    layer.append(&mut above);
    trigger
}
