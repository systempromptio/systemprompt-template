//! Kept artifacts' jobs over a fake seam: Keep makes the folder path with
//! clean names and imports once, a later Keep rewrites over its revision and
//! retries once when stale, the listing drops documents that hold no island,
//! Refresh that core will not serve as a read approves and calls in one step
//! without writing the document, and
//! every refusal and the manifest comparison are worded as the section reads
//! them.

use std::sync::Mutex;

use serde_json::{Value, json};
use systemprompt_artifact_wire::{
    self as wire, Binding, ColumnPick, KeptArtifact, Path, Projection, encode_html,
};
use systemprompt_models::documents::live_pages::{
    Capabilities, LivePageCode, LivePageManifestView, LivePagePermissions,
};
use systemprompt_ui_sections::artifact::{Declared, LiveRefusal};
use systemprompt_ui_sections::row::RowRef;
use tokio::runtime::Builder;

use super::super::artifact::kept::broker::{PutFault, Refusal, checked};
use super::super::artifact::kept::keep::{KeepJob, keep};
use super::super::artifact::kept::listing::{ListJob, list};
use super::super::artifact::kept::live::{LiveJob, LiveOutcome, LiveStep, run};
use super::super::artifact::kept::place::{KeepPlace, clean};
use super::super::artifact::kept::record::KeptRecord;
use super::super::artifact::kept::seam::{Fut, KeptSeam, On};
use super::super::artifact::kept::{refusal, source};

#[derive(Default)]
pub(super) struct Fake {
    pub(super) log: Mutex<Vec<String>>,
    pub(super) stale_first: bool,
    pub(super) stale_head: Option<String>,
    pub(super) no_context: bool,
    pub(super) pages: Vec<(String, String)>,
    pub(super) context_docs: Vec<String>,
    pub(super) call_refusal: Option<Refusal>,
}

impl Fake {
    fn note(&self, line: String) {
        self.log
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(line);
    }

    pub(super) fn lines(&self) -> Vec<String> {
        self.log
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    pub(super) fn count(&self, prefix: &str) -> usize {
        self.lines()
            .iter()
            .filter(|l| l.starts_with(prefix))
            .count()
    }
}

fn view(declared: bool, capabilities: Option<Capabilities>) -> LivePageManifestView {
    LivePageManifestView {
        declared,
        capabilities,
        contract: None,
        servers: Vec::new(),
    }
}

impl KeptSeam for Fake {
    fn folders(&self, _: Option<String>) -> Fut<'_, Result<Vec<(String, String)>, Refusal>> {
        Box::pin(async { Ok(Vec::new()) })
    }
    fn create_folder(&self, name: String, _: Option<String>) -> Fut<'_, Result<String, Refusal>> {
        self.note(format!("folder {name}"));
        Box::pin(async move { Ok(format!("f-{name}")) })
    }
    fn create_context(&self, _: String) -> Fut<'_, Result<String, Refusal>> {
        self.note("context".to_owned());
        let refused = self.no_context;
        Box::pin(async move {
            if refused {
                Err(Refusal::Failed)
            } else {
                Ok("ctx".to_owned())
            }
        })
    }
    fn import_html(
        &self,
        name: String,
        _: String,
        folder: String,
        context: Option<String>,
    ) -> Fut<'_, Result<(String, String), Refusal>> {
        self.note(format!(
            "import {name} {folder} {}",
            context.unwrap_or_default()
        ));
        Box::pin(async { Ok(("doc-1".to_owned(), "rev-1".to_owned())) })
    }
    fn list_context(&self, _: String) -> Fut<'_, Result<Vec<String>, Refusal>> {
        let docs = self.context_docs.clone();
        Box::pin(async move { Ok(docs) })
    }
    fn read_html(&self, document: String) -> Fut<'_, Result<(String, Option<String>), Refusal>> {
        self.note(format!("read {document}"));
        let html = self
            .pages
            .iter()
            .find(|(d, _)| *d == document)
            .map(|(_, h)| h.clone());
        Box::pin(async move {
            html.map(|h| (h, Some("head".to_owned())))
                .ok_or(Refusal::Failed)
        })
    }
    fn put_content(
        &self,
        document: String,
        base: String,
        _: String,
        _: Option<String>,
    ) -> Fut<'_, Result<String, PutFault>> {
        let stale = self.stale_first && self.count("put") == 0;
        let head = self.stale_head.clone();
        self.note(format!("put {document} {base}"));
        Box::pin(async move {
            if stale {
                Err(PutFault::Stale(head))
            } else {
                Ok("rev-2".to_owned())
            }
        })
    }
    fn manifest(&self, _: On) -> Fut<'_, Result<LivePageManifestView, Refusal>> {
        Box::pin(async { Ok(view(false, None)) })
    }
    fn declare(&self, on: On, c: Capabilities) -> Fut<'_, Result<LivePageManifestView, Refusal>> {
        self.note(format!("declare {}", on.context.unwrap_or_default()));
        Box::pin(async move { Ok(view(true, Some(c))) })
    }
    fn permissions(&self, _: On) -> Fut<'_, Result<LivePagePermissions, Refusal>> {
        Box::pin(async { Err(Refusal::Failed) })
    }
    fn decide(&self, _: On, _: String, _: bool) -> Fut<'_, Result<LivePagePermissions, Refusal>> {
        Box::pin(async { Err(Refusal::Failed) })
    }
    fn call(
        &self,
        on: On,
        server: String,
        tool: String,
        _: Value,
    ) -> Fut<'_, Result<Value, Refusal>> {
        self.note(format!(
            "call {server} {tool} {}",
            on.context.unwrap_or_default()
        ));
        let refused = self.call_refusal;
        Box::pin(async move {
            refused.map_or_else(
                || Ok(json!({"structuredContent": {"rows": [{"name": "Acme"}]}})),
                Err,
            )
        })
    }
    fn approve_and_call(
        &self,
        on: On,
        server: String,
        tool: String,
        _: Value,
    ) -> Fut<'_, Result<Value, Refusal>> {
        self.note(format!(
            "approve+call {server} {tool} {}",
            on.context.unwrap_or_default()
        ));
        Box::pin(async { Ok(json!({"structuredContent": {"rows": [{"name": "Acme"}]}})) })
    }
}

pub(super) fn block_on<T>(f: impl Future<Output = T>) -> T {
    Builder::new_current_thread()
        .build()
        .unwrap_or_else(|e| panic!("{e}"))
        .block_on(f)
}

fn path(raw: &str) -> Path {
    Path::parse(raw).unwrap_or_else(|e| panic!("{e}"))
}

pub(super) fn binding() -> Binding {
    Binding {
        server: "systemprompt".to_owned(),
        tool: "crm_search_deals".to_owned(),
        input: json!({}),
        projection: Projection::Table {
            rows: path("rows"),
            columns: vec![ColumnPick {
                key: "name".to_owned(),
                label: "Name".to_owned(),
                path: path("name"),
                numeric: false,
            }],
        },
        freshness: wire::Freshness::default(),
    }
}

pub(super) fn job(existing: Option<KeptRecord>) -> KeepJob {
    KeepJob {
        row: RowRef("art-1".to_owned()),
        session: "s-1".to_owned(),
        title: "Deals".to_owned(),
        version: 2,
        body: wire::Body::Text {
            markdown: "hi".to_owned(),
        },
        place: KeepPlace {
            project: "acme/web".to_owned(),
            conversation: " Q1 \\ plan ".to_owned(),
            context: None,
        },
        existing,
        island: None,
        artifact: Some("art-1".to_owned()),
        write_version: None,
    }
}

pub(super) fn record() -> KeptRecord {
    KeptRecord {
        document: "doc-1".to_owned(),
        artifact: Some("art-1".to_owned()),
        title: "Deals".to_owned(),
        pinned: false,
        revision: Some("rev-1".to_owned()),
    }
}

#[test]
fn names_are_trimmed_and_slashes_become_dashes() {
    assert_eq!(clean(" a/b\\c "), "a-b-c");
    assert_eq!(clean(&"x".repeat(200)).len(), 80);
}

#[test]
fn a_first_keep_makes_the_folder_path_and_imports_once() {
    let fake = Fake::default();
    let landed = block_on(keep(&fake, job(None))).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(landed.document, "doc-1");
    assert_eq!(landed.context.as_deref(), Some("ctx"));
    let lines = fake.lines();
    assert_eq!(
        lines[1..4],
        ["folder Artifacts", "folder acme-web", "folder Q1 - plan"]
    );
    assert_eq!(lines[0], "context");
    assert_eq!(lines[4], "import Deals.html f-Q1 - plan ctx");
    assert_eq!(fake.count("declare"), 0);
}

#[test]
fn a_later_keep_rewrites_over_its_revision() {
    let fake = Fake::default();
    let landed = block_on(keep(&fake, job(Some(record())))).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(landed.revision, "rev-2");
    assert_eq!(fake.lines(), ["context", "put doc-1 rev-1"]);
}

#[test]
fn a_stale_rewrite_reads_the_head_and_tries_once_more() {
    let page = encode_html(&KeptArtifact::new(
        "Deals",
        wire::Body::Text {
            markdown: String::new(),
        },
    ))
    .unwrap_or_default();
    let fake = Fake {
        stale_first: true,
        pages: vec![("doc-1".to_owned(), page)],
        ..Fake::default()
    };
    block_on(keep(&fake, job(Some(record())))).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(
        fake.lines(),
        ["context", "put doc-1 rev-1", "read doc-1", "put doc-1 head"]
    );
}

#[test]
fn a_person_keep_of_a_bound_artifact_declares_in_the_same_step() {
    let fake = Fake::default();
    let mut island = KeptArtifact::new(
        "Deals",
        wire::Body::Text {
            markdown: String::new(),
        },
    );
    island.binding = Some(binding());
    let body = wire::Body::Table {
        columns: vec![wire::Column {
            key: "name".to_owned(),
            label: "Name".to_owned(),
            numeric: false,
        }],
        rows: Vec::new(),
    };
    let job = KeepJob {
        island: Some(island),
        body,
        ..job(None)
    };
    let landed = block_on(keep(&fake, job)).unwrap_or_else(|e| panic!("{e:?}"));
    assert!(landed.declared);
}

#[test]
fn the_listing_merges_sources_and_drops_documents_without_an_island() {
    let page = encode_html(&KeptArtifact::new(
        "Deals",
        wire::Body::Text {
            markdown: String::new(),
        },
    ))
    .unwrap_or_default();
    let fake = Fake {
        pages: vec![
            ("a".to_owned(), page.clone()),
            ("b".to_owned(), "<p>no island</p>".to_owned()),
            ("c".to_owned(), page),
        ],
        context_docs: vec!["c".to_owned(), "a".to_owned()],
        ..Fake::default()
    };
    let job = ListJob {
        session: "s-1".to_owned(),
        documents: vec!["a".to_owned(), "b".to_owned()],
        context: Some("ctx".to_owned()),
    };
    let found = block_on(list(&fake, job));
    let ids: Vec<&str> = found.iter().map(|f| f.document.as_str()).collect();
    assert_eq!(ids, ["a", "c"]);
    assert_eq!(fake.count("read a"), 1);
}

#[test]
fn refresh_core_will_not_serve_as_a_read_approves_and_calls_in_one_step_and_never_writes() {
    let fake = Fake {
        call_refusal: Some(Refusal::Code(LivePageCode::ApprovalRequired)),
        ..Fake::default()
    };
    let job = LiveJob {
        row: RowRef("art-1".to_owned()),
        document: "doc-1".to_owned(),
        context: Some("ctx-1".to_owned()),
        context_name: "kept".to_owned(),
        step: LiveStep::Refresh(binding()),
    };
    let outcome = block_on(run(&fake, &job));
    assert!(matches!(outcome, LiveOutcome::Refreshed { ref missing, .. } if missing.is_empty()));
    assert_eq!(
        fake.lines(),
        [
            "call systemprompt crm_search_deals ctx-1",
            "approve+call systemprompt crm_search_deals ctx-1"
        ]
    );
}

#[test]
fn a_tool_error_result_is_refused_as_a_tool_error() {
    assert_eq!(checked(json!({"isError": true})), Err(Refusal::ToolError));
    assert_eq!(refusal::of(Refusal::ToolError), LiveRefusal::ToolError);
}

#[test]
fn every_broker_code_has_its_refusal() {
    let pairs = [
        (LivePageCode::Reauth, LiveRefusal::Reauth),
        (LivePageCode::NeedsReauth, LiveRefusal::NeedsReauth),
        (LivePageCode::ServerNotConnected, LiveRefusal::NotConnected),
        (LivePageCode::BlockedByPolicy, LiveRefusal::BlockedByPolicy),
        (
            LivePageCode::ApprovalRequired,
            LiveRefusal::ApprovalRequired,
        ),
        (LivePageCode::ToolError, LiveRefusal::ToolError),
        (LivePageCode::ServerUnavailable, LiveRefusal::Unavailable),
        (LivePageCode::NotInManifest, LiveRefusal::NotInManifest),
        (LivePageCode::NotDeclared, LiveRefusal::NotDeclared),
        (LivePageCode::NotWriter, LiveRefusal::NotWriter),
        (LivePageCode::Conflict, LiveRefusal::Conflict),
        (LivePageCode::TooLarge, LiveRefusal::TooLarge),
        (LivePageCode::InvalidContent, LiveRefusal::Invalid),
        (LivePageCode::BadRequest, LiveRefusal::Invalid),
        (LivePageCode::NotFound, LiveRefusal::Failed),
        (LivePageCode::Internal, LiveRefusal::Failed),
    ];
    for (code, refusal) in pairs {
        assert_eq!(refusal::code(code), refusal, "{code:?}");
    }
    assert_eq!(refusal::of(Refusal::Offline), LiveRefusal::Offline);
}

#[test]
fn a_manifest_that_differs_from_the_island_stays_proposed() {
    let mut island = KeptArtifact::new(
        "Deals",
        wire::Body::Text {
            markdown: String::new(),
        },
    );
    island.binding = Some(binding());
    let matching: Capabilities =
        serde_json::from_value(wire::manifest(&island)).unwrap_or_default();
    assert_eq!(
        source::declared(&island, Some(&view(true, Some(matching)))),
        Declared::Confirmed
    );
    assert_eq!(
        source::declared(&island, Some(&view(true, Some(Capabilities::default())))),
        Declared::Proposed
    );
    assert_eq!(
        source::declared(&island, Some(&view(false, None))),
        Declared::Proposed
    );
}
