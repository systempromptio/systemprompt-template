//! The Drive browser's verbs carried into the section: a press of the
//! browser becomes the section's intents, dispatched through the port that
//! carries their requests out. A document opened or made opens in the
//! window's workspace, a link is copied with the account's address, and a
//! new document or folder starts with the name the Drive gives one.

use systemprompt_identifiers::DocumentId;
use systemprompt_ui_screens::build::drive::web_link;
use systemprompt_ui_sections::drive::model::DocKind;
use systemprompt_ui_sections::drive::{
    DriveAnswer, DriveAsked, DriveIntent, DriveProblem, Ticket, answer, dispatch,
};
use systemprompt_ui_sections::scheduled::InstanceFault;
use systemprompt_ui_views::components::multiselect::Pick;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::drive::browser::{DocType, untitled};
use systemprompt_ui_views::frame::work::{WorkIntent, WorkSubject};
use systemprompt_ui_views::transcript::RowRef;

use super::super::super::{Effect, LiveApp, work};

pub(crate) use super::browser_page::page;

pub(super) fn go(app: &mut LiveApp, intents: impl IntoIterator<Item = DriveIntent>) {
    for intent in intents {
        dispatch(app, intent);
    }
}

pub(crate) fn copy_link(app: &mut LiveApp, row: &RowRef) {
    let (Ok(id), Some(account)) = (
        DocumentId::try_new(row.0.clone()),
        app.accounts.active_account(),
    ) else {
        return;
    };
    let link = web_link(&account.url, Some(&id));
    app.push(Effect::Copy(link));
}

pub(crate) fn open_document(app: &mut LiveApp, id: &str, title: &str) {
    let subject = WorkSubject::Document {
        id: id.to_owned(),
        title: title.to_owned(),
    };
    work::work(app, WorkIntent::Open(subject));
}

// Why: an upload's row is keyed by its ticket's number.
pub(super) fn ticket(app: &LiveApp, row: &RowRef) -> Option<Ticket> {
    app.drive
        .section
        .uploads
        .iter()
        .map(|u| u.ticket)
        .find(|t| t.number().to_string() == row.0)
}

// Why: a new document or folder is named as the Drive names one, so one
// press makes it; a document made opens and a folder made takes its name in
// its row.
pub(super) fn create(app: &mut LiveApp, kind: Option<DocKind>, shown: DocType) {
    let name = untitled(app.locale, shown);
    let ask = kind.map_or(DriveIntent::AskNewFolder, DriveIntent::AskNewDocument);
    dispatch(app, ask);
    app.drive.section.naming = TextEdit::new(name);
    dispatch(app, DriveIntent::SubmitName);
}

const fn kinds_of(shown: DocType) -> &'static [DocKind] {
    match shown {
        DocType::Document => &[DocKind::Word, DocKind::Text],
        DocType::Html => &[DocKind::Text],
        DocType::Sheet => &[DocKind::Sheet],
        DocType::Slides => &[DocKind::Slides],
        DocType::Pdf => &[DocKind::Pdf],
        DocType::Markdown => &[DocKind::Markdown],
        DocType::Image => &[DocKind::Image],
        DocType::Other => &[DocKind::Other],
        DocType::Folder => &[],
    }
}

// Why: the kit's filter controls write the browser's own picks; the section
// is told them as kinds and owners, and narrows its rows by them.
pub(super) fn refilter(app: &LiveApp) -> Vec<DriveIntent> {
    let picks = &app.drive.ui.browser.filters;
    let mut kinds: Vec<DocKind> = match &picks.types {
        Pick::All => Vec::new(),
        Pick::Some(values) => DocType::ALL
            .iter()
            .filter(|shown| values.iter().any(|v| v == shown.value()))
            .flat_map(|shown| kinds_of(*shown).iter().copied())
            .collect(),
    };
    kinds.sort();
    kinds.dedup();
    let owners = match &picks.owners {
        Pick::All => Vec::new(),
        Pick::Some(values) => values.clone(),
    };
    vec![DriveIntent::SetKinds(kinds), DriveIntent::SetOwners(owners)]
}

// Why: a save the system could not write where the person chose is told as
// the download's own notice, with its reason; a closed dialog is not one.
pub(crate) fn save_failed(app: &mut LiveApp) {
    refuse_download(app, DriveProblem::NotSaved);
}

// Why: a document the Drive has lost is said so, rather than a
// download that quietly gives nothing.
pub(crate) fn download_missing(app: &mut LiveApp) {
    refuse_download(app, DriveProblem::Instance(InstanceFault::Gone));
}

fn refuse_download(app: &mut LiveApp, problem: DriveProblem) {
    answer(
        app,
        DriveAnswer::Refused {
            asked: DriveAsked::Download,
            problem,
        },
    );
}
