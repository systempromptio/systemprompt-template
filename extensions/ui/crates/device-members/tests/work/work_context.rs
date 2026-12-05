use serde_json::json;
use systemprompt::identifiers::{ArtifactId, DocumentId, DocumentProposalId, DocumentRevisionId};
use systemprompt_device_members::work::model::{DocumentEditReceipt, WorkContext};

const DOC: &str = "6f1c2b8e-1d2a-4c3b-9e8f-0a1b2c3d4e5f";
const REV: &str = "11111111-2222-4333-8444-555555555555";
const PROPOSAL: &str = "22222222-3333-4444-8555-666666666666";

fn document_id() -> DocumentId {
    serde_json::from_value(json!(DOC)).unwrap()
}

fn revision_id() -> DocumentRevisionId {
    serde_json::from_value(json!(REV)).unwrap()
}

#[test]
fn every_kind_is_tagged_by_kind() {
    let cases = [
        (
            WorkContext::Document {
                id: document_id(),
                title: "Plan".into(),
                revision: Some(revision_id()),
            },
            json!({ "kind": "document", "id": DOC, "title": "Plan", "revision": REV }),
        ),
        (
            WorkContext::Artifact {
                id: ArtifactId::new("art-1"),
                title: "Chart".into(),
            },
            json!({ "kind": "artifact", "id": "art-1", "title": "Chart" }),
        ),
        (
            WorkContext::Fact {
                id: "fact-1".into(),
                title: "Owner".into(),
            },
            json!({ "kind": "fact", "id": "fact-1", "title": "Owner" }),
        ),
        (
            WorkContext::Decision {
                id: "dec-1".into(),
                title: "Go".into(),
            },
            json!({ "kind": "decision", "id": "dec-1", "title": "Go" }),
        ),
        (
            WorkContext::Notice {
                id: "note-1".into(),
                title: "Outage".into(),
            },
            json!({ "kind": "notice", "id": "note-1", "title": "Outage" }),
        ),
        (
            WorkContext::Section {
                key: "drive".into(),
                title: "Drive".into(),
            },
            json!({ "kind": "section", "key": "drive", "title": "Drive" }),
        ),
    ];
    for (work, wire) in cases {
        assert_eq!(serde_json::to_value(&work).unwrap(), wire);
        assert_eq!(serde_json::from_value::<WorkContext>(wire).unwrap(), work);
    }
}

#[test]
fn a_document_without_a_revision_omits_it() {
    let work = WorkContext::Document {
        id: document_id(),
        title: "Plan".into(),
        revision: None,
    };
    let wire = serde_json::to_value(&work).unwrap();
    assert!(wire.get("revision").is_none());
    assert_eq!(work.title(), "Plan");
    assert_eq!(work.document(), Some((&document_id(), None)));
    let fact = WorkContext::Fact {
        id: "fact-1".into(),
        title: "Owner".into(),
    };
    assert!(fact.document().is_none());
    let section = WorkContext::Section {
        key: "brain".into(),
        title: "Brain".into(),
    };
    assert_eq!(section.title(), "Brain");
    assert!(section.document().is_none());
}

#[test]
fn an_edit_receipt_names_the_document_and_the_proposal() {
    let proposal: DocumentProposalId = serde_json::from_value(json!(PROPOSAL)).unwrap();
    let receipt = DocumentEditReceipt::Proposed {
        document_id: document_id(),
        proposal_id: proposal.clone(),
        revision_id: revision_id(),
    };
    assert_eq!(
        serde_json::to_value(&receipt).unwrap(),
        json!({ "outcome": "proposed", "document_id": DOC, "proposal_id": PROPOSAL, "revision_id": REV })
    );
    assert_eq!(receipt.proposal_id(), Some(&proposal));
    let landed = DocumentEditReceipt::Landed {
        document_id: document_id(),
        revision_id: revision_id(),
    };
    assert_eq!(landed.document_id(), &document_id());
    assert!(landed.proposal_id().is_none());
}
