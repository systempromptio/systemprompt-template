//! An artifact on its own page at Compact.
//!
//! The block the transcript draws, expanded, when the phone holds its body;
//! the reference (title, kind, version) and why its content is on the
//! computer when it does not.

use std::rc::Rc;

use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::scroll::ScrollArea;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col};
use systemprompt_ui_components::typography::{TextRole, role};
use systemprompt_ui_sections::artifact::ArtifactState;
use systemprompt_ui_sections::row::RowRef;
use systemprompt_ui_views::conversation::ArtifactDraw;
use systemprompt_ui_views::inline_artifact::{
    ArtifactEdits, InlineHost, Lens, Route, artifacts_count, inline_artifact,
};

use super::Ctx;
use crate::route::Screen;
use crate::state::PhoneState;
use crate::state::artifact::{ArtifactPhoneSay as W, ArtifactRefLine};

pub const ARTIFACT_PAGE_KEY: &str = "artifact-page";
pub const ARTIFACT_REF_KEY: &str = "artifact-reference";

pub(super) const HOST: InlineHost<PhoneState> = InlineHost {
    send: Route::Direct(PhoneState::artifact_intent),
    edits: Lens::Direct(PhoneState::artifact_edits),
};

fn block(
    t: &Tokens,
    (locale, size): (Locale, SizeClass),
    (state, edits): (&ArtifactState, &ArtifactEdits),
    id: &RowRef,
) -> Option<El> {
    let held = state.get(id)?;
    held.body.as_ref()?;
    Some(inline_artifact(
        t,
        (locale, size),
        held,
        (edits, state.problem),
        HOST,
    ))
}

// Why: the bar's title on the two pages whose title their own state names:
// an artifact's page (the section's title, else the reference's) and the
// remote page.
pub(super) fn page_title(s: &PhoneState, screen: &Screen) -> String {
    match screen {
        Screen::Artifact(id) => s.artifact_title(id),
        _ => super::remote::remote_title(&s.remote),
    }
}

// Why: the transcript's inline drawing; it owns copies of what it draws,
// since the look outlives no borrow of the state.
pub(super) fn inline_draw(s: &PhoneState) -> ArtifactDraw {
    let state = s.artifacts.section.clone();
    let edits = s.artifacts.edits.clone();
    let refs = s.artifacts.refs.clone();
    let locale = s.locale;
    ArtifactDraw(Rc::new(move |t, size, card| {
        block(t, (locale, size), (&state, &edits), &card.id).or_else(|| {
            let line = refs.iter().find(|line| line.id == card.id)?;
            Some(reference_card(t, locale, line))
        })
    }))
}

// Why: the chat's count of artifacts, which opens their list.
pub(super) fn count(c: &Ctx<'_>, s: &PhoneState) -> Option<El> {
    artifacts_count(
        c.t,
        s.locale,
        &s.artifacts.section,
        SizeClass::Compact,
        (HOST.send, &mut c.overlay.layer()),
    )
}

#[must_use]
pub fn reference_card(t: &Tokens, locale: Locale, line: &ArtifactRefLine) -> El {
    let size = SizeClass::Compact;
    let version = W::Version.say(locale, &[("n", &line.version.to_string())]);
    col()
        .key(format!("{ARTIFACT_REF_KEY}-{}", line.id.0))
        .role("group")
        .label(line.title.clone())
        .w_full()
        .gap(t.layout.space.xs)
        .child(role(t, size, TextRole::Body, line.title.clone()).color(t.phone.text_strong))
        .child(role(t, size, TextRole::Caption, line.kind.clone()).color(t.phone.text_secondary))
        .child(role(t, size, TextRole::Caption, version).color(t.phone.text_secondary))
        .child(
            Callout::new(
                format!("{ARTIFACT_REF_KEY}-why-{}", line.id.0),
                CalloutTone::Info,
                line.title.clone(),
                W::OnComputer.text(locale).to_owned(),
            )
            .size_class(size)
            .build(t),
        )
}

#[must_use]
pub fn artifact_page(c: &Ctx<'_>, s: &PhoneState, id: &str) -> El {
    let t = c.t;
    let sp = &t.layout.space;
    let key = RowRef(id.to_owned());
    let held = (&s.artifacts.section, &s.artifacts.edits);
    let shown = block(t, (s.locale, SizeClass::Compact), held, &key).unwrap_or_else(|| {
        let line = s.artifacts.refs.iter().find(|line| line.id == key);
        line.map_or_else(
            || {
                Callout::new(
                    format!("{ARTIFACT_REF_KEY}-why-{id}"),
                    CalloutTone::Info,
                    String::new(),
                    W::OnComputer.text(s.locale).to_owned(),
                )
                .size_class(SizeClass::Compact)
                .build(t)
            },
            |line| reference_card(t, s.locale, line),
        )
    });
    let body = col()
        .key("artifact-page-body")
        .w_full()
        .px(sp.md)
        .py(sp.sm)
        .child(shown);
    col()
        .key(ARTIFACT_PAGE_KEY)
        .w_full()
        .h_full()
        .fill(t.phone.canvas)
        .child(ScrollArea::new("artifact-page-scroll").child(body).build(t))
}
