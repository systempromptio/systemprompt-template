//! The artifacts the agent makes, drawn inline in the conversation: a table
//! folded to its cap, opened and sorted, filtered and with no match, a chart,
//! a list, long text under its fade, a form as drafted, sending and refused,
//! a block still to be read and one that could not be, and the header's count
//! with its list. Each state is drawn at Compact, Regular and Wide.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, row};
use systemprompt_ui_sections::artifact::ArtifactState;
use systemprompt_ui_views::inline_artifact::{
    ArtifactEdits, InlineHost, Lens, Route, artifacts_count, inline_artifact,
};

use super::inline_artifacts_data::{
    CHART, FORM, LIST, PENDING, TABLE, TEXT, chart_state, collapsed, everything, filtered,
    form_draft, form_failed, form_sending, id, list_state, listed, skeleton, sorted, text_state,
    unreadable,
};
use crate::story::{Gallery, Story, page, page_with};

const fn edits(gallery: &mut Gallery) -> &mut ArtifactEdits {
    &mut gallery.artifact_edits
}

fn scene(t: &Tokens, size: SizeClass, state: &ArtifactState, key: &str) -> El {
    let host = InlineHost {
        send: Route::Direct(|_: &mut Gallery, _| {}),
        edits: Lens::Direct(edits),
    };
    let Some(art) = state.get(&id(key)) else {
        return page(t, row());
    };
    let none = ArtifactEdits::new();
    let block = inline_artifact(t, (Locale::En, size), art, (&none, state.problem), host);
    page(t, block)
}

fn header(t: &Tokens, size: SizeClass, state: &ArtifactState) -> El {
    let mut layer = Vec::new();
    let send = Route::Direct(|_: &mut Gallery, _| {});
    let chip = artifacts_count(t, Locale::En, state, size, (send, &mut layer));
    let bar = row().w_full().justify_end().children(chip);
    page_with(t, bar, layer)
}

// Why: each state is drawn at the three size classes the block lays out for,
// so one entry is three stories whose ids differ by the last word.
macro_rules! sized {
    ($state:literal, $title:literal, $subject:literal, $purpose:literal, $word:literal, $class:literal, $size:expr, $draw:expr) => {
        Story {
            id: concat!("inline-artifact/", $state, "-", $word),
            title: concat!($title, ", ", $word),
            subject: $subject,
            purpose: concat!($purpose, " Drawn at ", $class, "."),
            tabs: 0,
            view: |t, _| $draw(t, $size),
            diff: None,
            size: $size,
        }
    };
}

macro_rules! stories {
    ($(($state:literal, $title:literal, $subject:literal, $purpose:literal, $draw:expr)),* $(,)?) => {
        &[$(
            sized!($state, $title, $subject, $purpose, "compact", "Compact", SizeClass::Compact, $draw),
            sized!($state, $title, $subject, $purpose, "regular", "Regular", SizeClass::Regular, $draw),
            sized!($state, $title, $subject, $purpose, "wide", "Wide", SizeClass::Wide, $draw),
        )*]
    };
}

pub(super) const STORIES: &[Story] = stories!(
    (
        "table-collapsed",
        "Inline table, folded",
        "inline-artifact-art-revenue",
        "A table the agent made, held to its cap with a fade under it and an Expand button, the head showing its kind and version.",
        |t, size| scene(t, size, &collapsed(), TABLE)
    ),
    (
        "table-expanded-sorted",
        "Inline table, opened and sorted",
        "inline-artifact-art-revenue",
        "The table opened with no cap and sorted by revenue, largest first, the header marking the direction.",
        |t, size| scene(t, size, &sorted(), TABLE)
    ),
    (
        "table-filtered",
        "Inline table, filtered",
        "inline-artifact-art-revenue",
        "The filter field holding eu: only the four European markets stay.",
        |t, size| scene(t, size, &filtered("eu"), TABLE)
    ),
    (
        "table-no-match",
        "Inline table, no match",
        "inline-artifact-art-revenue",
        "A filter nothing matches leaves the header and says so in one line.",
        |t, size| scene(t, size, &filtered("zzz"), TABLE)
    ),
    (
        "chart",
        "Inline chart",
        "inline-artifact-art-revenue-chart",
        "Two years of quarterly revenue as grouped bars inside the block.",
        |t, size| scene(t, size, &chart_state(), CHART)
    ),
    (
        "list",
        "Inline list",
        "inline-artifact-art-checklist",
        "A checklist with done marks and details.",
        |t, size| scene(t, size, &list_state(), LIST)
    ),
    (
        "text-long",
        "Inline text, long",
        "inline-artifact-art-summary",
        "Long text cut at the cap, fading out, with Expand under it.",
        |t, size| scene(t, size, &text_state(), TEXT)
    ),
    (
        "form-draft",
        "Inline form, drafted",
        "inline-artifact-art-seats",
        "A seat request part filled in, its required fields marked and the agent's submit label.",
        |t, size| scene(t, size, &form_draft(), FORM)
    ),
    (
        "form-sending",
        "Inline form, sending",
        "inline-artifact-art-seats",
        "The submit button reads Sending while the answer is on its way to the agent.",
        |t, size| scene(t, size, &form_sending(), FORM)
    ),
    (
        "form-failed",
        "Inline form, not sent",
        "inline-artifact-art-seats",
        "A refused submission keeps the draft and says it was not sent.",
        |t, size| scene(t, size, &form_failed(), FORM)
    ),
    (
        "skeleton",
        "Inline block, reading",
        "inline-artifact-art-pending",
        "An artifact known only by its reference: the head in place, the body a skeleton.",
        |t, size| scene(t, size, &skeleton(), PENDING)
    ),
    (
        "unreadable",
        "Inline block, unreadable",
        "inline-artifact-art-pending",
        "The store could not be read: the head, the reason and Retry.",
        |t, size| scene(t, size, &unreadable(), PENDING)
    ),
    (
        "header-count",
        "Artifacts count",
        "artifacts-count",
        "The conversation header's count of the five artifacts the chat holds.",
        |t, size| header(t, size, &everything())
    ),
    (
        "header-count-list-open",
        "Artifacts count, list open",
        "artifacts-count",
        "The count pressed: a list of the chat's artifacts with each kind and version.",
        |t, size| header(t, size, &listed())
    ),
);
