//! Knowledge over the fake client: a file streamed with progress and
//! cancelled, the console listing spaces and creating one for a manager and
//! not offered to a reader, the guard over an unsaved edit, and the tree read
//! again on its cadence.

use std::path::PathBuf;
use std::sync::atomic::Ordering;

use systemprompt_identifiers::{KnowledgeAssetId, KnowledgeDocumentId, UserId};
use systemprompt_knowledge_entry::client::KnowledgeApi;
use systemprompt_knowledge_entry::client::fake::FakeKnowledge;
use systemprompt_models::knowledge::exchange::KnowledgeCreate;
use systemprompt_models::knowledge::{
    KnowledgeLevel, KnowledgeVariantWrite, NewKnowledgeDocument, NewKnowledgeSpace, RagMode,
};
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::knowledge::console::KnowledgeConsoleIntent;
use systemprompt_ui_views::knowledge::document::{DocumentSave, KnowledgeDocumentIntent};
use systemprompt_ui_views::knowledge::tree::DocTreeIntent;
use systemprompt_ui_views::transcript::RowRef;
use tokio::runtime::{Builder, Runtime};

use super::super::tests::signed_in;
use super::super::{Effect, Event, LiveApp};
use super::{
    KnowledgeCall, KnowledgeEffect, KnowledgeEvent, Leave, SLICE, StreamStop, cancel_download,
    carry, console_intent, console_page, document_intent, may_leave, open_console, stream_into,
    tree_intent,
};

const BYTES: usize = SLICE * 3 + 10;

pub(super) struct Rig {
    pub(super) app: LiveApp,
    fake: FakeKnowledge,
    rt: Runtime,
    pub(super) docs: Vec<KnowledgeDocumentId>,
    asset: KnowledgeAssetId,
}

fn create(space: &systemprompt_identifiers::KnowledgeSpaceId, slug: &str) -> KnowledgeCreate {
    KnowledgeCreate {
        document: NewKnowledgeDocument {
            space: space.clone(),
            parent: None,
            position: None,
            slug: slug.to_owned(),
            icon: None,
            rag_mode: RagMode::Default,
        },
        lang: "en".to_owned(),
        variant: KnowledgeVariantWrite {
            title: slug.to_owned(),
            description: String::new(),
            body: format!("# {slug}\n"),
            front_matter: serde_json::Map::new(),
            properties: std::collections::BTreeMap::new(),
        },
    }
}

pub(super) fn rig() -> Rig {
    let rt = Builder::new_current_thread()
        .enable_time()
        .build()
        .unwrap_or_else(|e| panic!("{e}"));
    let fake = FakeKnowledge::new(UserId::new("user-me"));
    let (docs, asset) = rt.block_on(async {
        let space = fake
            .create_space(&NewKnowledgeSpace {
                slug: "eng".to_owned(),
                name: "Engineering".to_owned(),
                default_lang: "en".to_owned(),
                langs: vec!["en".to_owned()],
                properties: systemprompt_models::knowledge::PropertySchema::default(),
            })
            .await
            .unwrap_or_else(|e| panic!("{e}"));
        let mut docs = Vec::new();
        for slug in ["ops", "backups"] {
            let made = fake.create_document(&create(&space.id, slug)).await;
            docs.push(made.unwrap_or_else(|e| panic!("{e}")).document.id);
        }
        let up = fake
            .upload_asset(&docs[0], "manual.bin", vec![7u8; BYTES])
            .await;
        (docs, up.unwrap_or_else(|e| panic!("{e}")).asset.id)
    });
    let mut rig = Rig {
        app: signed_in(),
        fake,
        rt,
        docs,
        asset,
    };
    super::open(&mut rig.app);
    rig.pump();
    rig
}

impl Rig {
    pub(super) fn pump(&mut self) -> Vec<Effect> {
        let mut rest = Vec::new();
        for _ in 0..16 {
            let mut calls = Vec::new();
            for effect in self.app.take_effects() {
                match effect {
                    Effect::Knowledge(KnowledgeEffect::Call(call)) => calls.push(call),
                    other => rest.push(other),
                }
            }
            if calls.is_empty() {
                break;
            }
            for call in calls {
                let heard = self.rt.block_on(carry(Ok(&self.fake), call));
                self.app.on(Event::Knowledge(heard));
            }
        }
        rest
    }

    pub(super) fn open_doc(&mut self, at: usize) {
        let row = RowRef(self.docs[at].as_str().to_owned());
        tree_intent(&mut self.app, DocTreeIntent::Open(row));
        self.pump();
    }

    fn start_download(&mut self) -> (u64, std::sync::Arc<std::sync::atomic::AtomicBool>) {
        self.open_doc(0);
        let row = RowRef(self.asset.as_str().to_owned());
        document_intent(&mut self.app, KnowledgeDocumentIntent::OpenFile(row));
        self.pump()
            .into_iter()
            .find_map(|e| match e {
                Effect::Knowledge(KnowledgeEffect::Stream { ticket, cancel, .. }) => {
                    Some((ticket, cancel))
                },
                _ => None,
            })
            .unwrap_or_else(|| panic!("no stream asked"))
    }
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("knowledge-stream-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
    dir.join("manual.bin")
}

#[test]
fn a_streamed_download_reports_progress_and_keeps_the_file() {
    let mut rig = rig();
    let (ticket, cancel) = rig.start_download();
    let to = scratch("whole");
    let mut reports = 0;
    let app = &mut rig.app;
    let result = rig.rt.block_on(stream_into(
        &rig.fake,
        &rig.asset,
        &to,
        &cancel,
        |received, total| {
            reports += 1;
            app.on(Event::Knowledge(KnowledgeEvent::Progress {
                ticket,
                received,
                total,
            }));
        },
    ));
    assert_eq!(result, Ok(BYTES as u64));
    assert_eq!(reports, 4);
    let desk = rig
        .app
        .knowledge
        .download
        .as_ref()
        .unwrap_or_else(|| panic!("desk"));
    assert_eq!(
        (desk.received, desk.total),
        (BYTES as u64, Some(BYTES as u64))
    );
    assert!(desk.label(rig.app.locale).contains("100"));
    rig.app.on(Event::Knowledge(KnowledgeEvent::Streamed {
        ticket,
        result: Ok(to.clone()),
    }));
    assert!(rig.app.knowledge.download.is_none());
    let kept = std::fs::metadata(&to).map(|m| m.len()).unwrap_or_default();
    assert_eq!(kept, BYTES as u64);
}

#[test]
fn a_streamed_download_can_be_cancelled_and_leaves_nothing() {
    let mut rig = rig();
    let (ticket, cancel) = rig.start_download();
    let to = scratch("cancelled");
    let app = &mut rig.app;
    let result = rig.rt.block_on(stream_into(
        &rig.fake,
        &rig.asset,
        &to,
        &cancel,
        |received, total| {
            app.on(Event::Knowledge(KnowledgeEvent::Progress {
                ticket,
                received,
                total,
            }));
            cancel_download(app);
        },
    ));
    assert_eq!(result, Err(StreamStop::Cancelled));
    assert!(cancel.load(Ordering::Acquire));
    assert!(rig.app.knowledge.download.is_none());
    assert!(!to.exists());
    assert!(!to.with_file_name("manual.bin.part").exists());
}

#[test]
fn the_console_lists_spaces_and_creates_one_for_a_manager() {
    let mut rig = rig();
    assert!(rig.app.knowledge.console.manages);
    open_console(&mut rig.app);
    rig.pump();
    let page = console_page(&rig.app.knowledge, rig.app.locale);
    assert_eq!(page.figures.map(|f| f.spaces), Some(1));
    assert_eq!(page.spaces.len(), 1);
    assert_eq!(page.spaces[0].name, "Engineering");
    rig.app.knowledge.console.name.text = "Field Notes".to_owned();
    console_intent(&mut rig.app, KnowledgeConsoleIntent::Create);
    rig.pump();
    assert!(rig.fake.calls().contains(&"create_space"));
    let page = console_page(&rig.app.knowledge, rig.app.locale);
    assert_eq!(page.figures.map(|f| f.spaces), Some(2));
    assert!(
        page.spaces
            .iter()
            .any(|s| s.slug == "field-notes" && s.name == "Field Notes")
    );
    assert_eq!(rig.app.knowledge.console.name.text, "");
}

#[test]
fn the_console_is_not_offered_to_a_reader() {
    let mut rig = rig();
    rig.fake.set_level(KnowledgeLevel::Read);
    console_intent(&mut rig.app, KnowledgeConsoleIntent::Refresh);
    rig.pump();
    assert!(!rig.app.knowledge.console.manages);
    open_console(&mut rig.app);
    assert!(!rig.app.knowledge.console.open);
}

#[test]
fn the_unsaved_guard_asks_before_leaving_and_each_answer_works() {
    let mut rig = rig();
    rig.open_doc(0);
    rig.app.knowledge.doc.save = DocumentSave::Dirty;
    let backups = RowRef(rig.docs[1].as_str().to_owned());
    tree_intent(&mut rig.app, DocTreeIntent::Open(backups.clone()));
    rig.pump();
    assert_eq!(rig.app.knowledge.doc.id.as_ref(), Some(&rig.docs[0]));
    assert!(rig.app.knowledge.doc.confirm_discard);
    document_intent(&mut rig.app, KnowledgeDocumentIntent::KeepEditing);
    assert!(rig.app.knowledge.leaving.is_none());
    assert!(!may_leave(
        &mut rig.app,
        Leave::Frame(FrameIntent::OpenHome)
    ));
    document_intent(&mut rig.app, KnowledgeDocumentIntent::KeepEditing);
    tree_intent(&mut rig.app, DocTreeIntent::Open(backups));
    document_intent(&mut rig.app, KnowledgeDocumentIntent::ConfirmDiscard);
    rig.pump();
    assert_eq!(rig.app.knowledge.doc.id.as_ref(), Some(&rig.docs[1]));
    assert!(may_leave(&mut rig.app, Leave::Frame(FrameIntent::OpenHome)));
}

#[test]
fn the_tree_is_read_again_on_its_cadence_while_the_page_shows() {
    let mut rig = rig();
    let round = rig.app.knowledge.follow_round;
    rig.app
        .on(Event::Knowledge(KnowledgeEvent::FollowDue(round - 1)));
    assert!(rig.app.take_effects().is_empty());
    rig.app
        .on(Event::Knowledge(KnowledgeEvent::FollowDue(round)));
    let effects = rig.app.take_effects();
    assert!(effects.iter().any(|e| matches!(
        e,
        Effect::Knowledge(KnowledgeEffect::Call(KnowledgeCall::Tree))
    )));
    assert!(
        effects
            .iter()
            .any(|e| matches!(e, Effect::Knowledge(KnowledgeEffect::Follow { .. })))
    );
}
