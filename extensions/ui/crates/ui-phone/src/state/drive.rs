//! The phone as the Drive's host.
//!
//! It lends the section's state and carries each request out over the client's
//! documents, on the device (a file picked to upload, text copied), or refuses
//! it with what this host cannot serve.
//!
//! The route stack follows the section's page: the list is the root and an
//! open document is pushed over it. Back is the section's first: it closes
//! what is open over the page, leaves a document, then goes up a folder.

use systemprompt_ui_components::theme::rune::Tx;
use systemprompt_ui_sections::drive::model::{DocKind, Reading};
use systemprompt_ui_sections::drive::{
    DriveAnswer, DriveAsked, DriveCapability, DriveIntent, DrivePage, DrivePort, DriveProblem,
    DriveRequest, DriveState, answer, dispatch, enter,
};
use systemprompt_ui_sections::row::RowRef;

use super::{Intent, PhoneState};
use crate::live::drive::DriveCall;
use crate::platform::HapticKind;
use crate::route::Screen;

/// A file the device's picker handed back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PickedFile {
    pub name: String,
    pub mime: String,
    pub bytes: Vec<u8>,
}

// Why: the folder a file being picked on the device will be uploaded to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Picking {
    parent: Option<RowRef>,
}

// Why: the pause after the last key before the typed search is asked of
// the instance, in the seconds the frame clock counts.
const SEARCH_SETTLE: f64 = 0.35;

// Why: the search text last seen changing, and the frame clock then.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Typed {
    text: String,
    since: f64,
}

fn refuse(s: &mut PhoneState, asked: DriveAsked, problem: DriveProblem) {
    s.platform.haptic(HapticKind::Refused);
    answer(s, DriveAnswer::Refused { asked, problem });
}

const fn withheld(capability: DriveCapability) -> DriveProblem {
    DriveProblem::Withheld { capability }
}

fn call(s: &mut PhoneState, call: DriveCall) {
    s.send(Intent::Drive(Box::new(call)));
}

// Why: a rendered page needs the host's web pane. Without one a Word
// document is read as the Markdown the instance converts it to, and any
// other office document is refused with what is missing.
fn body(s: &mut PhoneState, id: RowRef, kind: DocKind, revision: Option<RowRef>) {
    let paged = kind.reading() == Reading::Page;
    if !paged || s.platform.shows_pages() {
        call(s, DriveCall::Ask(DriveRequest::Body { id, kind, revision }));
    } else if kind == DocKind::Word {
        call(s, DriveCall::Converted { id, revision });
    } else {
        refuse(s, DriveAsked::Body, withheld(DriveCapability::PageView));
    }
}

impl DrivePort for PhoneState {
    fn drive(&mut self) -> &mut DriveState {
        &mut self.drive
    }

    fn request(&mut self, request: DriveRequest) {
        match request {
            DriveRequest::Upload { parent } => {
                if self.platform.pick_file() {
                    self.drive_picking = Some(Picking { parent });
                } else {
                    refuse(
                        self,
                        DriveAsked::Upload(None),
                        withheld(DriveCapability::Upload),
                    );
                }
            },
            DriveRequest::UploadFiles { .. } => {
                refuse(
                    self,
                    DriveAsked::Upload(None),
                    withheld(DriveCapability::Upload),
                );
            },
            DriveRequest::RetryUpload(ticket) => {
                refuse(
                    self,
                    DriveAsked::Upload(Some(ticket)),
                    withheld(DriveCapability::Upload),
                );
            },
            DriveRequest::CancelUpload(ticket) => {
                refuse(
                    self,
                    DriveAsked::UploadCancel(ticket),
                    withheld(DriveCapability::Upload),
                );
            },
            DriveRequest::Download(_) => {
                refuse(
                    self,
                    DriveAsked::Download,
                    withheld(DriveCapability::Download),
                );
            },
            DriveRequest::CopyLink(_) => {
                refuse(
                    self,
                    DriveAsked::CopyText,
                    withheld(DriveCapability::Clipboard),
                );
            },
            DriveRequest::CopyText(text) => {
                if !self.platform.copy_text(&text) {
                    refuse(
                        self,
                        DriveAsked::CopyText,
                        withheld(DriveCapability::Clipboard),
                    );
                }
            },
            DriveRequest::Body { id, kind, revision } => body(self, id, kind, revision),
            DriveRequest::Reply { .. } => {
                refuse(self, DriveAsked::Reply, withheld(DriveCapability::Comments));
            },
            request => call(self, DriveCall::Ask(request)),
        }
    }
}

impl PhoneState {
    pub fn drive_intent(&mut self, intent: DriveIntent) {
        dispatch(self, intent);
        self.follow_drive_page();
    }

    // Why: the destination chosen: the list, read again.
    pub(crate) fn enter_drive(&mut self) {
        let locale = self.locale;
        enter(self, locale);
    }

    // Why: the poll's turn for the Drive's search: the rows held narrow as
    // each key lands, and once the typing has paused the search is asked of
    // the instance. True when it was asked.
    pub(super) fn follow_drive_search(&mut self, tx: &mut Tx) -> bool {
        let listing = self.routes.top() == &Screen::Documents && self.drive.page == DrivePage::List;
        if !listing || !self.drive.search_due() {
            self.drive_typed = None;
            return false;
        }
        let text = self.drive.search.text.trim().to_owned();
        let now = tx.clock();
        let since = match &self.drive_typed {
            Some(typed) if typed.text == text => typed.since,
            _ => {
                self.drive_typed = Some(Typed { text, since: now });
                now
            },
        };
        if now - since < SEARCH_SETTLE {
            tx.wake_at(since + SEARCH_SETTLE);
            return false;
        }
        self.drive_typed = None;
        self.drive_intent(DriveIntent::Search);
        true
    }

    // Why: a document asked for by address opens when the list holds it.
    pub fn open_document(&mut self, id: String) {
        self.drive_intent(DriveIntent::Open(RowRef(id)));
    }

    // Why: what the device's picker answered: a file to upload to the
    // folder the pick was asked from, or nothing (the picker was closed).
    pub fn file_picked(&mut self, file: Option<PickedFile>) {
        let Some(picking) = self.drive_picking.take() else {
            return;
        };
        let Some(file) = file else {
            return;
        };
        let ticket = self.drive.ticket();
        let total = u64::try_from(file.bytes.len()).unwrap_or(u64::MAX);
        answer(
            self,
            DriveAnswer::Uploading {
                ticket,
                name: file.name.clone(),
                total,
            },
        );
        call(
            self,
            DriveCall::Upload {
                ticket,
                name: file.name,
                mime: file.mime,
                bytes: file.bytes,
                parent: picking.parent,
            },
        );
    }

    // Why: the rendered page the host's web pane shows, while the open
    // document reads as one.
    #[must_use]
    pub fn drive_page(&self) -> Option<&systemprompt_ui_sections::drive::model::RenderedPage> {
        match &self.drive.reader.as_ref()?.body {
            systemprompt_ui_sections::drive::DriveBody::Page(page) => Some(page),
            _ => None,
        }
    }

    // Why: back on the Drive is the section's: what is open over the page
    // closes, a document is left, a folder goes up. False at the top of
    // the list, or when the page on top is not the Drive's.
    pub(super) fn drive_back(&mut self) -> bool {
        let document = matches!(self.routes.top(), Screen::Document(_));
        let list = self.routes.depth() == 1 && self.routes.top() == &Screen::Documents;
        if !(document || list) || self.routes.root() != &Screen::Documents {
            return false;
        }
        let intent = if self.drive.sheet.is_open() {
            DriveIntent::CloseSheet
        } else if document {
            DriveIntent::Back
        } else if self.drive.is_selecting() {
            DriveIntent::ClearSelection
        } else if self.drive.trail.is_empty() {
            return false;
        } else {
            DriveIntent::Up
        };
        self.drive_intent(intent);
        true
    }

    // Why: the route stack made to show the section's page while the Drive
    // is the destination. True when it moved.
    fn follow_drive_page(&mut self) -> bool {
        let ours = matches!(self.routes.top(), Screen::Documents | Screen::Document(_));
        if !ours || self.routes.root() != &Screen::Documents {
            return false;
        }
        let want = match &self.drive.page {
            DrivePage::Document(at) => Some(Screen::Document(at.as_str().to_owned())),
            DrivePage::List => None,
        };
        let have = (self.routes.depth() > 1).then(|| self.routes.top().clone());
        if want == have {
            return false;
        }
        self.routes.reset(Screen::Documents);
        if let Some(page) = want {
            self.routes.push(page);
        }
        true
    }

    // Why: a public link is made as a path on the instance; what is copied
    // is its whole address.
    fn link_address(&self, path: String) -> String {
        let instance = self.preferences.instance.trim_end_matches('/');
        if path.starts_with('/') && instance.starts_with("http") {
            format!("{instance}{path}")
        } else {
            path
        }
    }

    // Why: an answer from the client goes to the section; a refusal is
    // felt, and the stack follows the page the answer left.
    pub(crate) fn heard_drive(&mut self, heard: DriveAnswer) {
        let heard = match heard {
            DriveAnswer::LinkMade(path) => DriveAnswer::LinkMade(self.link_address(path)),
            DriveAnswer::Refused { asked, problem } => {
                self.platform.haptic(HapticKind::Refused);
                DriveAnswer::Refused { asked, problem }
            },
            other => other,
        };
        answer(self, heard);
        self.follow_drive_page();
    }
}
