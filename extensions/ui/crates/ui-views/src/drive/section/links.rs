//! The Share sheet's public links: the one just made (shown once, to copy),
//! each link with how often it was opened and the way to revoke it, and the
//! way to make another.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, row};
use systemprompt_ui_components::typography;
use systemprompt_ui_sections::drive::sharing::ShareState;
use systemprompt_ui_sections::drive::{DriveIntent, DrivePort, DriveState};

use super::Cx;
use super::kit::{day, held, press, props};
use super::share::{heading, line};
use super::words::DriveWords as W;

pub(super) fn links<P: DrivePort + 'static>(
    t: &Tokens,
    state: &DriveState,
    share: &ShareState,
    cx: Cx<P>,
) -> Vec<El> {
    let l = state.locale;
    let (size, send) = cx;
    let held_links = share
        .held
        .as_ref()
        .map_or(&[][..], |held| held.links.as_slice());
    let mut out = vec![heading(t, "drive-links-heading", W::Links.text(l), size)];
    if share.made.is_some() {
        out.push(
            InlineNotice::new("drive-link-made", W::LinkMade.text(l))
                .size_class(size)
                .action(W::CopyLink.text(l), press(send, DriveIntent::CopyMadeLink))
                .build(t),
        );
    }
    if held_links.is_empty() {
        out.push(
            typography::meta(t, size, W::NoLinks.text(l))
                .key("drive-no-links")
                .wrap(),
        );
    }
    out.extend(held_links.iter().enumerate().map(|(at, link)| {
        let opened = W::LinkOpened.say(l, &[("count", &link.opened.to_string())]);
        let until = link
            .expires
            .and_then(|at| day(l, at))
            .map(|date| W::LinkExpires.say(l, &[("date", &date)]));
        let title = until.unwrap_or_else(|| format!("{} {}", W::Links.text(l), at + 1));
        line(
            t,
            format!("drive-link-{}", link.id),
            (&title, &opened),
            Some((W::Revoke, DriveIntent::RevokeLink(link.id.clone()))),
            l,
            share.working,
            cx,
        )
    }));
    let create = props(
        (
            "drive-link-create",
            W::CreateLink.text(l),
            ButtonKind::Secondary,
        ),
        None,
        size,
    )
    .disabled(share.working)
    .view(t, press(send, DriveIntent::CreateLink));
    out.push(row().w_full().child(held(t, size, create)));
    out
}
