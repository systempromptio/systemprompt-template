//! The working pane as the fixture host draws it: the body for the subject
//! shown (the Drive's list, the launch plan's preview under its proposed
//! changes, an artifact, the session's details), the pane's chrome around
//! it, its layer in the header row's trail zone (the Drive's tab and
//! Details, led by Back and Forward and trailed by Ask and Close), the
//! subject chip over the composer, and the fit of the window's width between
//! the sidebar, the conversation and the pane.

use systemprompt_ui_views::artifact::{ArtifactHost, FormDraft, artifact};
use systemprompt_ui_views::components::empty_state::EmptyState;
use systemprompt_ui_views::components::glyphs as own_glyphs;
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::{El, TextEdit, col};
use systemprompt_ui_views::components::theme::rune_kit::glyphs;
use systemprompt_ui_views::drive::{DriveHost, DrivePage, drive_page, drive_preview, proposals};
use systemprompt_ui_views::frame::work::{
    DestinationView, Fit, SideWant, WorkIntent, WorkSubject, ask_control, back_control,
    close_control, fit, forward_control, subject_chip, work_pane,
};
use systemprompt_ui_views::frame::{
    FrameIntent, HeaderLayers, LayerTab, PANE_DETAILS, PANE_LAYER, SizeClass, details_panel,
};

use super::work::{apply_a, apply_drive, apply_w};
use super::{FrameApp, apply, fixtures};

const NOTHING: &str = "Nothing to show here in this preview";
const DETAILS: &str = "Details";
const DRIVE_ID: &str = "drive";

const fn drive_read(app: &FrameApp) -> &DrivePage {
    &app.work.drive
}

const fn drive_search(app: &mut FrameApp) -> &mut TextEdit {
    &mut app.work.drive_search
}

const fn draft(app: &mut FrameApp) -> &mut FormDraft {
    &mut app.work.draft
}

const DRIVE_HOST: DriveHost<FrameApp> = DriveHost {
    read: drive_read,
    search: drive_search,
    send: apply_drive,
};

const ARTIFACT_HOST: ArtifactHost<FrameApp> = ArtifactHost {
    draft,
    send: apply_a,
};

fn nothing(t: &Tokens) -> El {
    EmptyState::new("work-nothing", NOTHING).build(t)
}

// Why: the preview, with the changes waiting on the document over it.
fn document(app: &FrameApp, t: &'static Tokens, id: &str, size: SizeClass) -> El {
    let Some(preview) = app.work.preview.as_ref() else {
        return nothing(t);
    };
    let page = drive_preview(t, preview, size, apply_drive);
    let cards = app.work.cards(id);
    if cards.is_empty() {
        return page;
    }
    col()
        .key("work-document")
        .w_full()
        .gap(t.layout.space.sm)
        .child(proposals(
            t,
            id,
            cards,
            (size, systemprompt_ui_views::components::locale::Locale::En),
            apply_drive,
        ))
        .child(page)
}

fn body(app: &FrameApp, t: &'static Tokens, size: SizeClass, layer: &mut Vec<El>) -> El {
    let Some(subject) = app.work.pane.current() else {
        return col();
    };
    match subject {
        WorkSubject::Destination(DestinationView::Drive) => {
            drive_page(t, &app.work.drive, &app.work.drive_search, DRIVE_HOST, size)
        },
        WorkSubject::Document { id, .. } => document(app, t, id, size),
        WorkSubject::Artifact { id, .. } => app.work.artifact(id).map_or_else(
            || nothing(t),
            |view| artifact(t, (view, &app.work.draft), layer, ARTIFACT_HOST, size),
        ),
        WorkSubject::SessionDetails { .. } => {
            let project = app.titlebar.project.as_ref().map(|p| p.name.clone());
            details_panel(t, &fixtures::details(project), size)
        },
        WorkSubject::Destination(_)
        | WorkSubject::DocumentSide { .. }
        | WorkSubject::Fact { .. }
        | WorkSubject::Conversation { .. }
        | WorkSubject::Notice { .. }
        | WorkSubject::Decision { .. }
        | WorkSubject::Change { .. } => nothing(t),
    }
}

// Why: the pane with its chrome while its side is open, for the frame's
// right-hand column or, at Compact, its pushed page.
#[must_use]
pub(super) fn pane(
    app: &FrameApp,
    t: &'static Tokens,
    size: SizeClass,
    layer: &mut Vec<El>,
) -> Option<El> {
    if !app.work.side.open {
        return None;
    }
    let drawn = body(app, t, size, layer);
    Some(work_pane(t, &app.work.pane, drawn, size, apply_w))
}

// Why: the pane's layer in the header row while its side is open: the
// Drive (the one list the fixture holds) and the open session's Details,
// the subject shown selected, with the pane's own controls around them.
#[must_use]
pub(super) fn layers(app: &FrameApp, t: &Tokens, size: SizeClass) -> Option<HeaderLayers> {
    if !app.work.side.open {
        return None;
    }
    let held = &app.work.pane;
    let current = held.current();
    let drive = matches!(
        current,
        Some(WorkSubject::Destination(DestinationView::Drive))
    );
    let details = matches!(current, Some(WorkSubject::SessionDetails { .. }));
    let mut tabs = vec![
        LayerTab::new(
            format!("{PANE_LAYER}{DRIVE_ID}"),
            DestinationView::Drive.name(),
        )
        .glyph(&glyphs::FOLDER)
        .selected(drive),
    ];
    if details || app.current().is_some() {
        tabs.push(
            LayerTab::new(PANE_DETAILS, DETAILS)
                .glyph(&own_glyphs::MONITOR)
                .selected(details),
        );
    }
    let mut trail: Vec<El> = ask_control(t, held, apply_w).into_iter().collect();
    trail.push(close_control(t, size, apply_w));
    Some(HeaderLayers {
        tabs,
        lead: vec![
            back_control(t, held, size, apply_w),
            forward_control(t, held, size, apply_w),
        ],
        trail,
    })
}

// Why: a pane tab is the sidebar's destination press, Details the open
// session's details.
pub(super) fn select(app: &mut FrameApp, key: &str) {
    if key == PANE_DETAILS {
        if let Some(session) = app.current().cloned() {
            apply_w(
                app,
                WorkIntent::Open(WorkSubject::SessionDetails { session }),
            );
        }
        return;
    }
    if let Some(id) = key.strip_prefix(PANE_LAYER) {
        apply(app, FrameIntent::OpenDestination(id.to_owned()));
    }
}

// Why: the line over the composer naming the bound subject; none once the
// person cleared the binding.
#[must_use]
pub(super) fn chip(app: &FrameApp, t: &Tokens, size: SizeClass) -> Option<El> {
    if app.work.cleared {
        return None;
    }
    subject_chip(t, &app.work.pane, size, apply_w)
}

// Why: the sidebar's openness is the frame's; its width and the pane's are
// what the person last asked for.
#[must_use]
pub(super) fn fitted(app: &FrameApp, width: f32, sidebar: bool) -> Fit {
    let side = SideWant {
        open: sidebar,
        ..app.work.sidebar
    };
    fit(width, side, app.work.side, app.work.last_opened)
}
