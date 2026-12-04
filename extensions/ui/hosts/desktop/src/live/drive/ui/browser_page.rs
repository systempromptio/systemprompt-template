//! The Drive browser's page built from the section: the path to the folder
//! shown, the order, the selection, the sheet open over the list, the
//! uploads, what the last change told and the sync's figures, around the
//! rows `browser_rows` builds. The page's state comes from the section's own
//! read alone.

use chrono::Utc;
use systemprompt_ui_sections::drive::model::{DriveScope, SortKey};
use systemprompt_ui_sections::drive::{
    DriveProblem as Problem, DriveSheet, DriveState as Section, NameAsk, UploadStage,
};
use systemprompt_ui_sections::scheduled::InstanceFault;
use systemprompt_ui_views::components::locale::{Catalogue, Locale};
use systemprompt_ui_views::drive::browser::{
    BrowserItem, BrowserNotice, BrowserOpen, BrowserPage, BrowserScope, BrowserSort, BrowserUpload,
    Editing, Owner, UploadState,
};
use systemprompt_ui_views::drive::{Crumb, DriveRead};
use systemprompt_ui_views::transcript::RowRef;

use super::super::super::LiveApp;
use super::super::super::destinations::drive_folder::{progress, sync_folder};
use super::browser_rows::rows;

// Why: only the section's own read says how the list stands: rows not read
// yet are loading, a read refused with nothing to show is the page, and a
// refusal over rows already shown leaves them standing. A failure of any
// other change never reaches here.
fn read(s: &Section, empty: bool) -> DriveRead {
    match (s.failed, &s.entries) {
        (Some(Problem::Instance(InstanceFault::Forbidden | InstanceFault::Policy)), _) if empty => {
            DriveRead::Denied { rule: None }
        },
        (Some(problem), _) if empty => DriveRead::Failed {
            cause: problem.text(s.locale),
        },
        (_, None) => DriveRead::Loading,
        _ => DriveRead::Ready,
    }
}

fn scope(s: &Section) -> BrowserScope {
    if let Some(open) = s.trail.last() {
        return BrowserScope::Folder {
            id: open.id.clone(),
            name: open.name.clone(),
        };
    }
    match s.scope {
        DriveScope::Mine => BrowserScope::Mine,
        DriveScope::Shared => BrowserScope::Shared,
        DriveScope::Recent => BrowserScope::Recent,
    }
}

const fn sort(key: SortKey) -> BrowserSort {
    match key {
        SortKey::Modified => BrowserSort::Updated,
        SortKey::Name => BrowserSort::Name,
        SortKey::Kind => BrowserSort::Type,
    }
}

fn upload(upload: &systemprompt_ui_sections::drive::Upload, locale: Locale) -> BrowserUpload {
    #[expect(
        clippy::cast_precision_loss,
        reason = "a share of a file's bytes, drawn as a bar"
    )]
    let fraction = if upload.total == 0 {
        0.0
    } else {
        upload.sent as f32 / upload.total as f32
    };
    let state = match upload.stage {
        UploadStage::Sending => UploadState::Sending { fraction },
        UploadStage::Done => UploadState::Done,
        UploadStage::Failed(problem) => UploadState::Failed {
            cause: problem.text(locale),
        },
        UploadStage::Cancelled => UploadState::Failed {
            cause: String::new(),
        },
    };
    BrowserUpload {
        id: RowRef(upload.ticket.number().to_string()),
        name: upload.name.clone(),
        state,
    }
}

// Why: documents moved to the trash keep the way back while any of them
// can still come back; otherwise the last change that did not hold says
// why in the section's words.
fn notice(s: &Section) -> Option<BrowserNotice> {
    if let Some(trashed) = &s.trashed {
        return Some(BrowserNotice::Trashed {
            items: trashed.ids.clone(),
            name: trashed.name.clone(),
            skipped: 0,
        });
    }
    s.notice.map(|n| BrowserNotice::Told {
        title: n.title.words().text(s.locale).to_owned(),
        cause: n.problem.text(s.locale),
    })
}

fn editing(s: &Section) -> Editing {
    match &s.sheet {
        DriveSheet::Name(form) => match &form.ask {
            NameAsk::Rename(target) => Editing::Rename(target.id().clone()),
            NameAsk::NewFolder | NameAsk::NewDocument(_) => Editing::Idle,
        },
        _ => Editing::Idle,
    }
}

fn owners(items: &[BrowserItem]) -> Vec<String> {
    let mut names: Vec<String> = items
        .iter()
        .filter_map(|i| match &i.owner {
            Owner::Person(name) => Some(name.clone()),
            Owner::Me | Owner::Unknown => None,
        })
        .collect();
    names.sort();
    names.dedup();
    names
}

#[must_use]
pub(crate) fn page(app: &LiveApp, width: f32) -> BrowserPage {
    let s = &app.drive.section;
    let items = rows(app, Utc::now());
    let mut page = BrowserPage::new(read(s, items.is_empty()), width);
    page.locale = app.locale;
    page.scope = scope(s);
    page.layout = match s.layout {
        systemprompt_ui_sections::drive::Layout::List => {
            systemprompt_ui_views::drive::browser::BrowserLayout::List
        },
        systemprompt_ui_sections::drive::Layout::Grid => {
            systemprompt_ui_views::drive::browser::BrowserLayout::Grid
        },
    };
    page.sort = sort(s.order.key);
    page.descending = s.order.descending;
    page.filters = app.drive.ui.browser.filters.clone();
    page.open = BrowserOpen {
        filters: s.filters_open,
        sort: matches!(s.sheet, DriveSheet::Sort),
        new: matches!(s.sheet, DriveSheet::Create),
    };
    page.selected = s.selected.clone().unwrap_or_default();
    page.menu = match &s.sheet {
        DriveSheet::Menu(id) => Some(id.clone()),
        _ => None,
    };
    page.editing = editing(s);
    page.notice = notice(s);
    if let Some((_, problem)) = app.drive.ui.edit.unsaved {
        page.notice = Some(BrowserNotice::Unsaved {
            cause: problem.text(s.locale),
        });
    }
    page.owners = owners(&items);
    page.items = items;
    page.path = s
        .trail
        .iter()
        .map(|c| Crumb {
            id: c.id.clone(),
            name: c.name.clone(),
        })
        .collect();
    page.more = s.more;
    page.uploads = s.uploads.iter().map(|u| upload(u, s.locale)).collect();
    page.sync.progress = progress(&app.drive.sync);
    page.sync.folder = sync_folder(app.drive.folder, app.drive.sync.root.as_deref());
    page.sync.issues_open = app.drive.issues_open;
    page
}
