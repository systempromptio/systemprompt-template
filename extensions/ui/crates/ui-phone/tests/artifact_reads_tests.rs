// Artifacts on the phone, reads with no approval: a listing that opens a
// stale, allowed, bound document asks for it once on its own with no
// approval; one the viewer has not allowed, or with no freshness, is left to
// the person's Refresh.

use serde_json::json;
use systemprompt_artifact_wire::{self as wire, KeptArtifact, Refresh};
use systemprompt_models::documents::live_pages::{LivePageManifestView, LivePagePermissions};
use systemprompt_ui_phone::PhoneState;
use systemprompt_ui_phone::bind::apply;
use systemprompt_ui_phone::live::Update;
use systemprompt_ui_phone::live::artifact::{ArtifactCall, ArtifactNews, Found};
use systemprompt_ui_phone::state::artifact::auto::due;

use crate::artifact_scene::{calls, id, in_chat, live_island};

const DOC: &str = "doc-r1";

fn bound(max_age: Option<u32>) -> KeptArtifact {
    let mut island = live_island();
    if let Some(binding) = island.binding.as_mut() {
        binding.freshness.max_age_seconds = max_age;
        binding.freshness.refresh = Refresh::OnOpen;
    }
    island.refreshed_at = None;
    island
}

fn found(island: KeptArtifact, state: &str) -> Found {
    let server = island
        .binding
        .as_ref()
        .map(|b| b.server.clone())
        .unwrap_or_default();
    let view = LivePageManifestView {
        declared: true,
        capabilities: serde_json::from_value(wire::manifest(&island)).ok(),
        contract: None,
        servers: Vec::new(),
    };
    let permissions: Option<LivePagePermissions> = serde_json::from_value(json!({
        "capabilities": null,
        "contract_version": null,
        "revision": null,
        "writer": true,
        "viewer": {"id": "user-me", "name": "Me", "email": null, "owner": true},
        "states": {format!("mcp:{server}"): state},
        "servers": [],
    }))
    .ok();
    assert!(permissions.is_some());
    Found {
        document: DOC.to_owned(),
        revision: Some("rev-1".to_owned()),
        island,
        live: (Some(view), permissions),
        unread: None,
    }
}

fn listed(state: &mut PhoneState, f: Found) -> usize {
    let conversation = id("chat-reads");
    if state.artifacts.section.conversation.as_ref() != Some(&conversation) {
        systemprompt_ui_sections::artifact::enter(state, conversation.clone());
    }
    apply(
        state,
        Update::Artifacts(Box::new(ArtifactNews::Listed {
            conversation,
            found: vec![f],
        })),
    );
    calls(state)
        .iter()
        .filter(|c| matches!(c, ArtifactCall::AutoRefresh { document, .. } if document == DOC))
        .count()
}

#[test]
fn the_live_fixture_is_bound() {
    assert!(live_island().binding.is_some());
}

#[test]
fn a_stale_allowed_bound_document_is_read_once_on_its_own() {
    let mut state = in_chat();
    assert_eq!(listed(&mut state, found(bound(Some(60)), "granted")), 1);
    assert_eq!(listed(&mut state, found(bound(Some(60)), "granted")), 1);
    assert!(
        !calls(&state)
            .iter()
            .any(|c| matches!(c, ArtifactCall::Refresh { .. } | ArtifactCall::Run { .. })),
        "nothing that could spend an approval"
    );
}

#[test]
fn no_read_on_its_own_without_consent_or_freshness() {
    let mut state = in_chat();
    assert_eq!(listed(&mut state, found(bound(Some(60)), "prompt")), 0);
    assert_eq!(listed(&mut state, found(bound(None), "granted")), 0);
}

#[test]
fn data_is_due_only_past_its_freshness() {
    let island = bound(Some(60));
    let now = 600_000;
    assert!(due(&island, Some(now - 120_000), now).is_some());
    assert!(due(&island, Some(now - 10_000), now).is_none());
    assert!(due(&island, None, now).is_some());
    assert!(due(&bound(None), None, now).is_none());
    let mut manual = bound(Some(60));
    if let Some(binding) = manual.binding.as_mut() {
        binding.freshness.refresh = Refresh::Manual;
    }
    assert!(due(&manual, None, now).is_none());
}
