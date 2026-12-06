//! One inline artifact block: a raised fill with no edge holding the head
//! and the body, since the window is the surface (N5).
//! Collapsed, the body sits under a height cap read from the theme with a
//! fade at its foot and Expand under it; expanded it takes its full height.
//! A block known only by its transcript reference draws a skeleton, and a
//! failed read draws its notice with Retry.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use systemprompt_models::session::ArtifactKind;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::skeleton::Skeleton;
use systemprompt_ui_components::surface::{self, Elevation, Notch};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;
use systemprompt_ui_sections::artifact::{
    Artifact, ArtifactIntent, ArtifactLook, ArtifactProblem, ArtifactSay, BodyKind, Load,
};
use systemprompt_ui_sections::row::RowRef;

use super::host::{ArtifactEdits, InlineHost, Lens, Route};
use super::keys::{block_key, part_key, version_base};
use super::strings::InlineWords as W;
use super::{body, edit_problem, head, versions};
use crate::transcript::{Dispatch, TranscriptState};

// Why: the collapsed cap in steps of the theme's largest space, taller as
// the window gives the reading column more room.
const COMPACT_CAP: f32 = 6.0;
const REGULAR_CAP: f32 = 8.0;
const WIDE_CAP: f32 = 10.0;
const SKELETON_LINES: usize = 3;

#[must_use]
pub fn cap(t: &Tokens, size: SizeClass) -> f32 {
    let steps = match size {
        SizeClass::Compact => COMPACT_CAP,
        SizeClass::Regular => REGULAR_CAP,
        SizeClass::Wide => WIDE_CAP,
    };
    t.layout.space.xxl * steps
}

// Why: the slot of an artifact's edited text in the host's edits, by its
// id and the part (`filter`, `field-<key>`).
#[must_use]
pub(super) fn look_key(id: &RowRef, part: &str) -> String {
    format!("{}-{part}", id.0)
}

// Why: a caret moved or a letter typed in a filter or a field changes no
// row's content, so the list's version folds the edits in as well.
#[must_use]
pub(crate) fn edits_version(edits: &ArtifactEdits) -> u64 {
    let mut hasher = DefaultHasher::new();
    for (key, edit) in edits {
        (key, &edit.text, edit.anchor, edit.focus, edit.focused).hash(&mut hasher);
    }
    hasher.finish()
}

pub fn inline_artifact<S: 'static>(
    t: &Tokens,
    (locale, size): (Locale, SizeClass),
    art: &Artifact,
    (edits, problem): (&ArtifactEdits, Option<ArtifactProblem>),
    host: InlineHost<S>,
) -> El {
    draw(t, (locale, size), (art, true, edits), problem, host)
}

// Why: a transcript row names an artifact by reference; the section holds
// its body. A part for an earlier version than the one held draws its head
// only, under keys of its own.
pub(crate) fn row_block<S: 'static>(
    t: &Tokens,
    state: &TranscriptState,
    (id, title, kind, version): (&str, &str, ArtifactKind, u32),
    size: SizeClass,
    (send, write): (Dispatch<S>, fn(&mut S) -> &mut TranscriptState),
) -> El {
    let host = InlineHost {
        send: Route::Transcript(send),
        edits: Lens::Transcript(write),
    };
    let key = RowRef(id.to_owned());
    let held = state.artifacts.get(&key);
    let latest = held.is_none_or(|a| version >= a.version);
    let problem = match state.artifacts.load {
        Load::Failed(p) => Some(p),
        _ => None,
    };
    let at = (state.locale, size);
    match held {
        Some(art) if latest => draw(t, at, (art, true, &state.artifact_edits), problem, host),
        _ => {
            let reference = Artifact {
                id: key,
                title: title.to_owned(),
                kind: body_kind(kind),
                version,
                body: None,
                look: ArtifactLook::default(),
            };
            draw(
                t,
                at,
                (&reference, latest, &state.artifact_edits),
                problem,
                host,
            )
        },
    }
}

const fn body_kind(kind: ArtifactKind) -> BodyKind {
    match kind {
        ArtifactKind::Text => BodyKind::Text,
        ArtifactKind::Table => BodyKind::Table,
        ArtifactKind::List => BodyKind::List,
        ArtifactKind::Chart => BodyKind::Chart,
        ArtifactKind::Form => BodyKind::Form,
    }
}

fn draw<S: 'static>(
    t: &Tokens,
    (locale, size): (Locale, SizeClass),
    (art, latest, edits): (&Artifact, bool, &ArtifactEdits),
    problem: Option<ArtifactProblem>,
    host: InlineHost<S>,
) -> El {
    let s = &t.layout.space;
    let id = art.id.0.as_str();
    let (key, base) = if latest {
        (block_key(id), id.to_owned())
    } else {
        let base = version_base(id, art.version);
        (block_key(&base), base)
    };
    let mut inner = col()
        .key(part_key(&base, "inner"))
        .role("region")
        .label(art.title.clone())
        .description(W::Region.text(locale))
        .w_full()
        .gap(s.sm)
        .child(head::head(t, (locale, size), (art, &base, latest), host));
    if latest && art.look.versions_open {
        inner = inner.child(versions::versions(t, (locale, size), (art, &base), host));
    }
    if latest && let Some(said) = edit_problem::notice(t, (locale, size), (art, &base), host) {
        inner = inner.child(said);
    }
    if latest {
        inner = inner.child(content(
            t,
            (locale, size),
            (art, &base, edits),
            problem,
            host,
        ));
    }
    col()
        .key(key)
        .w_full()
        .padding(s.md)
        .fill(surface::fill(t, Elevation::Raised))
        .corners(surface::corners(t, Notch::Medium))
        .continuous_corners()
        .child(inner)
}

fn content<S: 'static>(
    t: &Tokens,
    (locale, size): (Locale, SizeClass),
    (art, base, edits): (&Artifact, &str, &ArtifactEdits),
    problem: Option<ArtifactProblem>,
    host: InlineHost<S>,
) -> El {
    let Some(body) = &art.body else {
        return problem.map_or_else(
            || {
                Skeleton::new(
                    part_key(base, "skeleton"),
                    ArtifactSay::Loading.text(locale),
                )
                .lines(SKELETON_LINES)
                .build(t)
            },
            |p| notice(t, (locale, size), base, p, host),
        );
    };
    let drawn = body::body(t, (locale, size), (art, base, edits), body, host);
    if art.look.expanded || art.look.edit.open.is_some() {
        return drawn;
    }
    let s = &t.layout.space;
    let window = col()
        .key(part_key(base, "fade"))
        .w_full()
        .max_h(cap(t, size))
        .clip_fade(s.none, s.none, s.none, s.lg)
        .child(drawn);
    let id = art.id.clone();
    let expand = ButtonProps::new(part_key(base, "expand"), ArtifactSay::Expand.text(locale))
        .kind(ButtonKind::Ghost)
        .size(ButtonSize::Small)
        .view(t, move |state: &mut S| {
            host.go(state, ArtifactIntent::Toggle(id.clone()));
        })
        .min_h(crate::look::hit(t, size))
        .min_w(crate::look::hit(t, size));
    col()
        .key(part_key(base, "window"))
        .w_full()
        .gap(s.xxs)
        .child(window)
        .child(row().w_full().child(expand))
}

fn notice<S: 'static>(
    t: &Tokens,
    (locale, size): (Locale, SizeClass),
    base: &str,
    problem: ArtifactProblem,
    host: InlineHost<S>,
) -> El {
    let s = &t.layout.space;
    let said = problem.say().text(locale);
    let retry = ButtonProps::new(part_key(base, "retry"), ArtifactSay::Retry.text(locale))
        .kind(ButtonKind::Secondary)
        .size(ButtonSize::Small)
        .view(t, move |state: &mut S| {
            host.go(state, ArtifactIntent::Retry);
        })
        .min_h(crate::look::hit(t, size))
        .min_w(crate::look::hit(t, size));
    row()
        .key(part_key(base, "problem"))
        .role("alert")
        .label(said)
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
        .child(retry)
}
