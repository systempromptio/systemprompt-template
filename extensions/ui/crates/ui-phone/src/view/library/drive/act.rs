//! What a press in the Library changes at once, and the intent it queues.

use systemprompt_identifiers::{DocumentCommentId, DocumentId};
use systemprompt_models::documents::client::{DriveFolder, ThumbnailKind};
use systemprompt_ui_components::theme::rune::{Drag, Phase, TextEdit};

use crate::route::Screen;
use crate::state::PhoneState;
use crate::state::library::{LibraryIntent, LibraryScope, Load, Reader, ReaderBody, ReaderPane};

impl PhoneState {
    fn library_send(&mut self, intent: LibraryIntent) {
        self.library.outbox.push(intent);
    }

    fn library_list(&mut self) {
        self.library.load = Load::Loading;
        self.library.cursor = None;
        let intent = self.library.list(None);
        self.library_send(intent);
    }

    pub(super) fn library_scope(&mut self, index: usize) {
        let scope = match index {
            0 => LibraryScope::Recent,
            1 => LibraryScope::Mine,
            2 => LibraryScope::Shared,
            _ => match self.library.chat.clone() {
                Some(id) => LibraryScope::Chat(id),
                None => return,
            },
        };
        if scope != self.library.scope {
            self.library.scope = scope;
            self.library.trail.clear();
            self.library_list();
        }
    }

    // Why: the Documents page opens the Library over itself and lists it.
    pub(in crate::view::library) fn library_enter(&mut self) {
        self.routes.push(Screen::Library);
        self.library_list();
    }

    pub(super) fn library_refresh(&mut self) {
        self.library_list();
    }

    // Why: a pull past the threshold while the list sits at its top refreshes
    // on release, as a native list does.
    pub(super) fn library_pull(&mut self, drag: &Drag, threshold: f32) {
        if drag.phase == Phase::Up && drag.dy >= threshold && self.scrolled.get() < 1.0 {
            self.library_list();
        }
    }

    pub(super) fn library_more(&mut self) {
        if let Some(cursor) = self.library.cursor.clone() {
            let intent = self.library.list(Some(cursor));
            self.library_send(intent);
        }
    }

    pub(super) fn library_folder(&mut self, folder: DriveFolder) {
        self.library.trail.push(folder);
        self.library_list();
    }

    pub(super) fn library_folder_up(&mut self) {
        self.library.trail.pop();
        self.library_list();
    }

    pub(super) fn library_upload_press(&mut self) {
        let folder = self.library.trail.last().map(|folder| folder.id.clone());
        self.library_send(LibraryIntent::Upload { folder });
    }

    pub(super) fn library_open(&mut self, id: DocumentId, mime: &str) {
        let body = if ThumbnailKind::from_mime(mime) == ThumbnailKind::Pdf {
            ReaderBody::Pdf {
                pages: 0,
                page: 0,
                shown: None,
            }
        } else {
            ReaderBody::Loading
        };
        self.library.reader = Reader {
            id: Some(id.clone()),
            body,
            ..Reader::default()
        };
        self.routes.push(Screen::LibraryDocument(id.clone()));
        self.library_send(LibraryIntent::Open(id));
    }

    pub(super) fn library_pane(&mut self, index: usize) {
        let pane = match index {
            0 => ReaderPane::Read,
            1 => ReaderPane::Comments,
            _ => ReaderPane::Share,
        };
        let reader = &mut self.library.reader;
        reader.pane = pane;
        let Some(id) = reader.id.clone() else { return };
        if pane == ReaderPane::Share && reader.access.is_none() {
            reader.share_load = Load::Loading;
            self.library_send(LibraryIntent::Share(id));
        }
    }

    pub(super) fn library_turn(&mut self, forward: bool) {
        let reader = &mut self.library.reader;
        let Some(id) = reader.id.clone() else { return };
        let ReaderBody::Pdf { pages, page, shown } = &mut reader.body else {
            return;
        };
        let next = if forward {
            (*page + 1).min(pages.saturating_sub(1))
        } else {
            page.saturating_sub(1)
        };
        if next != *page {
            *page = next;
            *shown = None;
            self.library_send(LibraryIntent::Page { id, page: next });
        }
    }

    pub(super) fn library_reply_to(&mut self, parent: Option<DocumentCommentId>) {
        self.library.reader.replying_to = parent;
    }

    pub(super) fn library_send_reply(&mut self) {
        let reader = &mut self.library.reader;
        let body = reader.reply.text.trim().to_owned();
        let Some(id) = reader.id.clone() else { return };
        if body.is_empty() || reader.sending {
            return;
        }
        reader.sending = true;
        let parent = reader.replying_to.clone();
        self.library_send(LibraryIntent::Reply { id, parent, body });
    }

    pub(super) fn library_copy(&mut self) {
        if let Some(id) = self.library.reader.id.clone() {
            self.library.reader.copied = false;
            self.library_send(LibraryIntent::CopyLink(id));
        }
    }

    pub(super) fn library_clear_reply(&mut self) {
        self.library.reader.reply = TextEdit::new("");
        self.library.reader.replying_to = None;
    }
}
