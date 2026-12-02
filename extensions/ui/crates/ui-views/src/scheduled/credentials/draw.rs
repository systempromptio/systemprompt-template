//! The credentials pane drawn: its heading and what it is for, the list of
//! credentials by name and kind (expired and missing ones with Save again,
//! each with Grant and Revoke; the managed one without), the empty,
//! loading, offline, refused and failed lines, and the add form.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, row};
use systemprompt_ui_components::typography;

use super::add::add_form;
use super::dialogs::dialogs;
use super::intent::{CredentialsHost, CredentialsIntent as I, credentials_dispatch as dispatch};
use super::model::{
    CredentialHealth, CredentialKind, CredentialsLoad, CredentialsPane, HeldCredential,
};
use super::words::{CredentialsWords as W, one};
use crate::governance::touch_height;

pub const CREDENTIALS_KEY: &str = "credentials-pane";

// Why: a kind's name in the person's language, for the pane and the form.
#[must_use]
pub fn kind_word(locale: Locale, kind: CredentialKind) -> &'static str {
    let word = match kind {
        CredentialKind::GitToken => W::TypeGit,
        CredentialKind::McpToken => W::TypeMcp,
        CredentialKind::McpUrl => W::TypeUrl,
        CredentialKind::Generic => W::TypeGeneric,
    };
    word.text(locale)
}

pub(super) fn button<S: 'static>(
    t: &Tokens,
    (key, label, kind): (String, &str, ButtonKind),
    (disabled, busy, size): (bool, bool, SizeClass),
    press: impl Fn(&mut S) + 'static,
) -> El {
    ButtonProps::new(key, label.to_owned())
        .kind(kind)
        .size(ButtonSize::Small)
        .disabled(disabled || busy)
        .busy(busy)
        .view(t, press)
        .min_h(touch_height(t, size))
}

fn about(l: Locale, held: &HeldCredential) -> String {
    let mut parts = vec![kind_word(l, held.kind).to_owned()];
    match held.health {
        CredentialHealth::Ready => {},
        CredentialHealth::Expired => parts.push(W::Expired.text(l).to_owned()),
        CredentialHealth::Missing => parts.push(W::Missing.text(l).to_owned()),
    }
    parts.push(if held.used_by.is_empty() {
        W::Unused.text(l).to_owned()
    } else {
        one(W::UsedBy, l, ("names", &held.used_by.join(", ")))
    });
    if held.managed {
        parts.push(W::ManagedHint.text(l).to_owned());
    }
    parts.join(", ")
}

fn actions<S: CredentialsHost>(
    t: &Tokens,
    held: &HeldCredential,
    (l, size, busy): (Locale, SizeClass, bool),
) -> El {
    let id = held.id.as_str().to_owned();
    let mut actions = row()
        .key(format!("credential-actions-{id}"))
        .gap(t.layout.space.xs);
    if held.managed {
        return actions.child(
            typography::caption(t, size, W::Managed.text(l))
                .key(format!("credential-managed-{id}")),
        );
    }
    let make = |intent: fn(crate::transcript::RowRef) -> I| {
        let target = held.id.clone();
        move |s: &mut S| dispatch(s, intent(target.clone()))
    };
    if held.health != CredentialHealth::Ready {
        let key = format!("credential-renew-{id}");
        actions = actions.child(button(
            t,
            (key, W::Renew.text(l), ButtonKind::Secondary),
            (false, busy, size),
            make(I::Renew),
        ));
    }
    let grant = button(
        t,
        (
            format!("credential-grant-{id}"),
            W::Grant.text(l),
            ButtonKind::Ghost,
        ),
        (false, busy, size),
        make(I::OpenGrant),
    );
    let revoke = button(
        t,
        (
            format!("credential-revoke-{id}"),
            W::Revoke.text(l),
            ButtonKind::Ghost,
        ),
        (false, busy, size),
        make(I::Revoke),
    );
    actions.child(grant).child(revoke)
}

fn item<S: CredentialsHost>(
    t: &Tokens,
    pane: &CredentialsPane,
    held: &HeldCredential,
    size: SizeClass,
) -> El {
    let l = pane.locale;
    let row = ListRow::new(
        format!("credential-{}", held.id.as_str()),
        held.name.clone(),
    )
    .subtitle(about(l, held))
    .trailing(actions::<S>(t, held, (l, size, pane.saving)))
    .build(t);
    if size.is_compact() {
        row.min_h(touch_height(t, size))
    } else {
        row
    }
}

fn status<S: CredentialsHost>(t: &Tokens, pane: &CredentialsPane, size: SizeClass) -> Option<El> {
    let l = pane.locale;
    let (key, words, retry) = match &pane.load {
        CredentialsLoad::Ready => return None,
        CredentialsLoad::Loading => ("credentials-loading", W::Loading.text(l).to_owned(), false),
        CredentialsLoad::Offline => ("credentials-offline", W::Offline.text(l).to_owned(), false),
        CredentialsLoad::Refused { reason } => (
            "credentials-refused",
            one(W::Refused, l, ("reason", reason)),
            true,
        ),
        CredentialsLoad::Failed { cause } => (
            "credentials-failed",
            one(W::Failed, l, ("cause", cause)),
            true,
        ),
    };
    let line = InlineNotice::new(key, words)
        .size_class(size)
        .build(t)
        .live_region(LiveRegion::Polite);
    if !retry {
        return Some(line);
    }
    let again = button(
        t,
        (
            "credentials-retry".to_owned(),
            W::Retry.text(l),
            ButtonKind::Secondary,
        ),
        (false, false, size),
        |s: &mut S| dispatch(s, I::Retry),
    );
    Some(
        col()
            .key("credentials-notice")
            .w_full()
            .gap(t.layout.space.xs)
            .child(line)
            .child(again),
    )
}

fn list<S: CredentialsHost>(t: &Tokens, pane: &CredentialsPane, size: SizeClass) -> El {
    let l = pane.locale;
    let count = pane.items.len().to_string();
    let heading = one(W::Saved, l, ("count", &count));
    let mut list = col()
        .key("credentials-list")
        .role("list")
        .label(heading.clone())
        .w_full()
        .gap(t.layout.space.xs)
        .child(
            typography::item_title(t, size, heading.clone())
                .key("credentials-count")
                .role("heading")
                .label(heading)
                .level(2),
        );
    if pane.items.is_empty() {
        list = list.child(typography::caption(t, size, W::Empty.text(l)).key("credentials-empty"));
    }
    list.children(pane.items.iter().map(|held| item::<S>(t, pane, held, size)))
}

// Why: the whole pane at a size class; its questions mount in `layer`,
// which the host places at its root.
pub fn credentials_pane<S: CredentialsHost>(
    t: &Tokens,
    pane: &CredentialsPane,
    size: SizeClass,
    layer: &mut Vec<El>,
) -> El {
    let l = pane.locale;
    let title = W::Title.text(l);
    let mut body = col()
        .key(CREDENTIALS_KEY)
        .role("region")
        .label(title)
        .busy(pane.saving)
        .w_full()
        .gap(t.layout.space.md)
        .child(
            typography::section_title(t, size, title)
                .key("credentials-title")
                .role("heading")
                .label(title)
                .level(1),
        )
        .child(typography::caption(t, size, W::Description.text(l)).key("credentials-description"));
    if let Some(line) = status::<S>(t, pane, size) {
        body = body.child(line);
    }
    if !matches!(pane.load, CredentialsLoad::Ready | CredentialsLoad::Offline) {
        return body;
    }
    dialogs::<S>(t, pane, layer);
    body = body.child(list::<S>(t, pane, size));
    if pane.load == CredentialsLoad::Offline {
        return body;
    }
    if pane.adding {
        return body.child(add_form::<S>(t, pane, size));
    }
    body.child(button(
        t,
        (
            "credentials-add".to_owned(),
            W::Add.text(l),
            ButtonKind::Secondary,
        ),
        (false, false, size),
        |s: &mut S| dispatch(s, I::OpenAdd),
    ))
}
