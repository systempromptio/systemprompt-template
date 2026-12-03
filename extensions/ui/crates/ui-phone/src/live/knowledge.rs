//! The knowledge section's requests against the knowledge client: built
//! from the signed-in session's address and bearer on the first request and
//! kept for the session, then each request carried out as the client's own
//! call and answered to the section as what it read, what it wrote, or the
//! problem its page says.

use std::sync::Arc;

use systemprompt_knowledge_wire::client::{
    KnowledgeApi, KnowledgeClient, KnowledgeClientError, SharedKnowledgeApi,
};
use systemprompt_knowledge_wire::exchange::{
    KnowledgeCreate, KnowledgeQuestion, KnowledgeSave, KnowledgeSearchQuery,
};
use systemprompt_knowledge_wire::ids::{KnowledgeDocumentId, KnowledgeSpaceId};
use systemprompt_knowledge_wire::{KnowledgeVariantWrite, NewKnowledgeDocument};
use systemprompt_ui_sections::knowledge::{
    Capability, KnowledgeAnswer, KnowledgeProblem, KnowledgeRequest, Wrote,
};
use systemprompt_ui_sections::row::RowRef;

use super::{Inner, Update};
use crate::bind::knowledge::{found, page, problem, reply, spaces};

type Carried<T> = Result<T, KnowledgeClientError>;

fn document(at: &RowRef) -> Carried<KnowledgeDocumentId> {
    Ok(KnowledgeDocumentId::try_new(at.as_str())?)
}

// Why: a slug is the title in lower case, its runs of anything else one
// dash; the instance refuses one already taken and the form says so.
#[must_use]
pub fn slug(title: &str) -> String {
    title
        .split(|c: char| !c.is_alphanumeric())
        .filter(|part| !part.is_empty())
        .map(str::to_lowercase)
        .collect::<Vec<_>>()
        .join("-")
}

// Why: a new page is written in its space's default language.
async fn create(
    api: &dyn KnowledgeApi,
    space: &RowRef,
    parent: Option<&RowRef>,
    title: String,
) -> Carried<Wrote> {
    let space = KnowledgeSpaceId::try_new(space.as_str())?;
    let tree = api.tree(None).await?;
    let lang = tree
        .spaces
        .iter()
        .find(|held| held.space.id == space)
        .map(|held| held.space.default_lang.clone())
        .ok_or_else(|| {
            KnowledgeClientError::refused(404, "knowledge_not_found", "no such space")
        })?;
    let create = KnowledgeCreate {
        document: NewKnowledgeDocument {
            space,
            parent: parent.map(document).transpose()?,
            position: None,
            slug: slug(&title),
            icon: None,
            rag_mode: Default::default(),
        },
        lang,
        variant: KnowledgeVariantWrite {
            title,
            description: String::new(),
            body: String::new(),
            front_matter: Default::default(),
            properties: Default::default(),
        },
    };
    let read = api.create_document(&create).await?;
    Ok(Wrote::Created(Box::new(page(&read))))
}

// Why: the phone edits a page's title and body only, so what else the
// variant holds (its description, front matter and properties) is read and
// written back as it stands; the revision refuses a save over a newer one.
async fn save(
    api: &dyn KnowledgeApi,
    at: &RowRef,
    lang: &str,
    revision: u32,
    (title, body): (String, String),
) -> Carried<Wrote> {
    let id = document(at)?;
    let held = api.read_document(&id, Some(lang)).await?.variant;
    let save = KnowledgeSave {
        expected_revision: i32::try_from(revision).ok(),
        variant: KnowledgeVariantWrite {
            title,
            description: held.description,
            body,
            front_matter: held.front_matter,
            properties: held.properties,
        },
    };
    api.save_variant(&id, lang, &save).await?;
    let read = api.read_document(&id, Some(lang)).await?;
    Ok(Wrote::Saved(Box::new(page(&read))))
}

// Why: None for a request that has no answer (the open page put away).
pub async fn carry(
    api: &dyn KnowledgeApi,
    request: KnowledgeRequest,
) -> Carried<Option<KnowledgeAnswer>> {
    let answer = match request {
        KnowledgeRequest::Tree => KnowledgeAnswer::Tree(spaces(&api.tree(None).await?)),
        KnowledgeRequest::Read { document: at, lang } => {
            let read = api.read_document(&document(&at)?, lang.as_deref()).await?;
            KnowledgeAnswer::Read(Box::new(page(&read)))
        },
        KnowledgeRequest::Close => return Ok(None),
        KnowledgeRequest::Search(query) => {
            let query = KnowledgeSearchQuery {
                query,
                ..KnowledgeSearchQuery::default()
            };
            found(&api.search(&query).await?)
        },
        KnowledgeRequest::Ask(question) => {
            let question = KnowledgeQuestion {
                question,
                ..KnowledgeQuestion::default()
            };
            KnowledgeAnswer::Answered(reply(&api.answer(&question).await?))
        },
        KnowledgeRequest::Create {
            space,
            parent,
            title,
        } => KnowledgeAnswer::Wrote(create(api, &space, parent.as_ref(), title).await?),
        KnowledgeRequest::Save {
            document: at,
            lang,
            revision,
            title,
            body,
        } => KnowledgeAnswer::Wrote(save(api, &at, &lang, revision, (title, body)).await?),
        KnowledgeRequest::Bin(at) => {
            api.trash_document(&document(&at)?).await?;
            KnowledgeAnswer::Wrote(Wrote::Binned(at))
        },
    };
    Ok(Some(answer))
}

// Why: a session not signed in has no knowledge base to read; the instance
// refuses the access of an ended session, so a client lasts one sign-in.
fn client(inner: &Arc<Inner>) -> Result<SharedKnowledgeApi, KnowledgeProblem> {
    if let Some(held) = inner.surfaces().knowledge.clone() {
        return Ok(held);
    }
    let withheld = KnowledgeProblem::Withheld {
        capability: Capability::Reading,
    };
    let access = inner.app.knowledge().map_err(|_| withheld)?;
    let built =
        KnowledgeClient::connect(&access.base_url, access.token).map_err(|e| problem(&e))?;
    let api: SharedKnowledgeApi = Arc::new(built);
    inner.surfaces().knowledge = Some(Arc::clone(&api));
    Ok(api)
}

pub(super) async fn run(inner: &Arc<Inner>, request: KnowledgeRequest) {
    let asked = request.asked();
    let carried = match client(inner) {
        Ok(api) => carry(api.as_ref(), request).await.map_err(|e| problem(&e)),
        Err(problem) => Err(problem),
    };
    let answer = match (carried, asked) {
        (Ok(Some(answer)), _) => answer,
        (Err(problem), Some(asked)) => KnowledgeAnswer::Refused { asked, problem },
        (Ok(None), _) | (Err(_), None) => return,
    };
    inner.push(Update::Knowledge(Box::new(answer)));
}
