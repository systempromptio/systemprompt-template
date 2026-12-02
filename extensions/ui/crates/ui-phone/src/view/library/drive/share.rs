//! The reader's share pane, read only: the owner, your access, who else
//! may see the document and from which folder, and the internal link to copy.

use systemprompt_models::documents::client::{DriveAccess, DriveGrant};
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::grouped::{self, GroupedCard, GroupedRow};
use systemprompt_ui_components::notice::{Callout, CalloutTone, InlineNotice};
use systemprompt_ui_components::theme::rune::El;
use systemprompt_ui_components::theme::rune_kit::glyphs::COPY;

use super::super::super::{Ctx, control, touch};
use super::list::status;
use super::strings::LibraryWords as W;
use super::{say, word};
use crate::state::PhoneState;
use crate::state::library::Load;

fn level(s: &PhoneState, level: &str) -> String {
    let key = match level {
        "owner" => W::LevelOwn,
        "edit" => W::LevelEdit,
        "comment" => W::LevelComment,
        "view" | "read" => W::LevelView,
        "share" => W::LevelShare,
        _ => return level.to_owned(),
    };
    word(s, key).to_owned()
}

fn grant_row(c: &Ctx<'_>, s: &PhoneState, grant: &DriveGrant) -> El {
    let who = grant
        .display_name
        .clone()
        .unwrap_or_else(|| grant.subject_value.clone());
    let what = level(s, &grant.level);
    let mut entry =
        GroupedRow::new(format!("grant-{}", grant.grant_id), who.clone()).meta(what.clone());
    let mut words = format!("{who}, {what}");
    if let Some(from) = &grant.inherited_from {
        let line = say(s, W::Inherited, &[("folder", &from.name)]);
        words = format!("{words}, {line}");
        entry = entry.subtitle(line);
    }
    entry.label(words).build(c.t)
}

pub(super) fn pane(c: &Ctx<'_>, s: &PhoneState) -> Vec<El> {
    let reader = &s.library.reader;
    let mut out = vec![grouped::section_label(
        c.t,
        "share-heading",
        word(s, W::ShareHint),
    )];
    match (&reader.share_load, &reader.access) {
        (Load::Failed(why), _) => out.push(
            InlineNotice::new("share-failed", format!("{} {why}", word(s, W::ShareFailed)))
                .size_class(c.size)
                .build(c.t),
        ),
        (Load::Ready, Some(access)) => out.push(access_card(c, s, access)),
        _ => out.push(status(
            c,
            "share-loading",
            word(s, W::ShareLoading).to_owned(),
        )),
    }
    out.push(touch(
        ButtonProps::new("copy-link", word(s, W::CopyLink))
            .size(control(c.size))
            .kind(ButtonKind::Secondary)
            .glyph(&COPY)
            .disabled(reader.id.is_none() || !s.library_offers_all())
            .view(c.t, PhoneState::library_copy),
        c,
    ));
    if !s.library_offers_all() {
        out.push(status(
            c,
            "link-not-offered",
            super::not_offered(s).to_owned(),
        ));
    }
    if reader.copied {
        out.push(
            Callout::new(
                "link-copied",
                CalloutTone::Info,
                word(s, W::LinkCopied),
                word(s, W::LinkCopiedHint),
            )
            .size_class(c.size)
            .build(c.t),
        );
    }
    out
}

fn access_card(c: &Ctx<'_>, s: &PhoneState, access: &DriveAccess) -> El {
    let rows = [
        GroupedRow::new("share-owner", word(s, W::Owner))
            .meta(access.owner.clone())
            .label(format!("{}, {}", word(s, W::Owner), access.owner))
            .build(c.t),
        GroupedRow::new("share-mine", word(s, W::YourAccess))
            .meta(level(s, &access.my_access))
            .label(format!(
                "{}, {}",
                word(s, W::YourAccess),
                level(s, &access.my_access)
            ))
            .build(c.t),
    ]
    .into_iter()
    .chain(
        access
            .grants
            .iter()
            .chain(&access.inherited)
            .map(|g| grant_row(c, s, g)),
    );
    GroupedCard::new("share-rows", grouped::inset(c.t, None))
        .rows(rows)
        .build(c.t)
}
