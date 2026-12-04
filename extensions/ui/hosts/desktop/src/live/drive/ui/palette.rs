//! The open document's commands in the window's palette while it is in
//! front: the workspace's (Back, Share, Rename, Move and the panes), the
//! read or edit switch, and the workbook's or the deck's own while one is
//! open, each run as the intent its chord or control sends.

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::palette::PaletteEntry;
use systemprompt_ui_views::drive::live_page::live_bindings;
use systemprompt_ui_views::drive::share::share_bindings;
use systemprompt_ui_views::drive::workspace::{doc_mode_bindings, workspace_bindings};
use systemprompt_ui_views::frame::work::WorkSubject;
use systemprompt_ui_views::sheet::sheet_bindings;
use systemprompt_ui_views::slides::slides_bindings;
use systemprompt_ui_views::transcript::{Binding, Reach};

use super::super::super::destinations::drive::LABEL;
use super::super::super::{Effect, LiveApp, work};
use super::super::edit;
use super::super::sheet::sheet_intent;
use super::workspace::{DocFace, face};
use super::{desks, keys, share, workspace_intents};

const PREFIX: &str = "Drive:";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Family {
    Workspace,
    Mode,
    Sheet,
    Slides,
    Share,
    Live,
}

const FAMILIES: [Family; 6] = [
    Family::Workspace,
    Family::Mode,
    Family::Sheet,
    Family::Slides,
    Family::Share,
    Family::Live,
];

impl Family {
    const fn name(self) -> &'static str {
        match self {
            Self::Workspace => "workspace",
            Self::Mode => "mode",
            Self::Sheet => "sheet",
            Self::Slides => "slides",
            Self::Share => "share",
            Self::Live => "live",
        }
    }
}

fn titles<I: Clone>(table: &[Binding<I>]) -> Vec<(usize, &'static str)> {
    table
        .iter()
        .enumerate()
        .filter_map(|(i, b)| match b.reach {
            Reach::Palette(title) => b.intent(None).map(|_| (i, title)),
            Reach::Chord(_) => None,
        })
        .collect()
}

fn run_at<I: Clone, S>(state: &mut S, table: &[Binding<I>], at: usize, send: fn(&mut S, I)) {
    if let Some(intent) = table.get(at).and_then(|b| b.intent(None)) {
        send(state, intent);
    }
}

// Why: the document in front of the person, in the working pane or the
// centre; a document left in a background tab offers none of its commands.
fn in_front(app: &LiveApp) -> bool {
    app.drive.open.is_some()
        && (matches!(app.work.pane.current(), Some(WorkSubject::Document { .. }))
            || work::centre::document(app).is_some())
}

fn offered(app: &LiveApp, family: Family) -> bool {
    let live = app
        .drive
        .open
        .as_ref()
        .is_some_and(|o| face(app, &o.id) == DocFace::Live);
    match family {
        Family::Workspace => true,
        Family::Mode => !live && !desks::sheet_open(app) && !desks::deck_open(app),
        Family::Sheet => desks::sheet_open(app),
        Family::Slides => desks::deck_open(app),
        Family::Share => app.drive.ui.share.open,
        Family::Live => live,
    }
}

fn listed(family: Family, l: Locale) -> Vec<(usize, &'static str)> {
    match family {
        Family::Workspace => titles(&workspace_bindings(l)),
        Family::Mode => titles(&doc_mode_bindings(l)),
        Family::Sheet => titles(&sheet_bindings(l)),
        Family::Slides => titles(&slides_bindings(l)),
        Family::Share => titles(&share_bindings(l)),
        Family::Live => titles(&live_bindings(l)),
    }
}

#[must_use]
pub fn entries(app: &LiveApp) -> Vec<PaletteEntry> {
    if !in_front(app) {
        return Vec::new();
    }
    FAMILIES
        .into_iter()
        .filter(|family| offered(app, *family))
        .flat_map(|family| {
            listed(family, app.locale)
                .into_iter()
                .map(move |(i, title)| {
                    PaletteEntry::new(format!("{PREFIX}{}:{i}", family.name()), title, LABEL)
                })
        })
        .collect()
}

// Why: a chosen entry leaves focus where the palette was opened from; a
// rename the command started takes it, so the name is typed into its field
// and Return ends it.
fn focus_rename(app: &mut LiveApp) {
    let tab = app
        .drive
        .ui
        .desks
        .sheet
        .as_ref()
        .and_then(|d| d.state().renaming_tab());
    if let Some(i) = tab {
        app.push(Effect::FocusReason(format!("sheet-rename-{i}-input")));
    }
}

pub fn run(app: &mut LiveApp, id: &str) -> bool {
    let Some((name, at)) = id
        .strip_prefix(PREFIX)
        .and_then(|rest| rest.split_once(':'))
    else {
        return false;
    };
    let (Some(family), Ok(at)) = (
        FAMILIES.into_iter().find(|f| f.name() == name),
        at.parse::<usize>(),
    ) else {
        return true;
    };
    if !in_front(app) || !offered(app, family) {
        return true;
    }
    let l = app.locale;
    match family {
        Family::Workspace => run_at(
            app,
            &workspace_bindings(l),
            at,
            workspace_intents::workspace,
        ),
        Family::Mode => run_at(app, &doc_mode_bindings(l), at, edit::mode_intent),
        Family::Sheet => {
            run_at(app, &sheet_bindings(l), at, sheet_intent);
            focus_rename(app);
        },
        Family::Slides => run_at(app, &slides_bindings(l), at, desks::slides_intent),
        Family::Share => run_at(app, &share_bindings(l), at, share::share),
        Family::Live => run_at(app, &live_bindings(l), at, keys::live),
    }
    true
}
