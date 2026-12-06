//! Kept and live artifacts drawn inline: a kept copy with Pin and Open in
//! Drive, a bound one fresh, stale and failed under its freshness badge, the
//! one confirm line naming the connector and tools an agent proposed, the
//! connector's consent, and an action asked with its buttons held. Each state
//! is drawn at Compact, Regular and Wide.

use systemprompt_artifact_wire::ListItem;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, row};
use systemprompt_ui_sections::artifact::{
    ActionKind, ArtifactBody, ArtifactLook, ArtifactState, Consent, Declared, Freshness, KeepPhase,
    KeptRef, Live, LiveAction, LiveRefusal, LiveSource, Stamp,
};
use systemprompt_ui_sections::row::RowRef;
use systemprompt_ui_views::inline_artifact::{
    ArtifactEdits, InlineHost, Lens, Route, inline_artifact,
};

use crate::story::{Gallery, Story, page};

const ID: &str = "art-pipeline";
const SERVER: &str = "systemprompt";

const fn edits(gallery: &mut Gallery) -> &mut ArtifactEdits {
    &mut gallery.artifact_edits
}

fn pipeline() -> ArtifactBody {
    let item = |title: &str, detail: &str| ListItem {
        title: title.to_owned(),
        detail: Some(detail.to_owned()),
        done: None,
    };
    ArtifactBody::List {
        items: vec![
            item("Halden Logistics", "Renewal, 640k, notice by 14 January"),
            item("Castellan Freight", "Renewal, 410k, notice by 2 February"),
            item("Norrland Packaging", "Renewal, 520k, in legal review"),
        ],
    }
}

fn source(declared: Declared) -> LiveSource {
    LiveSource {
        server: SERVER.to_owned(),
        server_name: "systemprompt.io".to_owned(),
        tools: vec!["crm_search_deals".to_owned()],
        declared,
    }
}

fn stamp() -> Stamp {
    Stamp {
        at_ms: 0,
        shown: "09:40".to_owned(),
    }
}

fn action() -> LiveAction {
    LiveAction {
        id: "follow-up".to_owned(),
        label: "Add follow-up task".to_owned(),
        kind: ActionKind::Tool {
            server: SERVER.to_owned(),
            server_name: "systemprompt.io".to_owned(),
            tool: "crm_create_task".to_owned(),
            summary: vec![("Deal".to_owned(), "Halden Logistics".to_owned())],
            input: r#"{"Deal":"Halden Logistics"}"#.to_owned(),
        },
    }
}

fn kept(f: impl FnOnce(&mut Live)) -> ArtifactState {
    let mut state = ArtifactState::default();
    let id = RowRef(ID.to_owned());
    state.hold(id.clone(), "Renewal pipeline".to_owned(), 1, pipeline());
    if let Some(art) = state.items.get_mut(&id) {
        let look: &mut ArtifactLook = &mut art.look;
        look.expanded = true;
        look.kept.phase = KeepPhase::Kept(KeptRef {
            document: "doc-renewals".to_owned(),
            revision: Some("rev-1".to_owned()),
            folder: None,
        });
        f(&mut look.kept.live);
    }
    state
}

fn bound(fresh: Freshness, f: impl FnOnce(&mut Live)) -> ArtifactState {
    kept(|live| {
        live.source = Some(source(Declared::Confirmed));
        live.consent = Consent::Granted;
        live.fresh = fresh;
        live.stamp = Some(stamp());
        f(live);
    })
}

fn scene(t: &Tokens, size: SizeClass, state: &ArtifactState) -> El {
    let host = InlineHost {
        send: Route::Direct(|_: &mut Gallery, _| {}),
        edits: Lens::Direct(edits),
    };
    let Some(art) = state.get(&RowRef(ID.to_owned())) else {
        return page(t, row());
    };
    let none = ArtifactEdits::new();
    page(
        t,
        inline_artifact(t, (Locale::En, size), art, (&none, None), host),
    )
}

macro_rules! sized {
    ($state:literal, $title:literal, $purpose:literal, $word:literal, $class:literal, $size:expr, $draw:expr) => {
        Story {
            id: concat!("inline-artifact-live/", $state, "-", $word),
            title: concat!($title, ", ", $word),
            subject: "inline-artifact-art-pipeline",
            purpose: concat!($purpose, " Drawn at ", $class, "."),
            tabs: 0,
            view: |t, _| $draw(t, $size),
            diff: None,
            size: $size,
        }
    };
}

macro_rules! stories {
    ($(($state:literal, $title:literal, $purpose:literal, $draw:expr)),* $(,)?) => {
        &[$(
            sized!($state, $title, $purpose, "compact", "Compact", SizeClass::Compact, $draw),
            sized!($state, $title, $purpose, "regular", "Regular", SizeClass::Regular, $draw),
            sized!($state, $title, $purpose, "wide", "Wide", SizeClass::Wide, $draw),
        )*]
    };
}

pub(super) const STORIES: &[Story] = stories!(
    (
        "kept",
        "Kept artifact",
        "Kept as a Drive document: the head reads Kept, with Pin and Open in Drive.",
        |t, size| scene(t, size, &kept(|_| {}))
    ),
    (
        "fresh",
        "Live artifact, fresh",
        "Bound to a connector tool and refreshed: the badge reads fresh with its time and Refresh.",
        |t, size| scene(t, size, &bound(Freshness::Fresh, |_| {}))
    ),
    (
        "stale",
        "Live artifact, stale",
        "Past its age: the badge reads stale and Refresh asks for a new read.",
        |t, size| scene(t, size, &bound(Freshness::Stale, |_| {}))
    ),
    (
        "failed",
        "Live artifact, refresh failed",
        "The connector is not connected: the badge reads failed and the line says what to do next.",
        |t, size| scene(
            t,
            size,
            &bound(Freshness::Failed, |l| l.refused =
                Some(LiveRefusal::NotConnected))
        )
    ),
    (
        "declare",
        "Live artifact, proposed binding",
        "An agent proposed the binding: one line names the connector and tool, with Allow and Not now.",
        |t, size| scene(
            t,
            size,
            &kept(|l| l.source = Some(source(Declared::Proposed)))
        )
    ),
    (
        "connector",
        "Live artifact, connector consent",
        "Declared, the connector asks once: Allow or Deny for this artifact.",
        |t, size| scene(
            t,
            size,
            &kept(|l| {
                l.source = Some(source(Declared::Confirmed));
                l.consent = Consent::Asking;
            })
        )
    ),
    (
        "action-asked",
        "Live artifact, action asked",
        "An action pressed: its approval waits in the dock outside the block and the buttons hold.",
        |t, size| scene(
            t,
            size,
            &bound(Freshness::Fresh, |l| {
                l.actions = vec![action()];
                l.asking = Some("follow-up".to_owned());
            })
        )
    ),
);
