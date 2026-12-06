//! The open workbook, deck and PDF beside the Drive's views: each opened
//! when the open document needs it, drawn in the workspace's place, and
//! handed the window's clipboard, full screen and render thread.

use systemprompt_identifiers::DocumentId;
use systemprompt_models::documents::AccessLevel;
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::El;
use systemprompt_ui_views::editor::collab::CollabMode;
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::sheet::{SheetHost, SheetIntent, SheetReport, SheetState, sheet_view};
use systemprompt_ui_views::slides::{
    SlideOp, SlidesAccess, SlidesHost, SlidesIntent, SlidesRequest, SlidesRoom, dispatch,
    slides_present, slides_view,
};
use systemprompt_ui_views::transcript::RowRef;

use super::super::super::{Effect, LiveApp, platform_requests};
use super::super::sheet::{self as live_sheet, SheetDesk, SheetOut, SheetSeat, clock};
use super::super::slides::{self as live_slides, DeckDesk, DeckOut, DeckSeat};
use super::desk_live;
use super::run::DriveUiEffect;
use super::slots::{thumb_key, thumb_slot};
use super::workspace::{DocFace, face, is_pdf};
use crate::platform::pdf::pages::{PdfJob, PdfShown, PdfSource};

/// The open workbook or deck, with the document and face it was opened for.
#[derive(Debug, Default)]
pub struct Desks {
    pub sheet: Option<SheetDesk>,
    pub deck: Option<DeckDesk>,
    pub(super) open: Option<(DocumentId, DocFace)>,
    // Why: bumped each time a desk is opened, so a late answer to the one
    // before it, even for the same document, is told apart.
    pub generation: u64,
    pub presence: super::super::edit::DeskPresence,
}

// Why: a desk holds one window's replica and session; a copy starts empty
// and opens its own.
impl Clone for Desks {
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl SheetSeat for LiveApp {
    fn sheet_seat(&mut self) -> &mut Option<SheetDesk> {
        &mut self.drive.ui.desks.sheet
    }

    fn sheet_out(&mut self, out: SheetOut) {
        match out {
            SheetOut::Copy(text) => self.push(Effect::DriveUi(DriveUiEffect::Copy(text))),
            SheetOut::ReadClipboard => self.push(Effect::DriveUi(DriveUiEffect::Paste)),
            SheetOut::Collab(effect) => desk_live::send(self, effect),
        }
    }
}

impl SheetHost for LiveApp {
    fn sheet(&mut self) -> &mut SheetState {
        live_sheet::sheet_state(self)
    }

    fn sheet_intent(&mut self, intent: SheetIntent) {
        live_sheet::sheet_intent(self, intent);
    }

    fn sheet_report(&mut self, report: SheetReport) {
        live_sheet::sheet_report(self, report);
    }
}

impl DeckSeat for LiveApp {
    fn deck_seat(&mut self) -> &mut Option<DeckDesk> {
        &mut self.drive.ui.desks.deck
    }

    fn deck_out(&mut self, out: DeckOut) {
        match out {
            DeckOut::Collab(effect) => desk_live::send(self, effect),
            // Why: picking and uploading a slide's picture is not joined
            // yet; the request is dropped.
            DeckOut::PickImage { slide } => tracing::debug!(%slide, "slide picture not carried"),
        }
    }

    fn present(&mut self, on: bool) {
        platform_requests::present(self, on);
    }
}

impl SlidesHost for LiveApp {
    fn slides(&mut self) -> SlidesAccess<'_> {
        live_slides::slides_access(self)
    }

    fn apply(&mut self, op: SlideOp) {
        live_slides::slides_apply(self, &op);
    }

    fn request(&mut self, request: SlidesRequest) {
        live_slides::slides_request(self, request);
    }
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "the key table hands each intent to its handler by value"
)]
pub(super) fn slides_intent(app: &mut LiveApp, intent: SlidesIntent) {
    dispatch(app, &intent);
}

pub(super) const fn sheet_open(app: &LiveApp) -> bool {
    app.drive.ui.desks.sheet.is_some()
}

pub(super) const fn deck_open(app: &LiveApp) -> bool {
    app.drive.ui.desks.deck.is_some()
}

pub(super) fn presenting(app: &LiveApp) -> bool {
    let deck = app.drive.ui.desks.deck.as_ref();
    deck.is_some_and(|desk| desk.state().presenting().is_some())
}

// Why: the key the sheet view gives its grid.
const SHEET_GRID: &str = "sheet-grid";

fn mode(app: &LiveApp, id: &DocumentId) -> CollabMode {
    let level = app.drive.actions.abilities(id).level;
    if level.is_some_and(|l| l >= AccessLevel::Edit) {
        CollabMode::Edit
    } else {
        CollabMode::View
    }
}

fn open_desk(app: &mut LiveApp, id: &DocumentId, at: DocFace) {
    let (locale, mode) = (app.locale, mode(app, id));
    let seed = clock();
    match at {
        DocFace::Sheet => {
            let t = systemprompt_ui_views::components::theme::current().tokens(false);
            match SheetDesk::open(t, locale, mode, seed) {
                Ok(mut desk) => {
                    let outs = desk.start(clock());
                    app.drive.ui.desks.sheet = Some(desk);
                    // Why: the grid takes the keys once it shows, so the
                    // arrows move the selection without a press first.
                    app.push(Effect::FocusReason(SHEET_GRID.to_owned()));
                    match outs {
                        Ok(outs) => outs.into_iter().for_each(|o| app.sheet_out(o)),
                        Err(error) => tracing::warn!(%error, "the workbook did not start"),
                    }
                },
                Err(error) => tracing::warn!(%error, "the workbook did not open"),
            }
        },
        DocFace::Slides => {
            let name = app
                .drive
                .open
                .as_ref()
                .map(|o| o.name.clone())
                .unwrap_or_default();
            let mut desk = DeckDesk::open(name, locale, mode, seed);
            let outs = desk.start(clock());
            app.drive.ui.desks.deck = Some(desk);
            match outs {
                Ok(outs) => outs.into_iter().for_each(|o| app.deck_out(o)),
                Err(error) => tracing::warn!(%error, "the deck did not start"),
            }
        },
        DocFace::Live => super::live_frame::opened(app, id.clone()),
        DocFace::Workspace => {},
    }
}

fn follow_pdf(app: &mut LiveApp, id: Option<&DocumentId>) {
    let detail = app
        .drive
        .actions
        .open
        .as_ref()
        .filter(|d| id == Some(&d.document.id) && is_pdf(app, &d.document.id));
    let Some(detail) = detail else {
        if id.is_none_or(|id| !is_pdf(app, id)) {
            app.drive.ui.pdf.close();
        }
        return;
    };
    let document = detail.document.id.clone();
    let revision = detail.document.head_revision_id.clone();
    let source = PdfSource {
        document: document.to_string(),
        revision: revision.to_string(),
    };
    if app.drive.ui.pdf.open(source.clone()) {
        app.push(Effect::DriveUi(DriveUiEffect::PdfFetch {
            document,
            revision: Some(revision),
            source,
        }));
    }
}

fn follow_thumbs(app: &mut LiveApp) {
    let ui = &mut app.drive.ui;
    for (id, _, thumb) in &app.drive.actions.thumbnails {
        let Some(item) = app.drive.actions.items.iter().find(|i| &i.id == id) else {
            continue;
        };
        let key = thumb_key(item);
        if ui.thumbs.wanted(&key) {
            // Why: discard-ok: the decoded image is kept and read back by key.
            drop(ui.thumbs.answered(key, thumb));
        }
    }
}

// Why: run after every change, like the edit session's flush, so the desk
// open always matches the document shown.
pub fn follow(app: &mut LiveApp) {
    follow_thumbs(app);
    super::thumb_ask::want(app);
    super::workspace_panes::follow(app);
    let id = app.drive.open.as_ref().map(|o| o.id.clone());
    follow_pdf(app, id.as_ref());
    desk_live::follow_present(app);
    if let Some((open, _)) = app.drive.ui.desks.open.clone() {
        super::super::edit::desk_moved(app, open);
    }
    let now = id.map(|id| {
        let at = face(app, &id);
        (id, at)
    });
    if now == app.drive.ui.desks.open {
        return;
    }
    desk_live::leave(app);
    let desks = &mut app.drive.ui.desks;
    desks.sheet = None;
    desks.deck = None;
    desks.presence = super::super::edit::DeskPresence::default();
    desks.open.clone_from(&now);
    desks.generation += 1;
    if let Some((id, at)) = now {
        open_desk(app, &id, at);
    }
}

// Why: a PDF page is rendered at the window's device scale, so it is sharp
// on a dense screen and again after the window moves to another one.
pub fn pixel_ratio(app: &mut LiveApp, ratio: f64) {
    let jobs = app.drive.ui.pdf.set_scale(1.0, ratio);
    pdf_jobs(app, jobs);
}

pub(super) fn pdf_jobs(app: &mut LiveApp, jobs: Vec<PdfJob>) {
    if !jobs.is_empty() {
        app.push(Effect::DriveUi(DriveUiEffect::PdfJobs(jobs)));
    }
    if let PdfShown::Page { page, .. } | PdfShown::Rendering { page, .. } = app.drive.ui.pdf.shown()
    {
        app.drive.ui.workspace.page = page;
    }
}

pub(super) fn thumb(app: &LiveApp, row: &RowRef) -> Option<El> {
    let items = &app.drive.actions.items;
    let item = items.iter().find(|i| i.id.as_str() == row.0)?;
    thumb_slot(&app.drive.ui.thumbs, item)
}

// Why: the workbook or deck opened for this document, in the workspace's
// place; Present takes the whole room.
pub(super) fn draw(
    app: &LiveApp,
    t: &'static Tokens,
    (id, size): (&DocumentId, SizeClass),
    layer: &mut Vec<El>,
) -> Option<El> {
    let desks = &app.drive.ui.desks;
    if desks.open.as_ref().is_none_or(|(at, _)| at != id) {
        return None;
    }
    if let Some(desk) = desks.sheet.as_ref() {
        return Some(sheet_view::<LiveApp>(t, desk.state(), layer));
    }
    let desk = desks.deck.as_ref()?;
    let room = SlidesRoom {
        size,
        width: super::draw::width(app),
        height: app.window.frame.height,
    };
    Some(if desk.state().presenting().is_some() {
        slides_present::<LiveApp>(t, desk.deck(), desk.state(), room)
    } else {
        slides_view::<LiveApp>(t, desk.deck(), desk.state(), room, layer)
    })
}
