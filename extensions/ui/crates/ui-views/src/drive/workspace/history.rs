//! The History tab: each revision with who made it and when, and Restore
//! on every one but the revision the document stands at, where the reader
//! may edit.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::page::section_card;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, el, row};

use super::bar::action;
use super::model::WorkspaceDocument;
use super::words::{WorkspaceWords as W, one};
use super::{Send, WorkspaceIntent};
use crate::drive::preview::muted;
use crate::drive::strings::revision;
use crate::drive::{RevisionLine, ago_words, dated};

fn line<S: 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    r: &RevisionLine,
    (size, send): (SizeClass, Send<S>),
) -> El {
    let locale = doc.locale;
    let id = r.id.as_str();
    let entry = dated(
        t,
        format!("revision-{id}"),
        revision(locale, &r.label, &r.by, &r.when.absolute),
        (&r.label, &r.by, ago_words(locale, r.when.ago_ms)),
        size,
    );
    if !doc.can_restore || doc.head.as_ref() == Some(&r.id) {
        return entry;
    }
    let s = &t.layout.space;
    let label = one(W::RestoreRevision, locale, ("label", &r.label));
    row()
        .key(format!("revision-row-{id}"))
        .w_full()
        .gap(s.sm)
        .center_y()
        .child(el().grow(1.0).min_w(s.none).child(entry))
        .child(
            action(
                t,
                (
                    &format!("revision-restore-{id}"),
                    W::Restore.text(locale),
                    ButtonKind::Secondary,
                ),
                (false, size),
                (send, WorkspaceIntent::Restore(r.id.clone())),
            )
            .label(label),
        )
}

pub(super) fn history<S: 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    (size, send): (SizeClass, Send<S>),
) -> El {
    let locale = doc.locale;
    let title = (Some(W::History.text(locale)), None);
    if doc.revisions.is_empty() {
        let none = muted(t, "no-history", W::NoHistory.text(locale), size);
        return section_card(t, "workspace-history", title, vec![none]);
    }
    let rows = doc
        .revisions
        .iter()
        .map(|r| line(t, doc, r, (size, send)))
        .collect();
    section_card(t, "workspace-history", title, rows)
}
