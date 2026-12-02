//! The desks beside the Drive's views: a workbook opened, drawn in the
//! workspace's place and left when the document closes; Present ended by
//! the platform heard by the deck; the open PDF fetched, a page answered by
//! a stand-in rasteriser and shown, a failed read offered for download; and
//! a thumbnail decoded once and kept by revision.

use std::io::Cursor;

use image::{ImageFormat, RgbaImage};
use systemprompt_drive::client::DriveThumbnail;
use systemprompt_models::documents::client::{DriveDetail, ThumbnailSize};
use systemprompt_ui_tour::capture;
use systemprompt_ui_tour::cell::BRAND_SCHEME;
use systemprompt_ui_views::components::theme::rune::{Key, KeyEvent, Mods};
use systemprompt_ui_views::slides::{SlidesIntent, dispatch};

use super::super::drive::actions::DriveAnswer;
use super::super::drive::edit::EditEffect;
use super::super::drive::ui::{DriveUiEffect, DriveUiEvent, on_event, thumb_key, thumb_slot};
use super::super::platform_requests::escape;
use super::super::{Effect, Event, LiveApp, view};
use super::drive_desks::{
    DECK_MIME, SHEET_MIME, Server, browsing_as, doc_id, edits, opened, settle,
};
use super::drive_join::{DOC, listing, open_document};
use crate::platform::pdf::pages::{PdfDone, PdfShown};
use crate::platform::pdf::raster::PageRaster;

#[test]
fn a_workbook_follows_the_open_document_and_is_drawn_in_its_place() {
    let mut server = Server::sheet();
    let app = opened("xlsx", SHEET_MIME, &mut server);
    assert!(app.drive.ui.desks.sheet.is_some());
    assert!(app.drive.ui.desks.deck.is_none());
    let mut rt = capture::start(app, view::view, BRAND_SCHEME[0], (1200.0, 800.0));
    for _ in 0..60 {
        rt.frame(1.0 / 60.0);
    }
    let keys: Vec<String> = rt.elements().into_iter().filter_map(|e| e.key).collect();
    assert!(keys.iter().any(|k| k == "sheet-body"), "the grid is drawn");
    rt.update(|app, _| {
        app.drive.open = None;
        settle(app);
        assert!(
            app.drive.ui.desks.sheet.is_none(),
            "closing the document closes the desk"
        );
        let left = edits(app);
        assert!(
            left.iter().any(|e| matches!(e, EditEffect::Leave { .. })),
            "{left:?}"
        );
        assert!(left.iter().any(|e| matches!(e, EditEffect::CloseLive(_))));
    });
}

#[test]
fn escape_ending_present_is_heard_by_the_deck() {
    let mut server = Server::deck();
    let mut app = opened("pptx", DECK_MIME, &mut server);
    dispatch(&mut app, &SlidesIntent::Present);
    settle(&mut app);
    let presenting = |app: &LiveApp| {
        app.drive
            .ui
            .desks
            .deck
            .as_ref()
            .is_some_and(|d| d.state().presenting().is_some())
    };
    assert!(presenting(&app));
    assert!(app.platform.present.is_some());
    let ended = escape(
        &mut app,
        &KeyEvent {
            key: Key::Escape,
            mods: Mods::default(),
        },
    );
    assert!(ended, "Escape ends the Present");
    settle(&mut app);
    assert!(!presenting(&app), "the deck no longer says presenting");
    assert!(!app.drive.ui.workspace.presenting);
}

// Why: the PDF opened and its detail answered, which names the revision
// the bytes are read at.
fn pdf_opened() -> LiveApp {
    let mut app = browsing_as("pdf", "application/pdf", "owner");
    open_document(&mut app, DOC);
    let document = serde_json::to_value(&listing("pdf", "application/pdf").documents[0])
        .unwrap_or_else(|e| panic!("{e}"));
    let detail: DriveDetail = serde_json::from_value(serde_json::json!({
        "document": document,
        "head": {
            "id": "1c2d3e4f-5a6b-4c7d-8e9f-0a1b2c3d4e5f", "document_id": DOC,
            "content_sha256": "00", "author_user_id": "2d3e4f5a-6b7c-4d8e-9f0a-1b2c3d4e5f6a",
            "actor_kind": "user", "origin_kind": "upload",
            "created_at": "2026-01-01T00:00:00Z"
        },
        "my_access": "owner"
    }))
    .unwrap_or_else(|e| panic!("{e}"));
    app.on(Event::DriveAction(DriveAnswer::Opened {
        id: doc_id(),
        result: Ok(Box::new(detail)),
    }));
    settle(&mut app);
    app
}

fn pdf_effects(app: &mut LiveApp) -> Vec<DriveUiEffect> {
    app.take_effects()
        .into_iter()
        .filter_map(|e| match e {
            Effect::DriveUi(effect) => Some(effect),
            _ => None,
        })
        .collect()
}

#[test]
fn the_open_pdf_is_fetched_and_a_rendered_page_is_shown() {
    let mut app = pdf_opened();
    let source = pdf_effects(&mut app)
        .into_iter()
        .find_map(|e| match e {
            DriveUiEffect::PdfFetch {
                source, document, ..
            } => {
                assert_eq!(document, doc_id());
                Some(source)
            },
            _ => None,
        })
        .unwrap_or_else(|| panic!("the PDF is fetched"));
    assert!(matches!(app.drive.ui.pdf.shown(), PdfShown::Fetching));
    let bytes = Some(b"%PDF-1.7".to_vec());
    on_event(&mut app, &DriveUiEvent::PdfFetched { source, bytes });
    let jobs = pdf_effects(&mut app)
        .into_iter()
        .find_map(|e| match e {
            DriveUiEffect::PdfJobs(jobs) => Some(jobs),
            _ => None,
        })
        .unwrap_or_else(|| panic!("pages are handed to the render thread"));
    let first = jobs.into_iter().next().unwrap_or_else(|| panic!("a page"));
    let raster = PageRaster {
        width: 2,
        height: 2,
        rgba: vec![0; 16],
    };
    let jobs = app.drive.ui.pdf.rendered(PdfDone {
        key: first.key,
        result: Ok((3, raster)),
    });
    drop(jobs);
    assert!(matches!(
        app.drive.ui.pdf.shown(),
        PdfShown::Page {
            page: 1,
            count: 3,
            ..
        }
    ));
}

#[test]
fn a_pdf_the_drive_did_not_answer_is_not_shown() {
    let mut app = pdf_opened();
    let source = pdf_effects(&mut app).into_iter().find_map(|e| match e {
        DriveUiEffect::PdfFetch { source, .. } => Some(source),
        _ => None,
    });
    let source = source.unwrap_or_else(|| panic!("the PDF is fetched"));
    on_event(
        &mut app,
        &DriveUiEvent::PdfFetched {
            source,
            bytes: None,
        },
    );
    assert!(matches!(app.drive.ui.pdf.shown(), PdfShown::Failed(_)));
}

fn png() -> Vec<u8> {
    let mut out = Cursor::new(Vec::new());
    let written = RgbaImage::new(3, 2).write_to(&mut out, ImageFormat::Png);
    assert!(written.is_ok());
    out.into_inner()
}

fn thumbnail(app: &mut LiveApp, thumb: DriveThumbnail) {
    app.on(Event::DriveAction(DriveAnswer::Thumbnail {
        id: doc_id(),
        size: ThumbnailSize::default(),
        result: Ok(Box::new(thumb)),
    }));
    settle(app);
}

#[test]
fn a_thumbnail_is_decoded_once_and_kept_for_its_row() {
    let mut app = browsing_as("markdown", "text/markdown", "owner");
    let image = DriveThumbnail::Image {
        bytes: png(),
        content_type: Some("image/png".to_owned()),
        tag: None,
        size: ThumbnailSize::default(),
    };
    thumbnail(&mut app, image);
    let item = app.drive.actions.items[0].clone();
    let key = thumb_key(&item);
    assert!(!app.drive.ui.thumbs.wanted(&key), "kept, not asked again");
    assert!(app.drive.ui.thumbs.image(&key).is_some());
    assert!(thumb_slot(&app.drive.ui.thumbs, &item).is_some());
}
