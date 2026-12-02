//! The Library's answers into its state: the listing, the open document with
//! its comments, a reply, and the requests the phone's client has no call for.

use systemprompt_mobile::{DocumentListSnapshot, DocumentSnapshot, FeaturePhase};
use systemprompt_models::documents::client::{DriveComments, DriveListing};

use super::fault_words;
use crate::live::{LibraryUnoffered, LibraryUpdate};
use crate::state::PhoneState;
use crate::state::library::ReaderBody;
use crate::view::library_not_offered;

pub(super) fn apply(s: &mut PhoneState, update: LibraryUpdate) {
    match update {
        LibraryUpdate::Listed(snapshot) => listed(s, *snapshot),
        LibraryUpdate::ListFailed(why) => s.library_listed(Err(why), false),
        LibraryUpdate::Opened(snapshot) => opened(s, *snapshot),
        LibraryUpdate::OpenFailed(why) => s.library.reader.body = ReaderBody::Failed(why),
        LibraryUpdate::Replied(refused) => s.library_replied(refused),
        LibraryUpdate::Unoffered(what) => unoffered(s, what),
    }
}

fn tell(s: &mut PhoneState, words: String) {
    s.announcements.push(words.clone());
    s.notice = Some(words);
}

fn listed(s: &mut PhoneState, snapshot: DocumentListSnapshot) {
    match &snapshot.phase {
        FeaturePhase::Loading | FeaturePhase::Waiting => return,
        FeaturePhase::Error { fault } => {
            s.library_listed(Err(fault_words(fault)), false);
            return;
        },
        FeaturePhase::Stale { fault, .. } => tell(s, fault_words(fault)),
        FeaturePhase::Empty | FeaturePhase::Content => {},
    }
    // Why: the slice keeps its own place; the cursor only says more exist.
    let next_cursor = snapshot
        .has_next_page
        .then(|| snapshot.documents.len().to_string());
    let listing = DriveListing {
        folders: snapshot.folders,
        documents: snapshot.documents,
        next_cursor,
    };
    s.library_listed(Ok(listing), false);
}

fn opened(s: &mut PhoneState, snapshot: DocumentSnapshot) {
    if s.library.reader.id.as_ref() != Some(&snapshot.id) {
        return;
    }
    let failed = match &snapshot.phase {
        FeaturePhase::Error { fault } => Some(fault_words(fault)),
        _ => None,
    };
    let Some(detail) = snapshot.detail else {
        if let Some(why) = failed {
            s.library_comments(Err(why.clone()));
            s.library.reader.body = ReaderBody::Failed(why);
        }
        return;
    };
    let body = match (snapshot.body, snapshot.body_fault) {
        (_, Some(fault)) => ReaderBody::Failed(fault_words(&fault)),
        (Some(body), None) => {
            let lines: Vec<String> = body
                .nodes
                .into_iter()
                .map(|node| node.text.trim().to_owned())
                .filter(|text| !text.is_empty())
                .collect();
            if lines.is_empty() {
                ReaderBody::Unreadable
            } else {
                ReaderBody::Text(lines)
            }
        },
        (None, None) if matches!(snapshot.phase, FeaturePhase::Loading) => ReaderBody::Loading,
        (None, None) => ReaderBody::Unreadable,
    };
    s.library_opened(detail, body);
    s.library_comments(Ok(DriveComments {
        comments: snapshot.comments,
    }));
}

fn unoffered(s: &mut PhoneState, what: LibraryUnoffered) {
    let words = library_not_offered(s).to_owned();
    match what {
        LibraryUnoffered::Scope => {
            s.library.folders.clear();
            s.library.documents.clear();
            s.library_listed(Err(words), false);
        },
        LibraryUnoffered::Thumbnail(id) => s.library_thumbnail(&id, None),
        LibraryUnoffered::Page(page) => s.library_page(page, None),
        LibraryUnoffered::Share => s.library_access(Err(words)),
        LibraryUnoffered::CopyLink | LibraryUnoffered::Upload => tell(s, words),
    }
}
