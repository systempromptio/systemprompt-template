//! The phone Library: the Drive in one column over core's client types.
//!
//! A press queues a [`LibraryIntent`]; the client answers through the
//! `library_*` methods with the Drive's own readings and decoded pixels.

use systemprompt_identifiers::{ContextId, DocumentCommentId, DocumentFolderId, DocumentId};
use systemprompt_models::documents::client::{
    DriveAccess, DriveComments, DriveDetail, DriveDocument, DriveFolder, DriveListing, DriveScope,
    ThumbnailKind, ThumbnailSize,
};
use systemprompt_ui_components::theme::rune::{Pixels, TextEdit};

use super::PhoneState;

/// Which part of the Drive the list shows.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum LibraryScope {
    #[default]
    Recent,
    Mine,
    Shared,
    Chat(ContextId),
}

impl LibraryScope {
    #[must_use]
    pub fn drive(&self) -> DriveScope {
        match self {
            Self::Recent => DriveScope::Recent,
            Self::Mine => DriveScope::Mine,
            Self::Shared => DriveScope::Shared,
            Self::Chat(id) => DriveScope::Context(id.clone()),
        }
    }
}

/// What a press in the Library asks the client to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LibraryIntent {
    List {
        scope: DriveScope,
        folder: Option<DocumentFolderId>,
        query: String,
        cursor: Option<String>,
    },
    Thumbnail {
        id: DocumentId,
        size: ThumbnailSize,
    },
    Open(DocumentId),
    Page {
        id: DocumentId,
        page: usize,
    },
    Reply {
        id: DocumentId,
        parent: Option<DocumentCommentId>,
        body: String,
    },
    Share(DocumentId),
    CopyLink(DocumentId),
    Upload {
        folder: Option<DocumentFolderId>,
    },
}

/// A document's picture in the list: its kind's glyph until a picture comes.
#[derive(Clone, Default)]
pub struct Thumb {
    pub kind: Option<ThumbnailKind>,
    pub image: Option<Pixels>,
    pub answered: bool,
}

impl std::fmt::Debug for Thumb {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Thumb({:?}, {})", self.kind, self.answered)
    }
}

/// Where a list or a pane stands.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Load {
    #[default]
    Loading,
    Ready,
    Failed(String),
}

/// The reader's three panes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ReaderPane {
    #[default]
    Read,
    Comments,
    Share,
}

/// What the reader draws of the document itself.
#[derive(Clone, Default)]
pub enum ReaderBody {
    #[default]
    Loading,
    Text(Vec<String>),
    Image(Pixels),
    Pdf {
        pages: usize,
        page: usize,
        shown: Option<Pixels>,
    },
    Unreadable,
    Failed(String),
}

impl std::fmt::Debug for ReaderBody {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Text(lines) => write!(f, "Text({})", lines.len()),
            Self::Pdf { pages, page, .. } => write!(f, "Pdf({page}/{pages})"),
            Self::Failed(why) => write!(f, "Failed({why})"),
            Self::Loading | Self::Image(_) | Self::Unreadable => f.write_str("Body"),
        }
    }
}

/// One open document.
#[derive(Debug, Default)]
pub struct Reader {
    pub id: Option<DocumentId>,
    pub detail: Option<DriveDetail>,
    pub body: ReaderBody,
    pub pane: ReaderPane,
    pub comments: DriveComments,
    pub comments_load: Load,
    pub replying_to: Option<DocumentCommentId>,
    pub reply: TextEdit,
    pub sending: bool,
    pub access: Option<DriveAccess>,
    pub share_load: Load,
    pub copied: bool,
}

/// The Library's whole state.
#[derive(Debug, Default)]
pub struct LibraryState {
    pub scope: LibraryScope,
    // Why: the chat the Library was opened from, which adds its scope.
    pub chat: Option<ContextId>,
    pub query: TextEdit,
    pub load: Load,
    pub folders: Vec<DriveFolder>,
    pub documents: Vec<(DriveDocument, Thumb)>,
    // Why: the folders opened, the last the one shown.
    pub trail: Vec<DriveFolder>,
    pub cursor: Option<String>,
    pub uploading: Option<String>,
    pub reader: Reader,
    // Why: intents not yet handed to the client.
    pub outbox: Vec<LibraryIntent>,
}

impl LibraryState {
    pub(crate) fn list(&self, cursor: Option<String>) -> LibraryIntent {
        LibraryIntent::List {
            scope: self.scope.drive(),
            folder: self.trail.last().map(|folder| folder.id.clone()),
            query: self.query.text.trim().to_owned(),
            cursor,
        }
    }
}
// Why: core sends the original picture (no image crate); the phone scales it.
#[must_use]
pub fn scaled(width: u32, height: u32, rgba: &[u8], size: ThumbnailSize) -> Option<Pixels> {
    let row = usize::try_from(width).ok()?.checked_mul(4)?;
    if width == 0 || height == 0 || rgba.len() != row.checked_mul(usize::try_from(height).ok()?)? {
        return None;
    }
    let fit = size.fit(width, height);
    let mut out = Vec::with_capacity(usize::try_from(fit.width * fit.height * 4).ok()?);
    for y in 0..fit.height {
        let from_y =
            usize::try_from(u64::from(y) * u64::from(height) / u64::from(fit.height)).ok()?;
        for x in 0..fit.width {
            let from_x =
                usize::try_from(u64::from(x) * u64::from(width) / u64::from(fit.width)).ok()?;
            let at = from_y * row + from_x * 4;
            out.extend_from_slice(rgba.get(at..at + 4)?);
        }
    }
    let pixels = Pixels::new();
    pixels.set(fit.width, fit.height, out);
    Some(pixels)
}

impl PhoneState {
    // Why: the live client has no call for uploads, links, access or a scope
    // past the caller's own; a phone without one (a preview) offers them all.
    pub(crate) const fn library_offers_all(&self) -> bool {
        self.client.is_none()
    }

    // Why: the client's answer to a `LibraryIntent::List`: a first page
    // replaces the list, a later page (a cursor was sent) extends it, and
    // every new document asks for its picture.
    pub fn library_listed(&mut self, listing: Result<DriveListing, String>, extends: bool) {
        let listing = match listing {
            Ok(listing) => listing,
            // Why: a failed read puts back the rows already shown, saying why.
            Err(why) if !self.library.documents.is_empty() || !self.library.folders.is_empty() => {
                self.library.load = Load::Ready;
                self.announcements.push(why.clone());
                self.notice = Some(why);
                return;
            },
            Err(why) => {
                self.library.load = Load::Failed(why);
                return;
            },
        };
        let lib = &mut self.library;
        if !extends {
            lib.folders.clear();
            lib.documents.clear();
        }
        lib.folders.extend(listing.folders);
        for document in listing.documents {
            lib.outbox.push(LibraryIntent::Thumbnail {
                id: document.id.clone(),
                size: ThumbnailSize::Small,
            });
            lib.documents.push((document, Thumb::default()));
        }
        lib.cursor = listing.next_cursor;
        lib.load = Load::Ready;
    }
    // Why: a picture the client decoded, or none (a placeholder): its kind.
    pub fn library_thumbnail(&mut self, id: &DocumentId, picture: Option<(u32, u32, Vec<u8>)>) {
        let Some((document, thumb)) = self.library.documents.iter_mut().find(|(d, _)| &d.id == id)
        else {
            return;
        };
        *thumb = Thumb {
            kind: Some(ThumbnailKind::from_mime(&document.mime_type)),
            image: picture.and_then(|(w, h, rgba)| scaled(w, h, &rgba, ThumbnailSize::Small)),
            answered: true,
        };
    }

    pub fn library_opened(&mut self, detail: DriveDetail, body: ReaderBody) {
        let reader = &mut self.library.reader;
        if reader.id.as_ref() == Some(&detail.document.id) {
            reader.detail = Some(detail);
            reader.body = body;
        }
    }

    pub fn library_page(&mut self, page: usize, picture: Option<Pixels>) {
        if let ReaderBody::Pdf {
            page: at, shown, ..
        } = &mut self.library.reader.body
            && *at == page
        {
            *shown = picture;
        }
    }

    pub fn library_comments(&mut self, comments: Result<DriveComments, String>) {
        let reader = &mut self.library.reader;
        match comments {
            Ok(comments) => {
                reader.comments = comments;
                reader.comments_load = Load::Ready;
            },
            Err(why) => reader.comments_load = Load::Failed(why),
        }
    }

    // Why: a reply taken clears the box; one refused keeps the draft.
    pub fn library_replied(&mut self, refused: Option<String>) {
        let reader = &mut self.library.reader;
        reader.sending = false;
        match refused {
            None => {
                reader.reply = TextEdit::new("");
                reader.replying_to = None;
            },
            Some(why) => reader.comments_load = Load::Failed(why),
        }
    }

    pub fn library_access(&mut self, access: Result<DriveAccess, String>) {
        let reader = &mut self.library.reader;
        reader.share_load = access
            .as_ref()
            .map_or_else(|why| Load::Failed(why.clone()), |_| Load::Ready);
        reader.access = access.ok();
    }
}
