//! An artifact's body by its kind: the table, form, list and text that a
//! person can work in, the kinds that only draw, an earlier version shown
//! read-only under its banner, and the small buttons every edit control
//! shares.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::table::{DataTable, TableColumn};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;
use systemprompt_ui_sections::artifact::{
    Artifact, ArtifactBody, ArtifactIntent, ArtifactSay, EditTarget,
};

use super::host::{ArtifactEdits, InlineHost};
use super::keys::part_key;
use super::{convert, dashboard, edit_list, edit_text, form, image, metrics, table};

pub(super) type At = (Locale, SizeClass);

// Why: a ghost button at the hit height, enabled or drawn disabled; every
// edit control is one, so none is hidden when it cannot act.
pub(super) fn button<S: 'static>(
    t: &Tokens,
    size: SizeClass,
    (key, words): (String, &str),
    enabled: bool,
    press: impl Fn(&mut S) + 'static,
) -> El {
    ButtonProps::new(key, words)
        .kind(ButtonKind::Ghost)
        .size(ButtonSize::Small)
        .disabled(!enabled)
        .view(t, press)
        .min_h(crate::look::hit(t, size))
        .min_w(crate::look::hit(t, size))
}

pub(super) fn body<S: 'static>(
    t: &Tokens,
    at: At,
    (art, base, edits): (&Artifact, &str, &ArtifactEdits),
    body: &ArtifactBody,
    host: InlineHost<S>,
) -> El {
    if let Some(version) = art.look.preview
        && let Some(shelved) = art.look.shelf.get(version)
    {
        return preview(t, at, (art, base), (version, &shelved.body), host);
    }
    match body {
        ArtifactBody::Table { columns, rows } => {
            table::table(t, at, (art, base, edits), (columns, rows), host)
        },
        ArtifactBody::Form {
            fields,
            submit_label,
        } => form::form(
            t,
            at,
            (art, base, edits),
            (fields, submit_label.as_deref()),
            host,
        ),
        ArtifactBody::List { items } => edit_list::list(t, at, (art, base, edits), items, host),
        ArtifactBody::Text { markdown } if art.look.edit.open == Some(EditTarget::Markdown) => {
            edit_text::area(t, at, (art, base, edits), markdown, host)
        },
        other => read_only::<S>(t, at, (base, &art.title), other),
    }
}

// Why: a body drawn with no control in it: a kind that only draws, a block
// of a dashboard and an earlier version under preview. `stem` is the base
// its parts are keyed under: `<stem>-body`, `<stem>-metrics`.
pub(super) fn read_only<S: 'static>(
    t: &Tokens,
    (locale, size): At,
    (stem, title): (&str, &str),
    body: &ArtifactBody,
) -> El {
    let key = part_key(stem, "body");
    match body {
        ArtifactBody::Table { columns, rows } => DataTable::new(key, title.to_owned())
            .columns(
                columns
                    .iter()
                    .map(|c| TableColumn::new(c.key.clone(), c.label.clone(), c.numeric))
                    .collect(),
            )
            .rows(
                rows.iter()
                    .map(|r| r.iter().map(|v| convert::cell(locale, v)).collect())
                    .collect(),
            )
            .empty(ArtifactSay::Empty.text(locale))
            .build(t),
        ArtifactBody::Metrics { tiles } => metrics::metrics(t, (locale, size), stem, tiles),
        ArtifactBody::Image(picture) => image::image(t, (locale, size), stem, picture),
        ArtifactBody::Dashboard { blocks } => {
            dashboard::dashboard::<S>(t, (locale, size), stem, blocks)
        },
        other => convert::body::<S>(t, locale, (key, title), other),
    }
}

fn preview<S: 'static>(
    t: &Tokens,
    (locale, size): At,
    (art, base): (&Artifact, &str),
    (version, shelved): (u32, &ArtifactBody),
    host: InlineHost<S>,
) -> El {
    let s = &t.layout.space;
    let said = ArtifactSay::ShowingVersion.say(locale, &[("n", &version.to_string())]);
    let id = art.id.clone();
    let back = button(
        t,
        size,
        (
            part_key(base, "back-to-latest"),
            ArtifactSay::BackToLatest.text(locale),
        ),
        true,
        move |state: &mut S| {
            let intent = ArtifactIntent::PreviewVersion {
                id: id.clone(),
                version: None,
            };
            host.go(state, intent);
        },
    );
    let banner = row()
        .key(part_key(base, "preview-banner"))
        .role("status")
        .label(said.clone())
        .w_full()
        .gap(s.sm)
        .center_y()
        .child(
            typography::meta(t, size, said)
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .a11y_hidden(),
        )
        .child(back);
    col()
        .key(part_key(base, "body"))
        .w_full()
        .gap(s.xs)
        .child(banner)
        .child(read_only::<S>(
            t,
            (locale, size),
            (&format!("{base}-preview"), &art.title),
            shelved,
        ))
}
