//! The pane's frame: a header with the artifact's title, its kind and its
//! version (and Copy for a table), over a scroll holding the body.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::form::FormDraft;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, KeyEvent, ScrollSpec, Tx, col, el, row};
use systemprompt_ui_components::typography;

use super::model::{ArtifactKind, ArtifactView};
use super::strings::ArtifactWords as W;
use super::{ArtifactHost, ArtifactIntent, body, keys, strings};

pub const ARTIFACT_KEY: &str = "artifact";
pub const SUBMIT_KEY: &str = "artifact-submit";
pub const VERSION_KEY: &str = "artifact-version";
pub const COPY_KEY: &str = "artifact-copy";

// Why: the body's key names its kind, `artifact-table` and so on.
#[must_use]
pub fn body_key(kind: ArtifactKind) -> String {
    format!("{ARTIFACT_KEY}-{}", kind.as_str())
}

// Why: the select listboxes of a form mount in `layer`, which the host
// places at its root with `rune_kit::root`.
pub fn artifact<S: 'static>(
    t: &Tokens,
    (view, draft): (&ArtifactView, &FormDraft),
    layer: &mut Vec<El>,
    host: ArtifactHost<S>,
    size: SizeClass,
) -> El {
    let locale = view.locale;
    let s = &t.layout.space;
    let scroll = col()
        .key("artifact-scroll")
        .w_full()
        .grow(1.0)
        .min_h(s.none)
        .scroll(ScrollSpec::default())
        .scroll_edge_fade(s.lg)
        .px(s.md)
        .pb(s.md)
        .child(body::body(t, view, draft, layer, host));
    let shown = view.clone();
    col()
        .key(ARTIFACT_KEY)
        .on_key(move |state: &mut S, ev: &KeyEvent, tx: &mut Tx| {
            keys::on_key(state, ev, tx, &shown, host)
        })
        .role("region")
        .label(view.title.clone())
        .description(W::Pane.text(locale))
        .w_full()
        .h_full()
        .min_h(s.none)
        .child(header(t, view, host, size))
        .child(scroll)
}

fn header<S: 'static>(
    t: &Tokens,
    view: &ArtifactView,
    host: ArtifactHost<S>,
    size: SizeClass,
) -> El {
    let locale = view.locale;
    let s = &t.layout.space;
    let kind = view.body.kind();
    let version = strings::version(locale, view.version);
    let mut facts = row()
        .key("artifact-facts")
        .w_full()
        .gap(s.sm)
        .center_y()
        .child(typography::meta(t, size, strings::kind(locale, kind)).key("artifact-kind"))
        .child(
            typography::meta(t, size, version.clone())
                .key(VERSION_KEY)
                .role("text")
                .label(version),
        )
        .child(el().grow(1.0));
    if kind == ArtifactKind::Table {
        let send = host.send;
        facts = facts.child(
            ButtonProps::new(COPY_KEY, W::CopyTable.text(locale))
                .kind(ButtonKind::Ghost)
                .size(ButtonSize::Small)
                .view(t, move |state: &mut S| {
                    send(state, ArtifactIntent::CopyTable);
                })
                .min_h(crate::look::hit(t, size)),
        );
    }
    col()
        .key("artifact-header")
        .w_full()
        .px(s.md)
        .py(s.sm)
        .gap(s.xxs)
        .child(
            typography::section_title(t, size, view.title.clone())
                .key("artifact-title")
                .level(1)
                .wrap(),
        )
        .child(facts)
}
