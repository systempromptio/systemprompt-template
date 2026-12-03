//! The knowledge client calls behind the Brain page: [`carry`] makes one
//! call (or two) and turns the answer into a [`KnowledgeEvent`], over the
//! HTTP client or, in tests, the fake.

use std::future::Future;
use std::path::Path;

use systemprompt_identifiers::KnowledgeDocumentId;
use systemprompt_knowledge_entry::client::{
    KnowledgeApi, KnowledgeClientError, KnowledgeClientResult,
};
use systemprompt_models::knowledge::KnowledgeVariantWrite;
use systemprompt_models::knowledge::exchange::{KnowledgeSave, KnowledgeTarget};

use super::effect::{DocumentRead, KnowledgeCall, KnowledgeEvent, KnowledgeProblem};

// Why: the people a grant's field offers at once.
const PEOPLE: u32 = 8;

/// The client a call goes through, or why there is none.
pub type KnowledgeLine<'a> = Result<&'a dyn KnowledgeApi, KnowledgeProblem>;

async fn call<'a, T, F>(
    line: &KnowledgeLine<'a>,
    make: impl FnOnce(&'a dyn KnowledgeApi) -> F,
) -> Result<T, KnowledgeProblem>
where
    F: Future<Output = KnowledgeClientResult<T>>,
{
    match line {
        Ok(api) => make(*api).await.map_err(|e| KnowledgeProblem::from(&e)),
        Err(problem) => Err(*problem),
    }
}

async fn rename(
    line: &KnowledgeLine<'_>,
    document: &KnowledgeDocumentId,
    lang: &str,
    title: String,
) -> Result<(), KnowledgeProblem> {
    let variant = call(line, |a| a.read_document(document, Some(lang)))
        .await?
        .variant;
    let save = KnowledgeSave {
        expected_revision: Some(variant.revision),
        variant: KnowledgeVariantWrite {
            title,
            description: variant.description,
            body: variant.body,
            front_matter: variant.front_matter,
            properties: variant.properties,
        },
    };
    call(line, |a| a.save_variant(document, lang, &save))
        .await
        .map(|_| ())
}

async fn read(
    line: &KnowledgeLine<'_>,
    document: &KnowledgeDocumentId,
    lang: Option<&str>,
) -> Result<Box<DocumentRead>, KnowledgeProblem> {
    let read = call(line, |a| a.read_document(document, lang)).await?;
    // Why: a document whose files do not list still reads; its files show none.
    let assets = call(line, |a| a.list_assets(document))
        .await
        .map(|list| list.assets)
        .unwrap_or_default();
    Ok(Box::new(DocumentRead { read, assets }))
}

async fn saved(
    line: &KnowledgeLine<'_>,
    document: KnowledgeDocumentId,
    lang: &str,
    save: &KnowledgeSave,
) -> KnowledgeEvent {
    let api = match line {
        Ok(api) => *api,
        Err(problem) => {
            return KnowledgeEvent::Saved {
                document,
                result: Err(*problem),
            };
        },
    };
    match api.save_variant(&document, lang, save).await {
        Ok(variant) => KnowledgeEvent::Saved {
            document,
            result: Ok(Box::new(variant)),
        },
        Err(KnowledgeClientError::RevisionConflict(conflict)) => {
            let theirs = api
                .list_revisions(&document, lang)
                .await
                .ok()
                .and_then(|list| list.into_iter().find(|r| r.number == conflict.current))
                .map(Box::new);
            KnowledgeEvent::Conflict {
                document,
                current: conflict.current,
                theirs,
            }
        },
        Err(error) => KnowledgeEvent::Saved {
            document,
            result: Err(KnowledgeProblem::from(&error)),
        },
    }
}

async fn upload(
    line: &KnowledgeLine<'_>,
    document: &KnowledgeDocumentId,
    path: &Path,
) -> KnowledgeEvent {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let result = match std::fs::read(path) {
        Ok(bytes) => call(line, |a| a.upload_asset(document, &name, bytes))
            .await
            .map(|up| Box::new(up.asset)),
        Err(_) => Err(KnowledgeProblem::Unreadable),
    };
    KnowledgeEvent::Uploaded {
        document: document.clone(),
        result,
    }
}

async fn tree_change(line: &KnowledgeLine<'_>, call_: KnowledgeCall) -> KnowledgeEvent {
    let (ticket, result) = match call_ {
        KnowledgeCall::Rename {
            ticket,
            document,
            lang,
            title,
        } => (ticket, rename(line, &document, &lang, title).await),
        KnowledgeCall::Move {
            ticket,
            document,
            to,
        } => (
            ticket,
            call(line, |a| a.move_document(&document, &to))
                .await
                .map(|_| ()),
        ),
        KnowledgeCall::Trash { ticket, document } => (
            ticket,
            call(line, |a| a.trash_document(&document))
                .await
                .map(|_| ()),
        ),
        KnowledgeCall::Restore { ticket, document } => (
            ticket,
            call(line, |a| a.restore_document(&document))
                .await
                .map(|_| ()),
        ),
        _ => return KnowledgeEvent::Tree(Err(KnowledgeProblem::Failed)),
    };
    KnowledgeEvent::Changed { ticket, result }
}

// Why: one call carried to its answer, over whichever client the line holds.
pub async fn carry(line: KnowledgeLine<'_>, call_: KnowledgeCall) -> KnowledgeEvent {
    let line = &line;
    match call_ {
        KnowledgeCall::Tree => {
            KnowledgeEvent::Tree(call(line, |a| a.tree(None)).await.map(Box::new))
        },
        KnowledgeCall::Create { ticket, create } => KnowledgeEvent::Created {
            ticket,
            result: call(line, |a| a.create_document(&create))
                .await
                .map(Box::new),
        },
        change @ (KnowledgeCall::Rename { .. }
        | KnowledgeCall::Move { .. }
        | KnowledgeCall::Trash { .. }
        | KnowledgeCall::Restore { .. }) => tree_change(line, change).await,
        KnowledgeCall::Read { document, lang } => {
            let result = read(line, &document, lang.as_deref()).await;
            KnowledgeEvent::Read { document, result }
        },
        KnowledgeCall::Save {
            document,
            lang,
            save,
        } => saved(line, document, &lang, &save).await,
        KnowledgeCall::Access(target) => KnowledgeEvent::Access {
            result: call(line, |a| a.access(&target)).await.map(Box::new),
            target,
            changed: false,
        },
        KnowledgeCall::Grants { target, grants } => KnowledgeEvent::Access {
            result: call(line, |a| a.set_grants(&target, &grants))
                .await
                .map(Box::new),
            target,
            changed: true,
        },
        KnowledgeCall::Inherit { document, change } => KnowledgeEvent::Access {
            result: call(line, |a| a.set_inherit(&document, change))
                .await
                .map(Box::new),
            target: KnowledgeTarget::Document(document),
            changed: true,
        },
        KnowledgeCall::People(query) => {
            KnowledgeEvent::People(call(line, |a| a.people(&query, Some(PEOPLE))).await)
        },
        KnowledgeCall::Search(query) => {
            KnowledgeEvent::Searched(call(line, |a| a.search(&query)).await.map(Box::new))
        },
        KnowledgeCall::Answer(question) => {
            KnowledgeEvent::Answered(call(line, |a| a.answer(&question)).await.map(Box::new))
        },
        KnowledgeCall::Upload { document, path } => upload(line, &document, &path).await,
        KnowledgeCall::Console => KnowledgeEvent::Console(call(line, KnowledgeApi::console).await),
        KnowledgeCall::CreateSpace(space) => {
            KnowledgeEvent::SpaceCreated(call(line, |a| a.create_space(&space)).await.map(Box::new))
        },
    }
}
