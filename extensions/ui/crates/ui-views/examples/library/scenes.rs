//! The example's state and one named scene per state of the Drive and
//! Brain pages.

use systemprompt_screens::brain::{Availability, BrainFailure, Decision, DecisionOutcome, Load};
use systemprompt_ui_views::brain::{BrainLink, BrainPage};
use systemprompt_ui_views::components::drawer::DrawerState;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::drive::{DrivePage, DriveRead, PreviewBody, SyncProgress};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::frame::work::ColumnDrag;
use systemprompt_ui_views::transcript::RowRef;

use crate::fixture;
use crate::frame_state::{CLASS, FrameDemo};

// Why: the example draws one page at a time in the main area.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum LibraryPage {
    Drive,
    Brain,
}

pub(crate) struct LibraryDemo {
    pub(crate) page: LibraryPage,
    pub(crate) drive: DrivePage,
    pub(crate) drive_search: TextEdit,
    pub(crate) brain: BrainPage,
    pub(crate) brain_search: TextEdit,
    pub(crate) drawer: DrawerState,
    pub(crate) pane: bool,
    pub(crate) columns: ColumnDrag,
    pub(crate) frame: FrameDemo,
}

impl Default for LibraryDemo {
    fn default() -> Self {
        Self {
            page: LibraryPage::Drive,
            drive: fixture::drive(DriveRead::Ready),
            drive_search: TextEdit::default(),
            brain: fixture::brain(Load::Ready(fixture::facts())),
            brain_search: TextEdit::default(),
            drawer: DrawerState::default(),
            pane: false,
            columns: ColumnDrag::default(),
            frame: FrameDemo::default(),
        }
    }
}

// Why: at Wide the open document stands beside the tree in the frame's
// working pane, so a ready Drive opens its first document there.
fn wide() -> bool {
    CLASS.get().is_some_and(|c| *c == SizeClass::Wide)
}

fn drive(s: &mut LibraryDemo, read: DriveRead) {
    s.page = LibraryPage::Drive;
    s.drive = fixture::drive(read);
}

// Why: a Drive with its tree in view; at Wide its first document stands open.
fn tree(s: &mut LibraryDemo, read: DriveRead) {
    drive(s, read);
    if wide() {
        s.drive.selected = Some(RowRef("msa".to_owned()));
        s.drive.preview = Some(fixture::preview("msa", fixture::markdown()));
        s.pane = true;
    }
}

fn preview(s: &mut LibraryDemo, id: &str, body: PreviewBody) {
    drive(s, DriveRead::Ready);
    s.drive.selected = Some(RowRef(id.to_owned()));
    s.drive.preview = Some(fixture::preview(id, body));
    s.pane = true;
}

fn brain(s: &mut LibraryDemo, facts: Load<Vec<systemprompt_ui_views::brain::FactRow>>) {
    s.page = LibraryPage::Brain;
    s.brain = fixture::brain(facts);
}

fn gate(s: &mut LibraryDemo, availability: Availability) {
    brain(s, Load::Idle);
    s.brain.availability = availability;
}

type Scene = (&'static str, fn(&mut LibraryDemo));

pub(crate) const SCENES: &[Scene] = &[
    ("drive-ready", |s| tree(s, DriveRead::Ready)),
    ("drive-loading", |s| drive(s, DriveRead::Loading)),
    ("drive-empty", |s| {
        drive(s, DriveRead::Ready);
        s.drive.entries.clear();
    }),
    ("drive-no-matches", |s| {
        drive(s, DriveRead::Ready);
        s.drive.entries.clear();
        s.drive.searching = true;
        s.drive_search = TextEdit::new("quarterly forecast");
    }),
    ("drive-failed", |s| {
        drive(
            s,
            DriveRead::Failed {
                cause: "The instance did not answer".to_owned(),
            },
        );
    }),
    ("drive-offline", |s| {
        drive(s, DriveRead::Offline { saved: None });
        s.drive.entries.clear();
    }),
    ("drive-stale", |s| {
        tree(
            s,
            DriveRead::Offline {
                saved: Some("today at 08:40".to_owned()),
            },
        );
        s.drive.sync = SyncProgress::default();
    }),
    ("drive-denied", |s| {
        drive(
            s,
            DriveRead::Denied {
                rule: Some("drive.read: deny on unmanaged devices".to_owned()),
            },
        );
    }),
    ("drive-partial", |s| {
        tree(s, DriveRead::Ready);
        s.drive.more = true;
        s.drive.sync = SyncProgress::default();
    }),
    ("drive-sync-counting", |s| {
        tree(s, DriveRead::Ready);
        s.drive.sync.items_total = None;
        s.drive.sync.bytes_total = None;
        s.drive.sync.conflicts.clear();
        s.drive.sync.failures.clear();
    }),
    ("drive-preview", |s| preview(s, "msa", fixture::markdown())),
    ("drive-preview-loading", |s| {
        preview(s, "msa", PreviewBody::Loading);
    }),
    ("drive-preview-none", |s| {
        preview(s, "logo", PreviewBody::None);
    }),
    ("brain-ready", |s| brain(s, Load::Ready(fixture::facts()))),
    ("brain-loading", |s| gate(s, Availability::Checking)),
    ("brain-withheld", |s| gate(s, Availability::Withheld)),
    ("brain-detached", |s| gate(s, Availability::Detached)),
    ("brain-disabled", |s| gate(s, Availability::Disabled)),
    ("brain-facts-loading", |s| brain(s, Load::Loading)),
    ("brain-empty", |s| {
        brain(s, Load::Ready(Vec::new()));
        s.brain.queue.cards = Load::Ready(Vec::new());
        for chip in &mut s.brain.filters {
            chip.on = false;
        }
    }),
    ("brain-failed", |s| {
        brain(s, Load::Failed(BrainFailure::Unreachable));
    }),
    ("brain-offline", |s| {
        brain(s, Load::Failed(BrainFailure::Unreachable));
        s.brain.queue.cards = Load::Ready(Vec::new());
        s.brain.link = BrainLink::Offline { saved: None };
    }),
    ("brain-stale", |s| {
        brain(s, Load::Ready(fixture::facts()));
        s.brain.link = BrainLink::Offline {
            saved: Some("today at 08:40".to_owned()),
        };
    }),
    ("brain-denied", |s| {
        brain(s, Load::Failed(BrainFailure::Forbidden));
        s.brain.queue.cards = Load::Ready(Vec::new());
    }),
    ("brain-partial", |s| {
        brain(s, Load::Ready(fixture::facts()));
        s.brain.more = true;
        s.brain.queue.cards = Load::Ready(Vec::new());
    }),
    ("brain-deciding", |s| {
        brain(s, Load::Ready(fixture::facts()));
        s.brain.queue.pending = Some((RowRef("p1".to_owned()), Decision::Approve));
    }),
    ("brain-refused", |s| {
        brain(s, Load::Ready(fixture::facts()));
        s.brain.queue.outcome = Some((
            RowRef("p1".to_owned()),
            DecisionOutcome::Failed(Decision::Approve, BrainFailure::Conflict),
        ));
    }),
    ("brain-fact", |s| {
        brain(s, Load::Ready(fixture::facts()));
        s.brain.selected = Some(RowRef("f1".to_owned()));
        s.brain.open = Some(fixture::fact_open("f1", Load::Ready(fixture::fact_body())));
        s.pane = true;
    }),
];
