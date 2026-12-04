// The Drive's reducer under a recording port: every request the section
// hands its host is kept in order, and nothing is carried out.

mod answers;
mod arrange;
mod browse;
mod edits;
mod made;
mod reader;
mod reread;
mod share;
mod threads;
mod uploads;
mod words;

use systemprompt_ui_sections::drive::model::{Access, DocKind, Entry, EntryKind, Listing};
use systemprompt_ui_sections::drive::{
    DriveAnswer, DriveIntent, DrivePort, DriveRequest, DriveState, answer, dispatch,
};
use systemprompt_ui_sections::row::RowRef;

#[derive(Debug, Default)]
pub(crate) struct Fake {
    pub state: DriveState,
    pub asked: Vec<DriveRequest>,
}

impl DrivePort for Fake {
    fn drive(&mut self) -> &mut DriveState {
        &mut self.state
    }

    fn request(&mut self, request: DriveRequest) {
        self.asked.push(request);
    }
}

impl Fake {
    // A section whose first read answered with a folder and two documents.
    pub(crate) fn read() -> Self {
        let mut fake = Self::default();
        fake.hear(DriveAnswer::Listed {
            listing: Listing {
                entries: vec![
                    doc("notes", "Notes.md", DocKind::Markdown),
                    folder("plans", "Plans"),
                    doc("brief", "Brief.docx", DocKind::Word),
                ],
                more: false,
            },
            extends: false,
        });
        fake
    }

    pub(crate) fn press(&mut self, intent: DriveIntent) -> Vec<DriveRequest> {
        dispatch(self, intent);
        std::mem::take(&mut self.asked)
    }

    pub(crate) fn hear(&mut self, heard: DriveAnswer) -> Vec<DriveRequest> {
        answer(self, heard);
        std::mem::take(&mut self.asked)
    }

    pub(crate) fn names(&self) -> Vec<String> {
        self.state.shown().into_iter().map(|e| e.name).collect()
    }
}

pub(crate) fn at(id: &str) -> RowRef {
    RowRef(id.to_owned())
}

pub(crate) fn entry(id: &str, name: &str, kind: EntryKind) -> Entry {
    Entry {
        id: at(id),
        kind,
        name: name.to_owned(),
        owner: "Ada".to_owned(),
        modified: None,
        size: None,
        access: Access::Own,
    }
}

pub(crate) fn folder(id: &str, name: &str) -> Entry {
    entry(id, name, EntryKind::Folder)
}

pub(crate) fn doc(id: &str, name: &str, kind: DocKind) -> Entry {
    entry(id, name, EntryKind::Document(kind))
}

pub(crate) fn read_of(folder: Option<&str>, query: &str) -> DriveRequest {
    DriveRequest::Read {
        scope: systemprompt_ui_sections::drive::model::DriveScope::Recent,
        folder: folder.map(at),
        query: query.to_owned(),
    }
}
