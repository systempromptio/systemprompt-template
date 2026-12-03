//! The Library's requests against the documents slice: its own listing and
//! its own open document, each watched apart from the Documents page's, and
//! a typed answer for each request the slice has no call for.

use std::sync::{Arc, Weak};

use systemprompt_identifiers::{DocumentCommentId, DocumentFolderId, DocumentId};
use systemprompt_mobile::{
    DocumentList, DocumentListListener, DocumentListSnapshot, DocumentListener, DocumentSnapshot,
    DocumentView, Documents, FeatureWatch, MobileError,
};
use systemprompt_models::documents::client::{CommentRequest, DriveScope};

use super::{Inner, Update};
use crate::bind::{error_words, fault_words};
use crate::state::library::LibraryIntent;

/// What a Library request answered, on its way to the UI thread.
#[derive(Debug, Clone)]
pub enum LibraryUpdate {
    Listed(Box<DocumentListSnapshot>),
    ListFailed(String),
    Opened(Box<DocumentSnapshot>),
    OpenFailed(String),
    // Why: None when the reply was taken, else why it was refused.
    Replied(Option<String>),
    Unoffered(LibraryUnoffered),
}

/// A Library request the phone's documents slice has no call for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LibraryUnoffered {
    Scope,
    Thumbnail(DocumentId),
    Page(usize),
    Share,
    CopyLink,
    Upload,
}

// Why: the Library's own listing and document, so its searches and folders
// never move the Documents page's.
#[derive(Default)]
pub(crate) struct LibrarySurfaces {
    list: Option<Arc<DocumentList>>,
    list_watch: Option<Arc<FeatureWatch>>,
    view: Option<Arc<DocumentView>>,
    view_watch: Option<Arc<FeatureWatch>>,
}

struct LibrarySink(Weak<Inner>);

impl LibrarySink {
    fn of(inner: &Arc<Inner>) -> Arc<Self> {
        Arc::new(Self(Arc::downgrade(inner)))
    }

    fn push(&self, update: LibraryUpdate) {
        if let Some(inner) = self.0.upgrade() {
            inner.push(Update::Library(update));
        }
    }
}

impl DocumentListListener for LibrarySink {
    fn changed(&self, state: DocumentListSnapshot) {
        self.push(LibraryUpdate::Listed(Box::new(state)));
    }
}

impl DocumentListener for LibrarySink {
    fn changed(&self, state: DocumentSnapshot) {
        self.push(LibraryUpdate::Opened(Box::new(state)));
    }
}

fn answer(inner: &Inner, update: LibraryUpdate) {
    inner.push(Update::Library(update));
}

pub(super) async fn run(inner: &Arc<Inner>, intent: LibraryIntent) -> Result<(), MobileError> {
    let unoffered = match intent {
        LibraryIntent::List {
            scope,
            folder,
            query,
            cursor,
        } => {
            // Why: the slice lists the caller's own documents; no other scope.
            if !matches!(scope, DriveScope::Recent | DriveScope::Mine) {
                answer(inner, LibraryUpdate::Unoffered(LibraryUnoffered::Scope));
            } else if let Err(error) = list(inner, folder, query, cursor.is_some()).await {
                answer(inner, LibraryUpdate::ListFailed(error_words(&error)));
            }
            return Ok(());
        },
        LibraryIntent::Open(id) => {
            if let Err(error) = open(inner, id).await {
                answer(inner, LibraryUpdate::OpenFailed(error_words(&error)));
            }
            return Ok(());
        },
        LibraryIntent::Reply { id, parent, body } => return reply(inner, &id, parent, body).await,
        LibraryIntent::Thumbnail { id, .. } => LibraryUnoffered::Thumbnail(id),
        LibraryIntent::Page { page, .. } => LibraryUnoffered::Page(page),
        LibraryIntent::Share(_) => LibraryUnoffered::Share,
        LibraryIntent::CopyLink(_) => LibraryUnoffered::CopyLink,
        LibraryIntent::Upload { .. } => LibraryUnoffered::Upload,
    };
    answer(inner, LibraryUpdate::Unoffered(unoffered));
    Ok(())
}

// Why: the features open on their own tasks after the session admits them,
// so a press can arrive before the Documents task has kept its handle; the
// app hands out the same slice either way, and refuses it when not admitted.
fn documents(inner: &Arc<Inner>) -> Result<Arc<Documents>, MobileError> {
    let held = inner.surfaces().documents.clone();
    held.map_or_else(|| inner.app.documents(), Ok)
}

async fn listing(inner: &Arc<Inner>) -> Result<Arc<DocumentList>, MobileError> {
    let held = inner.surfaces().library.list.clone();
    if let Some(list) = held {
        return Ok(list);
    }
    let list = documents(inner)?.list()?;
    let watch = list.watch(LibrarySink::of(inner)).await?;
    let mut surfaces = inner.surfaces();
    surfaces.library.list = Some(Arc::clone(&list));
    let old = surfaces.library.list_watch.replace(watch);
    drop(surfaces);
    if let Some(old) = old {
        old.cancel();
    }
    Ok(list)
}

// Why: a cursor asks for the next page; otherwise the folder and the query
// are moved to, and a list already there is read again (pull to refresh).
async fn list(
    inner: &Arc<Inner>,
    folder: Option<DocumentFolderId>,
    query: String,
    more: bool,
) -> Result<(), MobileError> {
    let list = listing(inner).await?;
    if more {
        return list.next_page().await;
    }
    let query = (!query.is_empty()).then_some(query);
    let new_folder = list.state().folder != folder;
    if new_folder {
        list.open_folder(folder).await?;
    }
    let new_query = list.state().query != query;
    if new_query {
        list.search(query).await?;
    }
    if new_folder || new_query {
        Ok(())
    } else {
        list.refresh().await
    }
}

async fn open(inner: &Arc<Inner>, id: DocumentId) -> Result<(), MobileError> {
    let view = documents(inner)?.open(id)?;
    let watch = view.watch(LibrarySink::of(inner)).await?;
    let old = {
        let mut surfaces = inner.surfaces();
        surfaces.library.view = Some(Arc::clone(&view));
        surfaces.library.view_watch.replace(watch)
    };
    if let Some(old) = old {
        old.cancel();
    }
    view.refresh().await
}

async fn reply(
    inner: &Arc<Inner>,
    id: &DocumentId,
    parent: Option<DocumentCommentId>,
    body: String,
) -> Result<(), MobileError> {
    let held = inner.surfaces().library.view.clone();
    let refused = match held.filter(|view| &view.state().id == id) {
        None => Some(error_words(&MobileError::NotFound)),
        Some(view) => {
            let request = CommentRequest {
                body,
                anchor: None,
                parent_id: parent,
                mention_options: Vec::new(),
            };
            match view.comment(request).await {
                Ok(()) => view.state().comment_fault.as_ref().map(fault_words),
                Err(error) => Some(error_words(&error)),
            }
        },
    };
    answer(inner, LibraryUpdate::Replied(refused));
    Ok(())
}
