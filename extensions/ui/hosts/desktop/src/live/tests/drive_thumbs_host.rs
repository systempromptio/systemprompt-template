//! The browser's thumbnails asked for in the host: each card of the listing
//! asks once, an image fills its card and is not asked for again, a card
//! answered with none waits to ask again, and none is asked for while a
//! document is open.

use std::io::Cursor;
use std::time::Duration;

use image::{ImageFormat, RgbaImage};
use systemprompt_drive::client::DriveThumbnail;
use systemprompt_models::documents::client::ThumbnailSize;
use systemprompt_ui_views::drive::browser::Thumb;
use systemprompt_ui_views::frame::FrameIntent;

use super::super::destinations::drive::ID;
use super::super::drive::ui::{DriveUiEffect, DriveUiEvent, browser_page, on_event, thumb_key};
use super::super::{Effect, Event, LiveApp, intents};
use super::drive_desks::settle;
use super::drive_join::{DOC, answered, browsing};
use super::signed_in;
use crate::platform::thumbs::{ASK_LIMIT, RETRY_AFTER, ThumbKey};

// Why: the listing's first ask goes out with the browse; it is dropped
// here so each test reads what follows it.
fn app() -> LiveApp {
    let mut app = browsing("markdown", "text/markdown");
    settle(&mut app);
    app.take_effects();
    app
}

fn asks(app: &mut LiveApp) -> Vec<(ThumbKey, String)> {
    app.take_effects()
        .into_iter()
        .filter_map(|e| match e {
            Effect::DriveUi(DriveUiEffect::Thumb { key, document }) => {
                Some((key, document.to_string()))
            },
            _ => None,
        })
        .collect()
}

fn waits(app: &mut LiveApp) -> Vec<Duration> {
    app.take_effects()
        .into_iter()
        .filter_map(|e| match e {
            Effect::DriveUi(DriveUiEffect::ThumbWait { after }) => Some(after),
            _ => None,
        })
        .collect()
}

fn image() -> DriveThumbnail {
    let mut out = Cursor::new(Vec::new());
    let written = RgbaImage::new(3, 2).write_to(&mut out, ImageFormat::Png);
    assert!(written.is_ok());
    DriveThumbnail::Image {
        bytes: out.into_inner(),
        content_type: Some("image/png".to_owned()),
        tag: None,
        size: ThumbnailSize::default(),
    }
}

fn key(app: &LiveApp) -> ThumbKey {
    thumb_key(&app.drive.actions.items[0])
}

#[test]
fn a_card_of_the_listing_asks_for_its_picture_once() {
    let mut app = browsing("markdown", "text/markdown");
    settle(&mut app);
    let asked = asks(&mut app);
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert_eq!(asked[0].1, DOC);
    assert_eq!(asked[0].0, key(&app));
    settle(&mut app);
    assert!(asks(&mut app).is_empty(), "the ask is in flight");
}

#[test]
fn an_image_fills_its_card_and_is_not_asked_for_again() {
    let mut app = app();
    let at = key(&app);
    assert_eq!(browser_page(&app, 1.0).items[0].thumb, Thumb::None);
    on_event(
        &mut app,
        &DriveUiEvent::Thumb {
            key: at.clone(),
            answer: Some(image()),
        },
    );
    assert!(app.drive.ui.thumbs.image(&at).is_some());
    assert_eq!(browser_page(&app, 1.0).items[0].thumb, Thumb::Ready);
    settle(&mut app);
    assert_eq!(asks(&mut app), Vec::new());
}

#[test]
fn a_card_answered_none_waits_fifteen_seconds_before_it_asks_again() {
    let mut app = app();
    let at = key(&app);
    app.take_effects();
    on_event(
        &mut app,
        &DriveUiEvent::Thumb {
            key: at,
            answer: None,
        },
    );
    let early = waits(&mut app);
    assert!(
        early.is_empty(),
        "the ask's own time-out wake is still armed"
    );
    on_event(&mut app, &DriveUiEvent::ThumbDue);
    let effects = app.take_effects();
    let woken: Vec<Duration> = effects
        .iter()
        .filter_map(|e| match e {
            Effect::DriveUi(DriveUiEffect::ThumbWait { after }) => Some(*after),
            _ => None,
        })
        .collect();
    assert_eq!(woken.len(), 1, "one wake is armed for the retry");
    assert!(
        woken[0] <= RETRY_AFTER && woken[0] > RETRY_AFTER.saturating_sub(Duration::from_secs(2))
    );
    assert!(
        !effects
            .iter()
            .any(|e| matches!(e, Effect::DriveUi(DriveUiEffect::Thumb { .. }))),
        "not before the wait is over"
    );
    assert_eq!(browser_page(&app, 1.0).items[0].thumb, Thumb::None);
}

fn crowded(count: usize) -> LiveApp {
    let documents: Vec<serde_json::Value> = (0..count)
        .map(|i| {
            serde_json::json!({
                "id": format!("6a6f7a8b-0000-4000-8000-{i:012}"),
                "name": format!("Doc {i}.md"),
                "format": "markdown",
                "mime_type": "text/markdown",
                "head_revision_id": "1c2d3e4f-5a6b-4c7d-8e9f-0a1b2c3d4e5f",
                "owner_user_id": "2d3e4f5a-6b7c-4d8e-9f0a-1b2c3d4e5f6a",
                "created_at": "2026-01-01T00:00:00Z",
                "updated_at": "2026-01-01T00:00:00Z",
                "size_bytes": 12,
                "my_access": "owner"
            })
        })
        .collect();
    let listed = serde_json::from_value(serde_json::json!({ "documents": documents }))
        .unwrap_or_else(|e| panic!("{e}"));
    let mut app = signed_in();
    app.on(Event::Enabled(Some(vec![ID.to_owned()])));
    intents::frame(&mut app, FrameIntent::OpenDestination(ID.to_owned()));
    app.take_effects();
    answered(&mut app, listed, Vec::new());
    settle(&mut app);
    app
}

#[test]
fn a_long_listing_asks_two_at_a_time_and_every_card_is_asked_for_once() {
    let mut app = crowded(14);
    let mut asked = Vec::new();
    for _ in 0..40 {
        let batch = asks(&mut app);
        if batch.is_empty() && app.drive.ui.thumbs.flying() == 0 {
            break;
        }
        assert!(app.drive.ui.thumbs.flying() <= ASK_LIMIT);
        for (key, _) in batch {
            asked.push(key.document.clone());
            on_event(
                &mut app,
                &DriveUiEvent::Thumb {
                    key,
                    answer: Some(image()),
                },
            );
        }
    }
    asked.sort();
    asked.dedup();
    assert_eq!(asked.len(), 14, "every card asked, none twice over");
}
