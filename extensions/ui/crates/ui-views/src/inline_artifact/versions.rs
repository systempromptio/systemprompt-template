//! The versions an artifact's head opens: newest first, each with its title,
//! whether it is the current one or one this run never held, and Preview and
//! Restore, drawn disabled for the current version and one not held. It
//! draws in place under the head, since a transcript row has no layer for a
//! popover.

use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;
use systemprompt_ui_sections::artifact::{
    Artifact, ArtifactIntent, ArtifactSay, EditOp, VersionRef,
};

use super::body::button;
use super::host::InlineHost;
use super::keys::{part_key, preview_key, restore_key, version_row_key};

pub(super) fn versions<S: 'static>(
    t: &Tokens,
    at: (Locale, SizeClass),
    (art, base): (&Artifact, &str),
    host: InlineHost<S>,
) -> El {
    let (locale, size) = at;
    let s = &t.layout.space;
    let mut out = col()
        .key(part_key(base, "versions"))
        .role("list")
        .label(ArtifactSay::VersionsTitle.text(locale))
        .w_full()
        .gap(s.xxs)
        .child(typography::item_title(
            t,
            size,
            ArtifactSay::VersionsTitle.text(locale),
        ));
    for v in art.look.shelf.refs(art.version) {
        out = out.child(entry(t, at, (art, base), &v, host));
    }
    out
}

fn facts_of(v: &VersionRef, state: &str) -> String {
    if state.is_empty() {
        v.title.clone()
    } else {
        format!("{}, {state}", v.title)
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "one element tree or match, read top to bottom"
)]
fn entry<S: 'static>(
    t: &Tokens,
    (locale, size): (Locale, SizeClass),
    (art, base): (&Artifact, &str),
    v: &VersionRef,
    host: InlineHost<S>,
) -> El {
    let s = &t.layout.space;
    let name = ArtifactSay::Version.say(locale, &[("n", &v.version.to_string())]);
    let state = if v.current {
        ArtifactSay::Current.text(locale)
    } else if v.held {
        ""
    } else {
        ArtifactSay::NotHeld.text(locale)
    };
    let usable = v.held && !v.current;
    let (id, version) = (art.id.clone(), v.version);
    let preview = button(
        t,
        size,
        (
            preview_key(base, version),
            ArtifactSay::Preview.text(locale),
        ),
        usable,
        move |state: &mut S| {
            let intent = ArtifactIntent::PreviewVersion {
                id: id.clone(),
                version: Some(version),
            };
            host.go(state, intent);
        },
    );
    let id = art.id.clone();
    let restore = button(
        t,
        size,
        (
            restore_key(base, version),
            ArtifactSay::Restore.text(locale),
        ),
        usable,
        move |state: &mut S| {
            let op = EditOp::Restore { version };
            host.go(state, ArtifactIntent::Edit { id: id.clone(), op });
        },
    );
    let facts = facts_of(v, state);
    let lead = col()
        .gap(s.none)
        .grow(1.0)
        .shrink()
        .min_w(s.none)
        .child(typography::body(t, size, name.clone()).a11y_hidden())
        .child(
            typography::meta(t, size, facts.clone())
                .truncate()
                .a11y_hidden(),
        );
    let line = if size == SizeClass::Compact {
        col()
            .w_full()
            .gap(s.xxs)
            .child(lead)
            .child(row().gap(s.xxs).child(preview).child(restore))
    } else {
        row()
            .w_full()
            .gap(s.sm)
            .center_y()
            .child(lead)
            .child(preview)
            .child(restore)
    };
    line.key(version_row_key(base, version))
        .role("listitem")
        .label(name)
        .description(facts)
}
