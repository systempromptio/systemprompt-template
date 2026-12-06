//! The work extension binds a session to the subject in the working pane and
//! tells the agent about it in one "Working on" section.

use std::path::Path;
use std::sync::Arc;

use serde_json::json;
use systemprompt::engine::run::extension::PromptContext;
use systemprompt::harness::contract::SpExtension;
use systemprompt::harness::extension::ExtensionId;
use systemprompt::identifiers::engine::{IdClock, SessionId};
use systemprompt::identifiers::{ArtifactId, DocumentId, DocumentRevisionId, ModelId};
use systemprompt_device_members::work::model::WorkContext;
use systemprompt_device_members::work::{HEADING, WorkBindings, WorkExtension, work_text};

use crate::assembly::{assemble, member};
use crate::drive::support::{DOC, REV, context};

fn document(revision: Option<&str>) -> WorkContext {
    WorkContext::Document {
        id: serde_json::from_value::<DocumentId>(json!(DOC)).unwrap(),
        title: "Q3 plan".to_owned(),
        revision: revision
            .map(|raw| serde_json::from_value::<DocumentRevisionId>(json!(raw)).unwrap()),
    }
}

fn step<'a>(session: &'a SessionId, model: &'a ModelId) -> PromptContext<'a> {
    PromptContext {
        session_id: session,
        agent: "build",
        model_id: model,
        directory: Path::new("."),
        subagent: false,
    }
}

#[test]
fn a_document_names_itself_its_revision_and_the_review_in_the_pane() {
    let text = work_text(&document(Some(REV)));
    assert!(text.contains("\"Q3 plan\""));
    assert!(text.contains(DOC));
    assert!(text.contains(&format!("revision {REV}")));
    assert!(text.contains("drive_propose_edit"));
    assert!(text.contains("working pane"));
    assert!(text.contains("accepts or rejects"));
    let unrevised = work_text(&document(None));
    assert!(!unrevised.contains("revision 1"));
}

#[test]
fn an_artifact_changes_through_artifact_update_with_its_version() {
    let text = work_text(&WorkContext::Artifact {
        id: ArtifactId::new("art-1"),
        title: "Revenue chart".to_owned(),
    });
    assert!(text.contains("art-1"));
    assert!(text.contains("\"Revenue chart\""));
    assert!(text.contains("artifact_update"));
    assert!(text.contains("current version"));
}

#[test]
fn facts_decisions_and_notices_name_themselves() {
    let fact = work_text(&WorkContext::Fact {
        id: "fact-1".to_owned(),
        title: "Owner of billing".to_owned(),
    });
    assert!(fact.contains("fact-1") && fact.contains("brain_lookup"));
    let decision = work_text(&WorkContext::Decision {
        id: "dec-1".to_owned(),
        title: "Ship on Friday".to_owned(),
    });
    assert!(decision.contains("dec-1") && decision.contains("decision"));
    let notice = work_text(&WorkContext::Notice {
        id: "note-1".to_owned(),
        title: "Outage".to_owned(),
    });
    assert!(notice.contains("note-1") && notice.contains("notice"));
}

#[test]
fn a_section_names_itself_and_the_tools_that_read_it() {
    let drive = work_text(&WorkContext::Section {
        key: "drive".to_owned(),
        title: "Drive".to_owned(),
    });
    assert!(drive.contains("\"Drive\" section") && drive.contains("drive_search"));
    assert!(drive.contains("as a whole"));
    let brain = work_text(&WorkContext::Section {
        key: "brain".to_owned(),
        title: "Brain".to_owned(),
    });
    assert!(brain.contains("brain_lookup"));
    let other = work_text(&WorkContext::Section {
        key: "crm".to_owned(),
        title: "CRM".to_owned(),
    });
    assert!(other.contains("key crm") && other.ends_with("this section."));
}

#[test]
fn the_section_follows_the_session_binding() {
    let dir = tempfile::tempdir().unwrap();
    let ctx = context(dir.path(), None);
    let extension = Arc::new(WorkExtension::default());
    assert_eq!(
        extension.metadata().id,
        ExtensionId::try_new("work").unwrap()
    );
    assert!(extension.metadata().required);
    let assembled = assemble(&ctx, [member(&extension)]);
    let shared = assembled.provided::<WorkBindings>();
    let engine = assembled.engine(&WorkExtension::ID);
    assert_eq!(engine.tools().len(), 0);
    let session = SessionId::mint(&IdClock::new());
    let other = SessionId::mint(&IdClock::new());
    let model = ModelId::new("model");
    assert_eq!(engine.prompt_sections(&step(&session, &model)).len(), 0);
    systemprompt_device_members::work::bind_work(&shared, &session, Some(document(Some(REV))));
    let sections = engine.prompt_sections(&step(&session, &model));
    assert_eq!(sections.len(), 1);
    assert_eq!(sections[0].heading, HEADING);
    assert_eq!(HEADING, "Working on");
    assert!(sections[0].text.contains(DOC));
    assert_eq!(engine.prompt_sections(&step(&other, &model)).len(), 0);
    extension.bindings().bind(&session, None);
    assert_eq!(engine.prompt_sections(&step(&session, &model)).len(), 0);
}

#[test]
fn the_member_adds_the_engines_session_tools_beside_its_own_section() {
    let dir = tempfile::tempdir().unwrap();
    let ctx = context(dir.path(), None);
    let extension = Arc::new(WorkExtension::default());
    let assembled = assemble(&ctx, [member(&extension)]);
    let mut ids: Vec<String> = assembled
        .engines()
        .iter()
        .map(|engine| engine.metadata().id.as_str().to_owned())
        .collect();
    ids.sort();
    assert_eq!(ids, ["artifacts", "question", "todo", "work"]);
}
