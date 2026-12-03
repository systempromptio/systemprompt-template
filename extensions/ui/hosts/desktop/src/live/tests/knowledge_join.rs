//! Brain (the knowledge base) joined to the window over the fake knowledge
//! client: the tree fills and a child is drawn as it opens, a document is
//! created, renamed and moved, a refused rename is put back, a document opens
//! and switches language, an edit is saved, a stale save shows the conflict
//! and each choice works, and a search's answer opens its citation.

use systemprompt_identifiers::{KnowledgeDocumentId, KnowledgeSpaceId, UserId};
use systemprompt_knowledge_entry::client::KnowledgeApi;
use systemprompt_knowledge_entry::client::fake::FakeKnowledge;
use systemprompt_models::knowledge::exchange::KnowledgeCreate;
use systemprompt_models::knowledge::{
    KnowledgeVariantWrite, NewKnowledgeDocument, NewKnowledgeSpace, PropertyDefinition,
    PropertySchema, PropertyType, RagMode,
};
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::knowledge::KnowledgeRead;
use systemprompt_ui_views::knowledge::document::{
    DocumentSave, KnowledgeDocumentIntent, KnowledgeLoad, MarkdownSource, PropertyField,
};
use systemprompt_ui_views::knowledge::language::KnowledgeLanguageIntent;
use systemprompt_ui_views::knowledge::modes::KnowledgeModesIntent;
use systemprompt_ui_views::knowledge::search::{DocAnswer, DocSearchIntent};
use systemprompt_ui_views::knowledge::tree::{DocChildren, DocTreeIntent, space_lines};
use systemprompt_ui_views::transcript::RowRef;
use tokio::runtime::{Builder, Runtime};

use super::super::knowledge::{
    self, KnowledgeCall, KnowledgeEffect, carry, doc_tree, document_intent, document_page,
    language_intent, modes_intent, moved, search_intent, search_page, tree_intent,
};
use super::super::{Effect, Event, LiveApp, intents};
use super::signed_in;

/// The window, the fake instance behind it and the runtime its calls run on.
pub(super) struct Rig {
    pub app: LiveApp,
    pub fake: FakeKnowledge,
    pub rt: Runtime,
    pub space: KnowledgeSpaceId,
    pub ops: KnowledgeDocumentId,
    pub backups: KnowledgeDocumentId,
}

fn write(title: &str, body: &str) -> KnowledgeVariantWrite {
    KnowledgeVariantWrite {
        title: title.to_owned(),
        description: String::new(),
        body: body.to_owned(),
        front_matter: serde_json::Map::new(),
        properties: std::collections::BTreeMap::new(),
    }
}

fn create(
    space: &KnowledgeSpaceId,
    parent: Option<&KnowledgeDocumentId>,
    slug: &str,
    v: KnowledgeVariantWrite,
) -> KnowledgeCreate {
    KnowledgeCreate {
        document: NewKnowledgeDocument {
            space: space.clone(),
            parent: parent.cloned(),
            position: None,
            slug: slug.to_owned(),
            icon: None,
            rag_mode: RagMode::Default,
        },
        lang: "en".to_owned(),
        variant: v,
    }
}

fn schema() -> PropertySchema {
    PropertySchema::new(vec![PropertyDefinition {
        name: "reviewed".to_owned(),
        string: Some("Reviewed".to_owned()),
        kind: PropertyType::Boolean,
        selection: Vec::new(),
        tags: Vec::new(),
    }])
    .unwrap_or_else(|e| panic!("{e}"))
}

pub(super) fn rig() -> Rig {
    let rt = Builder::new_current_thread()
        .build()
        .unwrap_or_else(|e| panic!("{e}"));
    let fake = FakeKnowledge::new(UserId::new("user-me"));
    let (space, ops, backups) = rt.block_on(async {
        let space = fake
            .create_space(&NewKnowledgeSpace {
                slug: "eng".to_owned(),
                name: "Engineering".to_owned(),
                default_lang: "en".to_owned(),
                langs: vec!["en".to_owned(), "es".to_owned()],
                properties: schema(),
            })
            .await
            .unwrap_or_else(|e| panic!("{e}"));
        let ops = fake
            .create_document(&create(
                &space.id,
                None,
                "ops",
                write(
                    "Operations",
                    "# Ops
",
                ),
            ))
            .await
            .unwrap_or_else(|e| panic!("{e}"));
        let backups = fake
            .create_document(&create(
                &space.id,
                Some(&ops.document.id),
                "backups",
                write(
                    "Backups",
                    "Nightly backups are kept for thirty days.
",
                ),
            ))
            .await
            .unwrap_or_else(|e| panic!("{e}"));
        (space.id, ops.document.id, backups.document.id)
    });
    Rig {
        app: signed_in(),
        fake,
        rt,
        space,
        ops,
        backups,
    }
}

impl Rig {
    // Why: every client call the window asked for, carried over the fake
    // and answered, until the window asks for nothing more.
    pub(super) fn pump(&mut self) {
        for _ in 0..16 {
            let calls: Vec<KnowledgeCall> = self
                .app
                .take_effects()
                .into_iter()
                .filter_map(|e| match e {
                    Effect::Knowledge(KnowledgeEffect::Call(call)) => Some(call),
                    _ => None,
                })
                .collect();
            if calls.is_empty() {
                return;
            }
            for call in calls {
                let heard = self.rt.block_on(carry(Ok(&self.fake), call));
                self.app.on(Event::Knowledge(heard));
            }
        }
    }

    pub(super) fn opened() -> Self {
        let mut rig = rig();
        intents::frame(
            &mut rig.app,
            FrameIntent::OpenDestination(knowledge::ID.to_owned()),
        );
        rig.pump();
        rig
    }

    pub(super) fn reading() -> Self {
        let mut rig = Self::opened();
        let backups = rig.backups.clone();
        tree_intent(&mut rig.app, DocTreeIntent::Open(row(&backups)));
        rig.pump();
        rig
    }
}

pub(super) fn row(id: &KnowledgeDocumentId) -> RowRef {
    RowRef(id.as_str().to_owned())
}

fn top_titles(app: &LiveApp) -> Vec<String> {
    let tree = doc_tree(&app.knowledge, app.locale);
    tree.spaces[0]
        .documents
        .nodes()
        .iter()
        .map(|n| n.title.clone())
        .collect()
}

#[test]
fn the_tree_fills_and_a_child_is_drawn_when_its_row_opens() {
    let mut rig = Rig::opened();
    assert!(knowledge::is_open(&rig.app));
    let tree = doc_tree(&rig.app.knowledge, rig.app.locale);
    assert_eq!(tree.read, KnowledgeRead::Ready);
    assert_eq!(tree.spaces[0].name, "Engineering");
    let ops = &tree.spaces[0].documents.nodes()[0];
    assert_eq!(ops.title, "Operations");
    assert_eq!(ops.children, DocChildren::Unread);
    tree_intent(&mut rig.app, DocTreeIntent::Expand(row(&rig.ops)));
    let tree = doc_tree(&rig.app.knowledge, rig.app.locale);
    let children = tree.spaces[0].documents.nodes()[0].children.nodes();
    assert_eq!(children.len(), 1);
    assert_eq!(children[0].title, "Backups");
}

#[test]
fn a_new_document_opens_for_its_name_and_moves_by_drag() {
    let mut rig = Rig::opened();
    let space = RowRef(rig.space.as_str().to_owned());
    tree_intent(&mut rig.app, DocTreeIntent::NewDocument(space));
    rig.pump();
    let made = rig
        .app
        .knowledge
        .renaming
        .clone()
        .unwrap_or_else(|| panic!("renaming"));
    assert_eq!(
        rig.app
            .knowledge
            .doc
            .id
            .as_ref()
            .map(KnowledgeDocumentId::as_str),
        Some(made.0.as_str())
    );
    rig.app.knowledge.rename.text = "Runbook".to_owned();
    tree_intent(&mut rig.app, DocTreeIntent::SaveRename);
    assert!(top_titles(&rig.app).contains(&"Runbook".to_owned()));
    rig.pump();
    assert!(top_titles(&rig.app).contains(&"Runbook".to_owned()));
    let tree = doc_tree(&rig.app.knowledge, rig.app.locale);
    let lines = space_lines(&tree, 0);
    let from = lines
        .iter()
        .position(|l| l.title == "Runbook")
        .unwrap_or_else(|| panic!("line"));
    let to = lines
        .iter()
        .position(|l| l.title == "Operations")
        .unwrap_or_else(|| panic!("line"));
    moved(&mut rig.app, from, to);
    assert_eq!(top_titles(&rig.app)[0], "Runbook");
    rig.pump();
    assert!(rig.fake.calls().contains(&"move_document"));
    let runbook = KnowledgeDocumentId::new(made.0);
    let stored = rig
        .rt
        .block_on(rig.fake.read_document(&runbook, None))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        (stored.document.parent, stored.document.position),
        (None, 0)
    );
}

#[test]
fn a_rename_the_instance_refuses_is_put_back_with_its_failure() {
    let mut rig = Rig::opened();
    tree_intent(&mut rig.app, DocTreeIntent::Rename(row(&rig.ops)));
    rig.app.knowledge.rename.text = "Operations handbook".to_owned();
    tree_intent(&mut rig.app, DocTreeIntent::SaveRename);
    assert_eq!(top_titles(&rig.app), vec!["Operations handbook".to_owned()]);
    rig.fake.refuse_next(403, "knowledge_forbidden");
    rig.pump();
    assert_eq!(top_titles(&rig.app), vec!["Operations".to_owned()]);
    assert_eq!(rig.app.toasts.queue.len(), 1);
}

#[test]
fn a_document_trashed_waits_on_the_shelf_and_comes_back() {
    let mut rig = Rig::opened();
    tree_intent(&mut rig.app, DocTreeIntent::Trash(row(&rig.ops)));
    assert_eq!(top_titles(&rig.app).len(), 0);
    rig.pump();
    assert_eq!(rig.app.knowledge.trash.items.len(), 1);
    tree_intent(&mut rig.app, DocTreeIntent::Restore(row(&rig.ops)));
    rig.pump();
    assert_eq!(rig.app.knowledge.trash.items.len(), 0);
    assert_eq!(top_titles(&rig.app), vec!["Operations".to_owned()]);
}

#[test]
fn a_document_opens_with_its_properties_and_switches_language() {
    let mut rig = Rig::opened();
    let backups = rig.backups.clone();
    tree_intent(&mut rig.app, DocTreeIntent::Open(row(&backups)));
    rig.pump();
    let page = document_page(&rig.app.knowledge, rig.app.locale);
    assert_eq!(page.load, KnowledgeLoad::Ready);
    assert_eq!(page.title, "Backups");
    assert_eq!(page.trail.len(), 1);
    assert_eq!(page.properties[0].field, PropertyField::Flag(false));
    assert_eq!(page.languages.current, "en");
    language_intent(
        &mut rig.app,
        KnowledgeLanguageIntent::Choose(RowRef("es".to_owned())),
    );
    rig.pump();
    let page = document_page(&rig.app.knowledge, rig.app.locale);
    let fallback = page
        .languages
        .fallback
        .unwrap_or_else(|| panic!("fallback"));
    assert_eq!(
        (fallback.asked.as_str(), fallback.shown.as_str()),
        ("es", "en")
    );
    language_intent(
        &mut rig.app,
        KnowledgeLanguageIntent::CreateFrom(RowRef("en".to_owned())),
    );
    rig.pump();
    let page = document_page(&rig.app.knowledge, rig.app.locale);
    assert_eq!(page.languages.current, "es");
    assert!(page.languages.fallback.is_none());
}

#[test]
fn an_edit_is_saved_and_a_property_while_reading_saves_at_once() {
    let mut rig = Rig::opened();
    let backups = rig.backups.clone();
    tree_intent(&mut rig.app, DocTreeIntent::Open(row(&backups)));
    rig.pump();
    modes_intent(&mut rig.app, KnowledgeModesIntent::Edit);
    rig.app.knowledge.doc.title.text = "Backup policy".to_owned();
    rig.app.knowledge.doc.source = MarkdownSource::new(
        "Backups are kept for ninety days.
",
    );
    document_intent(&mut rig.app, KnowledgeDocumentIntent::Save);
    assert_eq!(
        document_page(&rig.app.knowledge, rig.app.locale).save,
        DocumentSave::Saving
    );
    rig.pump();
    let page = document_page(&rig.app.knowledge, rig.app.locale);
    assert_eq!(page.save, DocumentSave::Saved);
    assert_eq!(page.title, "Backup policy");
    assert_eq!(page.revision.map(|r| r.number), Some(2));
    modes_intent(&mut rig.app, KnowledgeModesIntent::Read);
    document_intent(
        &mut rig.app,
        KnowledgeDocumentIntent::ToggleFlag(RowRef("reviewed".to_owned())),
    );
    rig.pump();
    let page = document_page(&rig.app.knowledge, rig.app.locale);
    assert_eq!(page.properties[0].field, PropertyField::Flag(true));
    assert_eq!(page.revision.map(|r| r.number), Some(3));
}

fn stale(rig: &mut Rig) {
    let backups = rig.backups.clone();
    tree_intent(&mut rig.app, DocTreeIntent::Open(row(&backups)));
    rig.pump();
    modes_intent(&mut rig.app, KnowledgeModesIntent::Edit);
    rig.app.knowledge.doc.title.text = "Mine".to_owned();
    rig.rt.block_on(async {
        let save = systemprompt_models::knowledge::exchange::KnowledgeSave {
            expected_revision: Some(1),
            variant: write(
                "Theirs",
                "Changed elsewhere.
",
            ),
        };
        rig.fake
            .save_variant(&backups, "en", &save)
            .await
            .unwrap_or_else(|e| panic!("{e}"));
    });
    document_intent(&mut rig.app, KnowledgeDocumentIntent::Save);
    rig.pump();
    let page = document_page(&rig.app.knowledge, rig.app.locale);
    let DocumentSave::Conflict { theirs } = page.save else {
        panic!("a conflict, not {:?}", page.save);
    };
    assert_eq!(theirs.number, 2);
}

#[test]
fn a_stale_save_shows_the_conflict_and_keep_mine_saves_over_it() {
    let mut rig = Rig::opened();
    stale(&mut rig);
    document_intent(&mut rig.app, KnowledgeDocumentIntent::KeepMine);
    rig.pump();
    let page = document_page(&rig.app.knowledge, rig.app.locale);
    assert_eq!(page.save, DocumentSave::Saved);
    assert_eq!(page.title, "Mine");
    assert_eq!(page.revision.map(|r| r.number), Some(3));
}

#[test]
fn a_stale_save_shows_the_conflict_and_take_theirs_reads_it() {
    let mut rig = Rig::opened();
    stale(&mut rig);
    document_intent(&mut rig.app, KnowledgeDocumentIntent::TakeTheirs);
    rig.pump();
    let page = document_page(&rig.app.knowledge, rig.app.locale);
    assert_eq!(page.save, DocumentSave::Clean);
    assert_eq!(page.title, "Theirs");
    assert_eq!(rig.app.knowledge.doc.title.text, "Theirs");
}

#[test]
fn a_search_answers_and_its_citation_opens_the_document() {
    let mut rig = Rig::opened();
    rig.app.knowledge.search.query.text = "backups".to_owned();
    search_intent(&mut rig.app, DocSearchIntent::Search);
    rig.pump();
    let page = search_page(&rig.app.knowledge, rig.app.locale);
    assert_eq!(page.hits()[0].title, "Backups");
    assert_eq!(page.hits()[0].space, "Engineering");
    search_intent(&mut rig.app, DocSearchIntent::Ask);
    rig.pump();
    let page = search_page(&rig.app.knowledge, rig.app.locale);
    let DocAnswer::Answered { citations, .. } = page.answer else {
        panic!("an answer, not {:?}", page.answer);
    };
    search_intent(
        &mut rig.app,
        DocSearchIntent::Open(citations[0].document.clone()),
    );
    rig.pump();
    assert_eq!(
        document_page(&rig.app.knowledge, rig.app.locale).title,
        "Backups"
    );
}
